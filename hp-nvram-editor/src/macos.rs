//! Acceso a la plataforma en macOS (hackintosh arrancado con OpenCore).
//!
//! OpenCore falsea el SMBIOS, así que el equipo se identifica por datos que no
//! modifica: el subsistema PCI del host bridge (`103c:8819`) y los valores por
//! defecto que el propio firmware guarda en NVRAM.
use anyhow::{Context, Result, bail};
use plist::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;

const NVRAM: &str = "/usr/sbin/nvram";
const IOREG: &str = "/usr/sbin/ioreg";
const DISKUTIL: &str = "/usr/sbin/diskutil";
const OPENCORE_GUID: &str = "4D1FDA02-38C7-4A6A-9CC6-4BCCA8B30102";

/// Nombre del helper dentro de `EFI/OC/Tools`.
pub const TOOL_FILE: &str = "HpNvramApply.efi";

const SETUP_SCRIPT: &str = "/usr/local/lib/hp-nvram-editor/setup-opencore.sh";

/// BIOS a la que corresponden las huellas de `FINGERPRINT`.
pub const FINGERPRINT_BIOS: &str = "F.30";

/// Valores por defecto que escribe el firmware y que no cambian al editar
/// ajustes. Los hashes proceden del volcado hecho en Linux con la BIOS F.30.
const FINGERPRINT: &[(&str, &str, &str)] = &[
    (
        "StdDefaults",
        "4599D26F-1A11-49B8-B91F-858745CFF824",
        "76e882514ddf6e19d153d5439a2bd3875006b57ccdff9b641926469d3e274df0",
    ),
    (
        "SetupDefault",
        "0EE72C08-8185-427A-A58A-855B78B7BA0B",
        "f8ed077a8480d34995a8ff96c8e9859adedc912951f402488442dee05e8c79eb",
    ),
];

fn run_plist(program: &str, args: &[&str]) -> Result<Value> {
    let out = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("no se pudo ejecutar {program}"))?;
    if !out.status.success() {
        bail!(
            "{program}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Value::from_reader(Cursor::new(out.stdout))
        .with_context(|| format!("{program}: salida plist inválida"))
}

/// Lee una variable UEFI. macOS no expone sus atributos.
pub fn read_nvram(name: &str, guid: &str) -> Result<Vec<u8>> {
    let key = format!("{}:{}", guid.to_ascii_uppercase(), name);
    let value = run_plist(NVRAM, &["-x", &key])?;
    match value.as_dictionary().and_then(|d| d.get(&key)) {
        Some(Value::Data(data)) => Ok(data.clone()),
        Some(Value::String(text)) => Ok(text.as_bytes().to_vec()),
        _ => bail!("{key}: variable ausente o de tipo inesperado"),
    }
}

/// Cadenas `compatible` de cada dispositivo PCI.
fn pci_compatibles() -> Result<Vec<Vec<String>>> {
    let value = run_plist(IOREG, &["-a", "-r", "-d1", "-c", "IOPCIDevice"])?;
    let devices = value.as_array().context("ioreg: se esperaba una lista")?;
    Ok(devices
        .iter()
        .filter_map(|d| d.as_dictionary()?.get("compatible")?.as_data())
        .map(|raw| {
            raw.split(|b| *b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).to_ascii_lowercase())
                .collect()
        })
        .collect())
}

/// Placa HP según el subsistema PCI del host bridge de Intel.
fn board_from_pci(devices: &[Vec<String>]) -> Option<String> {
    devices
        .iter()
        .find(|c| {
            c.iter().any(|s| s == "pciclass,060000") && c.iter().any(|s| s.starts_with("pci8086,"))
        })?
        .iter()
        .find_map(|s| s.strip_prefix("pci103c,"))
        .map(|id| format!("{id:0>4}").to_ascii_uppercase())
}

pub fn board() -> Option<String> {
    board_from_pci(&pci_compatibles().ok()?)
}

/// Indica si el controlador HECI (Intel ME) está presente en el bus PCI.
pub fn heci_present() -> bool {
    pci_compatibles().is_ok_and(|devices| {
        devices.iter().any(|c| {
            c.iter().any(|s| s == "pciclass,078000") && c.iter().any(|s| s.starts_with("pci8086,"))
        })
    })
}

/// Modelo real; solo existe si OpenCore lo expone (`ExposeSensitiveData` 0x08).
pub fn oem_product() -> Option<String> {
    let raw = read_nvram("oem-product", OPENCORE_GUID).ok()?;
    let text = String::from_utf8_lossy(&raw);
    let text = text.trim_matches(['\0', ' ']);
    (!text.is_empty()).then(|| text.to_string())
}

