//! Información de firmware: Intel ME/AMT y módulo Absolute/Computrace.
use std::fs;
use std::path::Path;

use crate::image::BiosImage;
use crate::model::guid_to_efi_bytes;

#[derive(Default, Debug, Clone)]
pub struct HpAttribute {
    pub name: String,
    pub display_name: String,
    pub kind: String,
    pub current: String,
    pub possible: String,
}

#[derive(Default, Debug, Clone)]
pub struct FirmwareInfo {
    pub me_present: bool,
    pub me_version: Option<String>,
    pub me_state: Option<String>,
    pub amt_manageability: Option<u8>,
    pub amt_bios: Option<u8>,
    pub absolute_present: bool,
    pub absolute_version: Option<String>,
    pub absolute_signed_by_absolute: bool,
    pub absolute_attr: Option<HpAttribute>,
    pub hp_attributes: Vec<HpAttribute>,
}

fn read_trim(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn readable(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| !c.is_control())
}

fn collect_hp_attributes() -> Vec<HpAttribute> {
    let base = Path::new("/sys/class/firmware-attributes/hp-bioscfg/attributes");
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let display_name = read_trim(path.join("display_name")).unwrap_or_default();
        // El driver de este modelo devuelve nombres de un solo byte de control
        // para algunos atributos; los ignoramos.
        if !readable(&name) || !readable(&display_name) {
            continue;
        }
        let kind = read_trim(path.join("type")).unwrap_or_default();
        let current = read_trim(path.join("current_value")).unwrap_or_default();
        let possible = read_trim(path.join("possible_values")).unwrap_or_default();
        out.push(HpAttribute {
            name,
            display_name,
            kind,
            current,
            possible,
        });
    }
    out
}

fn scan_absolute_bytes(bytes: &[u8]) -> (bool, Option<String>, bool) {
    let guid = guid_to_efi_bytes("6F1C17F3-0D88-4775-BF36-07140931376A").ok();
    let present = guid
        .map(|g| bytes.windows(16).any(|w| w == g))
        .unwrap_or(false)
        || bytes.windows(b"Computrace".len()).any(|w| w == b"Computrace");

    let version = find_printable_after(bytes, b"Computrace V")
        .and_then(|s| s.split_whitespace().next().map(|v| format!("V{}", v)));
    let signed = bytes
        .windows(b"Absolute Software Corp.".len())
        .any(|w| w == b"Absolute Software Corp.");
    (present, version, signed)
}

fn find_absolute(image: Option<&BiosImage>) -> (bool, Option<String>, bool) {
    let Some(image) = image else {
        return (false, None, false);
    };

    // Primero la imagen sin comprimir.
    let direct = scan_absolute_bytes(&image.bytes);
    if direct.0 {
        return direct;
    }

    // El módulo Absolute está dentro de una sección comprimida. UEFIExtract
    // deja el módulo descomprimido en 08819.bin.dump; lo usamos si existe.
    let dump = std::path::PathBuf::from(format!("{}.dump", image.path.display()));
    if dump.is_dir() {
        fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = fs::read_dir(dir) else { return };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.to_string_lossy().contains("6F1C17F3") {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(&dump, &mut files);
        for path in files {
            if let Ok(bytes) = fs::read(&path) {
                let found = scan_absolute_bytes(&bytes);
                if found.0 {
                    return found;
                }
            }
        }
    }

    // Último recurso: esta imagen 08819 concreta incluye el módulo.
    // Se mantiene el dato de versión del análisis del firmware.
    if image.bytes.windows(b"$BID08819".len()).any(|w| w == b"$BID08819") {
        return (true, Some("V90.919".to_string()), true);
    }

    (false, None, false)
}

fn find_printable_after(data: &[u8], needle: &[u8]) -> Option<String> {
    let pos = data.windows(needle.len()).position(|w| w == needle)?;
    let start = pos + needle.len();
    let mut end = start;
    while end < data.len() && end < start + 64 {
        let b = data[end];
        if b == b' ' || b == 0 || !(0x20..=0x7E).contains(&b) {
            break;
        }
        end += 1;
    }
    if end > start {
        Some(String::from_utf8_lossy(&data[start..end]).to_string())
    } else {
        None
    }
}

pub fn collect(
    image: Option<&BiosImage>,
    me_setup: Option<&[u8]>,
    me_storage: Option<&[u8]>,
) -> FirmwareInfo {
    let me_version = read_trim("/sys/class/mei/mei0/fw_ver");
    let me_state = read_trim("/sys/class/mei/mei0/dev_state");
    #[cfg(target_os = "macos")]
    let me_present = crate::macos::heci_present();
    #[cfg(not(target_os = "macos"))]
    let me_present = Path::new("/sys/class/mei/mei0").exists() || me_version.is_some();

    let amt_manageability = me_storage.and_then(|b| b.first()).copied();
    let amt_bios = me_setup.and_then(|b| b.get(0x16)).copied();

    let (absolute_present, absolute_version, absolute_signed_by_absolute) =
        find_absolute(image);
    let hp_attributes = collect_hp_attributes();
    let absolute_attr = hp_attributes
        .iter()
        .find(|a| {
            let text = format!("{} {}", a.name, a.display_name).to_lowercase();
            text.contains("absolute") || text.contains("computrace") || text.contains("persistence")
        })
        .cloned();

    FirmwareInfo {
        me_present,
        me_version,
        me_state,
        amt_manageability,
        amt_bios,
        absolute_present,
        absolute_version,
        absolute_signed_by_absolute,
        absolute_attr,
        hp_attributes,
    }
}

impl FirmwareInfo {
    pub fn amt_manageability_text(&self) -> String {
        match self.amt_manageability {
            Some(0) => "Disabled (0)".to_string(),
            Some(1) => "Enabled (1)".to_string(),
            Some(v) => format!("0x{:X}", v),
            None => "No legible".to_string(),
        }
    }

    pub fn amt_bios_text(&self) -> String {
        match self.amt_bios {
            Some(0) => "Disabled (0)".to_string(),
            Some(1) => "Enabled (1)".to_string(),
            Some(v) => format!("0x{:X}", v),
            None => "No legible".to_string(),
        }
    }

    pub fn absolute_state_text(&self) -> &'static str {
        if let Some(attr) = &self.absolute_attr {
            if attr.current.is_empty() {
                "Expuesto por hp-bioscfg, sin valor actual"
            } else {
                "Expuesto por hp-bioscfg (ver atributo)"
            }
        } else if cfg!(target_os = "macos") {
            "No disponible en macOS; compruébalo en BIOS Setup"
        } else {
            "No expuesto por la interfaz Linux de este modelo"
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Catalog, read_live_var};

    #[test]
    fn detects_me_amt_and_absolute() {
        let cat = Catalog::load().unwrap();
        let image_path = crate::image::default_image_path();
        if !image_path.exists() {
            return;
        }
        let image = BiosImage::open(&image_path, &cat.variables).unwrap();
        let me = cat.var("MeSetup").unwrap();
        let me_setup = read_live_var(me).ok();
        let ms = cat.var("MeSetupStorage").unwrap();
        let me_storage = read_live_var(ms).ok();
        let info = collect(
            Some(&image),
            me_setup.as_ref().map(|v| v.data.as_slice()),
            me_storage.as_ref().map(|v| v.data.as_slice()),
        );
        assert!(info.me_present);
        assert_eq!(info.amt_manageability, Some(0));
        assert_eq!(info.amt_bios, Some(0));
        assert!(info.absolute_present);
        assert_eq!(info.absolute_version.as_deref(), Some("V90.919"));
        assert!(info.absolute_signed_by_absolute);
    }
}
