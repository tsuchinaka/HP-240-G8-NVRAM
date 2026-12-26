//! Instalación del helper UEFI y creación de la entrada de arranque temporal.
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::model::Pending;

pub const HELPER_PATH: &str = "/usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi";
pub const BOOT_LABEL: &str = "HP NVRAM Apply";
pub const ELEVATION_TOOL: &str = "pkexec";
pub const CANCELLED_MESSAGE: &str = "BootNext y parche UEFI cancelados.";
pub const REBOOT_HELP: &str = "Reinicia el equipo para que el helper UEFI las aplique. Se ejecutará una sola vez y después volverá tu arranque normal.";
/// Aviso obligatorio antes de programar una escritura.
pub const EXTRA_WARNING: Option<&str> = None;
const ESP_CANDIDATE_MOUNTS: &[&str] = &["/boot/efi", "/efi", "/boot"];

/// Prepara la ejecución de la propia app como root.
pub fn elevated(exe: &Path, args: &[&OsStr]) -> Command {
    let pkexec = if Path::new("/usr/bin/pkexec").exists() {
        "/usr/bin/pkexec"
    } else {
        "pkexec"
    };
    let mut command = Command::new(pkexec);
    command.arg(exe).args(args);
    command
}

/// `BootNext` ya guarda este estado en el firmware.
pub fn check_pending(_live: impl Fn(&str) -> Option<String>) -> Pending {
    if has_pending_bootnext() {
        Pending::Scheduled
    } else {
        Pending::None
    }
}

pub fn mark_scheduled(_vars: BTreeMap<String, String>) {}

/// En Linux solo se recuerdan mientras la app sigue abierta.
pub fn scheduled_vars() -> BTreeMap<String, String> {
    BTreeMap::new()
}

pub fn clear_scheduled() {}

/// En Linux el estado se consulta con `has_pending_bootnext`.
pub fn log_is_pending(_log: &str) -> bool {
    has_pending_bootnext()
}

fn split_partition_dev(dev: &str) -> Result<(String, String)> {
    // /dev/nvme0n1p1 o /dev/mmcblk0p1 -> (/dev/nvme0n1, 1)
    if let Some(pos) = dev.rfind('p') {
        let (disk, part) = dev.split_at(pos);
        let part = &part[1..];
        if !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()) {
            return Ok((disk.to_string(), part.to_string()));
        }
    }
    // /dev/sda1 -> (/dev/sda, 1)
    let digits_start = dev
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_digit())
        .last()
        .map(|(i, _)| i)
        .with_context(|| format!("no se pudo interpretar el dispositivo del ESP: {}", dev))?;
    let (disk, part) = dev.split_at(digits_start);
    if part.is_empty() {
        bail!("no se pudo interpretar el dispositivo del ESP: {}", dev);
    }
    Ok((disk.to_string(), part.to_string()))
}

fn parse_esp_from_mounts(mounts: &str) -> Result<(PathBuf, String, String)> {
    for candidate in ESP_CANDIDATE_MOUNTS {
        for line in mounts.lines() {
            let mut fields = line.split_whitespace();
            let Some(dev) = fields.next() else { continue };
            let Some(mount) = fields.next() else { continue };
            let Some(fstype) = fields.next() else { continue };
            if mount == *candidate && fstype.to_ascii_lowercase().contains("fat") {
                let (disk, part) = split_partition_dev(dev)?;
                return Ok((PathBuf::from(mount), disk, part));
            }
        }
    }
    bail!(
        "no se encontró un ESP FAT montado en {}",
        ESP_CANDIDATE_MOUNTS.join(", ")
    )
}

pub fn find_esp() -> Result<(PathBuf, String, String)> {
    let mounts = fs::read_to_string("/proc/mounts").context("no se pudo leer /proc/mounts")?;
    parse_esp_from_mounts(&mounts)
}

pub fn esp_dir() -> Result<PathBuf> {
    let (mount, _, _) = find_esp()?;
    Ok(mount.join("EFI/hp-nvram"))
}

fn find_efibootmgr() -> Result<&'static str> {
    if Path::new("/usr/bin/efibootmgr").exists() {
        Ok("/usr/bin/efibootmgr")
    } else if Path::new("/usr/sbin/efibootmgr").exists() {
        Ok("/usr/sbin/efibootmgr")
    } else {
        Ok("efibootmgr")
    }
}

fn current_boot_order(efibootmgr: &str) -> Option<String> {
    let out = Command::new(efibootmgr).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .find_map(|line| line.strip_prefix("BootOrder:"))
        .map(|v| v.trim().to_string())
}

fn parse_entry_number(line: &str) -> Option<String> {
    let rest = line.strip_prefix("Boot")?;
    if rest.len() < 4 {
        return None;
    }
    let num = &rest[..4];
    if num.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(num.to_string())
    } else {
        None
    }
}

fn delete_old_entries(efibootmgr: &str) -> Result<()> {
    let out = Command::new(efibootmgr)
        .output()
        .context("no se pudo ejecutar efibootmgr")?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains(BOOT_LABEL)
            && let Some(num) = parse_entry_number(line)
        {
            let _ = Command::new(efibootmgr)
                .args(["-b", &num, "-B"])
                .output();
        }
    }
    Ok(())
}

/// Indica si existe una entrada `HP NVRAM Apply` programada en `BootNext`.
fn has_pending_bootnext() -> bool {
    let Ok(efibootmgr) = find_efibootmgr() else {
        return false;
    };
    let Ok(out) = Command::new(efibootmgr).output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(next) = text
        .lines()
        .find_map(|l| l.strip_prefix("BootNext:"))
        .map(|s| s.trim().to_string())
    else {
        return false;
    };
    text.lines().any(|line| {
        line.contains(BOOT_LABEL) && parse_entry_number(line).as_deref() == Some(next.as_str())
    })
}

