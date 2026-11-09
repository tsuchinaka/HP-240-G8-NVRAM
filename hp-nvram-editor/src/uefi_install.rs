//! Instalación del helper UEFI y creación de la entrada de arranque temporal.
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const HELPER_PATH: &str = "/usr/local/lib/hp-nvram-editor/hp-nvram-uefi.efi";
pub const ESP_DIR: &str = "/boot/EFI/hp-nvram";
pub const BOOT_LABEL: &str = "HP NVRAM Apply";

fn esp_disk_part() -> Result<(String, String)> {
    let mounts = fs::read_to_string("/proc/mounts").context("no se pudo leer /proc/mounts")?;
    for line in mounts.lines() {
        let mut fields = line.split_whitespace();
        let Some(dev) = fields.next() else { continue };
        let Some(mount) = fields.next() else { continue };
        let Some(fstype) = fields.next() else { continue };
        if mount != "/boot" || !fstype.to_ascii_lowercase().contains("fat") {
            continue;
        }
        let dev = dev.to_string();
        // /dev/nvme0n1p1 -> (/dev/nvme0n1, 1)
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
            .context("no se pudo interpretar el dispositivo del ESP")?;
        let (disk, part) = dev.split_at(digits_start);
        if part.is_empty() {
            bail!("no se pudo interpretar el dispositivo del ESP: {}", dev);
        }
        return Ok((disk.to_string(), part.to_string()));
    }
    bail!("no se encontró un ESP FAT montado en /boot")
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
        if line.contains(BOOT_LABEL) {
            if let Some(num) = parse_entry_number(line) {
                let _ = Command::new(efibootmgr)
                    .args(["-b", &num, "-B"])
                    .output();
            }
        }
    }
    Ok(())
}

pub fn read_log() -> Result<String> {
    let path = Path::new(ESP_DIR).join("result.txt");
    match fs::read_to_string(&path) {
        Ok(s) => Ok(s),
        Err(_) => Ok(format!("No existe {} todavía.\n", path.display())),
    }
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

    let esp = PathBuf::from(ESP_DIR);
    fs::create_dir_all(&esp).with_context(|| format!("no se pudo crear {}", esp.display()))?;
    fs::copy(HELPER_PATH, esp.join("editor.efi"))
        .context("no se pudo copiar el helper al ESP")?;
    fs::copy(patch, esp.join("patch.bin")).context("no se pudo copiar el parche al ESP")?;

    let efibootmgr = if Path::new("/usr/bin/efibootmgr").exists() {
        "/usr/bin/efibootmgr"
    } else {
        "efibootmgr"
    };
    if !Path::new(efibootmgr).exists() && efibootmgr != "efibootmgr" {
        bail!("efibootmgr no está instalado");
    }

    let (disk, part) = esp_disk_part()?;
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
        ESP_DIR, ESP_DIR, entry
    );
    Ok(())
}