/// Comprueba que los valores por defecto del firmware son los de la BIOS F.30.
pub fn matches_bios_fingerprint() -> bool {
    FINGERPRINT.iter().all(|(name, guid, expected)| {
        read_nvram(name, guid)
            .is_ok_and(|data| hex::encode(Sha256::digest(&data)) == *expected)
    })
}

/// Partición EFI con OpenCore. Se desmonta al soltarla si la montó la app.
pub struct OpenCoreEsp {
    device: String,
    pub path: PathBuf,
    mounted_here: bool,
}

impl Drop for OpenCoreEsp {
    fn drop(&mut self) {
        if self.mounted_here {
            let _ = Command::new(DISKUTIL)
                .args(["unmount", &self.device])
                .output();
        }
    }
}

fn mount_point(device: &str) -> Result<Option<PathBuf>> {
    let info = run_plist(DISKUTIL, &["info", "-plist", device])?;
    Ok(info
        .as_dictionary()
        .and_then(|d| d.get("MountPoint"))
        .and_then(Value::as_string)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from))
}

fn efi_partitions(list: &Value) -> Vec<String> {
    let disks = list
        .as_dictionary()
        .and_then(|d| d.get("AllDisksAndPartitions"))
        .and_then(Value::as_array);
    disks
        .into_iter()
        .flatten()
        .filter_map(|d| d.as_dictionary()?.get("Partitions")?.as_array())
        .flatten()
        .filter_map(Value::as_dictionary)
        .filter(|p| p.get("Content").and_then(Value::as_string) == Some("EFI"))
        .filter_map(|p| p.get("DeviceIdentifier")?.as_string())
        .map(str::to_string)
        .collect()
}

impl OpenCoreEsp {
    fn open(device: &str) -> Result<Self> {
        let mut mounted_here = false;
        let path = match mount_point(device)? {
            Some(path) => path,
            None => {
                let out = Command::new(DISKUTIL)
                    .args(["mount", device])
                    .output()
                    .context("no se pudo ejecutar diskutil")?;
                if !out.status.success() {
                    bail!(
                        "no se pudo montar {device}: {} {}",
                        String::from_utf8_lossy(&out.stdout).trim(),
                        String::from_utf8_lossy(&out.stderr).trim()
                    );
                }
                mounted_here = true;
                mount_point(device)?
                    .with_context(|| format!("{device} no tiene punto de montaje"))?
            }
        };
        Ok(Self {
            device: device.to_string(),
            path,
            mounted_here,
        })
    }