pub fn read_log() -> Result<String> {
    let dir = esp_dir()?;
    let path = dir.join("result.txt");
    match fs::read_to_string(&path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(format!(
            "Todavía no existe {}.\n\nCuando apliques cambios en NVRAM y reinicies, el resultado aparecerá aquí.",
            path.display()
        )),
        Err(e) => Err(e).with_context(|| format!("no se pudo leer {}", path.display())),
    }
}

pub fn cancel() -> Result<()> {
    if unsafe { libc::geteuid() } != 0 {
        bail!("--cancel-uefi debe ejecutarse como root (usa pkexec/sudo)");
    }
    let efibootmgr = find_efibootmgr()?;
    let _ = Command::new(efibootmgr).args(["-N"]).output();
    delete_old_entries(efibootmgr)?;
    if let Ok(dir) = esp_dir() {
        let patch_path = dir.join("patch.bin");
        if patch_path.exists() {
            let _ = fs::remove_file(&patch_path);
        }
    }
    println!("BootNext y entrada temporal eliminados.");
    Ok(())
}

pub fn install(patch: &Path) -> Result<()> {
    if unsafe { libc::geteuid() } != 0 {
        bail!("--install-uefi debe ejecutarse como root (usa pkexec/sudo)");
    }
    if !patch.is_file() {
        bail!("no existe el parche {}", patch.display());
    }
    if !Path::new(HELPER_PATH).is_file() {
        bail!("no existe el helper UEFI {}", HELPER_PATH);
    }

    let (esp_mount, disk, part) = find_esp()?;
    let esp = esp_mount.join("EFI/hp-nvram");
    fs::create_dir_all(&esp).with_context(|| format!("no se pudo crear {}", esp.display()))?;
    fs::copy(HELPER_PATH, esp.join("editor.efi"))
        .context("no se pudo copiar el helper al ESP")?;
    fs::copy(patch, esp.join("patch.bin")).context("no se pudo copiar el parche al ESP")?;

    let efibootmgr = find_efibootmgr()?;
    delete_old_entries(efibootmgr)?;
    let original_order = current_boot_order(efibootmgr);

    let output = Command::new(efibootmgr)
        .args([
            "-c",
            "-d",
            &disk,
            "-p",
            &part,
            "-L",
            BOOT_LABEL,
            "-l",
            "\\EFI\\hp-nvram\\editor.efi",
        ])
        .output()
        .context("no se pudo crear la entrada de arranque")?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        bail!("efibootmgr falló: {} {}", stdout.trim(), stderr.trim());
    }

    let mut entry = None;
    for line in stdout.lines() {
        if line.contains(BOOT_LABEL) {
            entry = parse_entry_number(line);
            if entry.is_some() {
                break;
            }
        }
    }
    let entry = match entry {
        Some(e) => e,
        None => {
            let _ = delete_old_entries(efibootmgr);
            bail!("no se pudo identificar la entrada de arranque creada");
        }
    };

    let next = Command::new(efibootmgr)
        .args(["-n", &entry])
        .output()
        .context("no se pudo establecer BootNext")?;
    if !next.status.success() {
        let _ = Command::new(efibootmgr).args(["-N"]).output();
        let _ = Command::new(efibootmgr).args(["-b", &entry, "-B"]).output();
        if let Some(order) = &original_order {
            let _ = Command::new(efibootmgr).args(["-o", order]).output();
        }
        bail!(
            "no se pudo establecer BootNext: {} {}",
            String::from_utf8_lossy(&next.stdout).trim(),
            String::from_utf8_lossy(&next.stderr).trim()
        );
    }

    // efibootmgr -c añade la entrada al principio de BootOrder. Restauramos
    // el orden original para que, tras el reinicio del helper, no se repita.
    if let Some(order) = original_order {
        let restore = Command::new(efibootmgr)
            .args(["-o", &order])
            .output()
            .context("no se pudo restaurar BootOrder")?;
        if !restore.status.success() {
            let _ = Command::new(efibootmgr).args(["-N"]).output();
            let _ = Command::new(efibootmgr).args(["-b", &entry, "-B"]).output();
            bail!(
                "no se pudo restaurar BootOrder: {} {}",
                String::from_utf8_lossy(&restore.stdout).trim(),
                String::from_utf8_lossy(&restore.stderr).trim()
            );
        }
    }

    println!(
        "Helper instalado en {}/editor.efi; parche en {}/patch.bin; BootNext={}",
        esp.display(),
        esp.display(),
        entry
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_boot_efi_when_boot_is_ext4() {
        let mounts = "\
/dev/nvme0n1p2 /boot ext4 rw,relatime 0 0
/dev/nvme0n1p1 /boot/efi vfat rw,relatime,fmask=0077 0 0
";
        let (mount, disk, part) = parse_esp_from_mounts(mounts).unwrap();
        assert_eq!(mount, PathBuf::from("/boot/efi"));
        assert_eq!(disk, "/dev/nvme0n1");
        assert_eq!(part, "1");
    }

    #[test]
    fn detects_boot_vfat_and_sata_dev() {
        let mounts = "/dev/sda1 /boot vfat rw,relatime 0 0\n";
        let (mount, disk, part) = parse_esp_from_mounts(mounts).unwrap();
        assert_eq!(mount, PathBuf::from("/boot"));
        assert_eq!(disk, "/dev/sda");
        assert_eq!(part, "1");
    }
}