    /// Busca la única partición EFI interna que contiene OpenCore.
    pub fn find() -> Result<Self> {
        let list = run_plist(DISKUTIL, &["list", "-plist", "internal"])?;
        let mut found = Vec::new();
        for device in efi_partitions(&list) {
            let esp = Self::open(&device)?;
            if esp.config_path().is_file() {
                found.push(esp);
            }
        }
        match found.len() {
            1 => Ok(found.remove(0)),
            0 => bail!("no se encontró EFI/OC/config.plist en ningún disco interno"),
            _ => bail!(
                "hay varias particiones EFI con OpenCore ({}); deja solo una",
                found
                    .iter()
                    .map(|e| e.device.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    pub fn config_path(&self) -> PathBuf {
        self.path.join("EFI/OC/config.plist")
    }

    pub fn tool_path(&self) -> PathBuf {
        self.path.join("EFI/OC/Tools").join(TOOL_FILE)
    }

    pub fn work_dir(&self) -> PathBuf {
        self.path.join("EFI/hp-nvram")
    }
}

/// Verifica que OpenCore puede lanzar el helper. No modifica `config.plist`.
pub fn check_opencore_config(path: &Path) -> Result<()> {
    let config = Value::from_file(path)
        .with_context(|| format!("no se pudo leer {}", path.display()))?;
    check_config_value(&config)
}

fn check_config_value(config: &Value) -> Result<()> {
    let misc = config
        .as_dictionary()
        .and_then(|d| d.get("Misc"))
        .and_then(Value::as_dictionary)
        .context("config.plist no contiene Misc")?;

    let vault = misc
        .get("Security")
        .and_then(Value::as_dictionary)
        .and_then(|s| s.get("Vault"))
        .and_then(Value::as_string);
    if vault != Some("Optional") {
        bail!(
            "OpenCore usa Vault={}; el helper solo es compatible con Vault=Optional",
            vault.unwrap_or("(sin definir)")
        );
    }

    let entry = misc
        .get("Tools")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_dictionary)
        .find(|t| t.get("Path").and_then(Value::as_string) == Some(TOOL_FILE));
    let flag = |key: &str| {
        entry
            .and_then(|t| t.get(key))
            .and_then(Value::as_boolean)
            .unwrap_or(false)
    };
    if entry.is_none() {
        bail!(
            "falta la entrada {TOOL_FILE} en el config.plist de OpenCore. Añádela una sola vez con este comando y vuelve a aplicar:\n\nsudo {SETUP_SCRIPT}"
        );
    }
    if !flag("Enabled") || !flag("RealPath") {
        bail!("la entrada {TOOL_FILE} de config.plist necesita Enabled=true y RealPath=true");
    }
    Ok(())
}

/// Escribe un archivo en el ESP sin crear archivos AppleDouble (`._*`).
pub fn write_file(path: &Path, data: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data).with_context(|| format!("no se pudo escribir {}", tmp.display()))?;
    fs::File::open(&tmp)
        .and_then(|f| f.sync_all())
        .with_context(|| format!("no se pudo sincronizar {}", tmp.display()))?;
    if fs::read(&tmp)? != data {
        let _ = fs::remove_file(&tmp);
        bail!("{}: la copia no coincide con el original", path.display());
    }
    fs::rename(&tmp, path).with_context(|| format!("no se pudo crear {}", path.display()))
}

/// Prepara un comando que pide la contraseña de administrador de macOS.
///
/// Los argumentos se pasan por `argv` y los entrecomilla AppleScript, de modo
/// que ninguna ruta se interpreta como código.
pub fn elevated(exe: &Path, args: &[&std::ffi::OsStr]) -> Command {
    let mut command = Command::new("/usr/bin/osascript");
    for line in [
        "on run argv",
        "set c to \"\"",
        "repeat with a in argv",
        "set c to c & quoted form of (a as text) & \" \"",
        "end repeat",
        "do shell script c with administrator privileges without altering line endings",
        "end run",
    ] {
        command.args(["-e", line]);
    }
    command.arg("--").arg(exe).args(args);
    command
}

/// Datos de la app para el usuario actual.
pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library/Application Support/hp-nvram-editor"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compat(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn config(vault: &str, tool: Option<(bool, bool)>) -> Value {
        let tool = tool.map_or(String::new(), |(enabled, real)| {
            format!(
                "<dict><key>Path</key><string>{TOOL_FILE}</string>\
                 <key>Enabled</key><{enabled}/><key>RealPath</key><{real}/></dict>"
            )
        });
        let xml = format!(
            "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>Misc</key><dict>\
             <key>Security</key><dict><key>Vault</key><string>{vault}</string></dict>\
             <key>Tools</key><array>{tool}</array></dict></dict></plist>"
        );
        Value::from_reader_xml(xml.as_bytes()).unwrap()
    }

    #[test]
    fn board_comes_from_host_bridge_only() {
        let wifi = compat(&["pci103c,85f7", "pci10ec,c821", "pciclass,028000"]);
        let bridge = compat(&["pci103c,8819", "pci8086,9a04", "pciclass,060000", "LNK0"]);
        assert_eq!(
            board_from_pci(&[wifi.clone(), bridge]).as_deref(),
            Some("8819")
        );
        assert_eq!(board_from_pci(&[wifi]), None);
        let other = compat(&["pci1028,8819", "pci8086,9a04", "pciclass,060000"]);
        assert_eq!(board_from_pci(&[other]), None);
    }

    #[test]
    fn opencore_config_requires_usable_tool() {
        assert!(check_config_value(&config("Optional", Some((true, true)))).is_ok());
        assert!(check_config_value(&config("Optional", None)).is_err());
        assert!(check_config_value(&config("Optional", Some((false, true)))).is_err());
        assert!(check_config_value(&config("Optional", Some((true, false)))).is_err());
        assert!(check_config_value(&config("Secure", Some((true, true)))).is_err());
    }

    #[test]
    fn finds_efi_partitions() {
        let xml = "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict>\
            <key>AllDisksAndPartitions</key><array><dict><key>Partitions</key><array>\
            <dict><key>Content</key><string>EFI</string>\
            <key>DeviceIdentifier</key><string>disk0s1</string></dict>\
            <dict><key>Content</key><string>Apple_APFS</string>\
            <key>DeviceIdentifier</key><string>disk0s3</string></dict>\
            </array></dict><dict/></array></dict></plist>";
        let value = Value::from_reader_xml(xml.as_bytes()).unwrap();
        assert_eq!(efi_partitions(&value), ["disk0s1"]);
    }

    #[test]
    fn write_file_replaces_content() {
        let path = std::env::temp_dir().join(format!("hpnv-test-{}.bin", std::process::id()));
        write_file(&path, b"uno").unwrap();
        write_file(&path, b"dos").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"dos");
        fs::remove_file(&path).unwrap();
    }
}
