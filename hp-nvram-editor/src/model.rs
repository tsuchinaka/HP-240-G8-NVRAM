//! Modelo de datos y acceso a efivarfs para el HP 240 G8 / BIOS F.30.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const CATALOG_JSON: &str = include_str!("../assets/catalog.json");
pub const EFIVARS: &str = "/sys/firmware/efi/efivars";

#[derive(Debug, Clone, Deserialize)]
pub struct VarMeta {
    pub name: String,
    pub guid: String,
    pub size: usize,
    #[allow(dead_code)]
    pub attrs: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Setting {
    pub var: String,
    pub guid: String,
    pub offset: usize,
    pub width: usize,
    pub kind: String,
    pub name: String,
    pub form: String,
    pub forms: String,
    pub default: String,
    pub options: Vec<(String, u64, bool)>,
    pub min: Option<u64>,
    pub max: Option<u64>,
    pub step: Option<u64>,
    pub max_chars: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct RawCatalog {
    format: u32,
    model: String,
    board: String,
    bios: String,
    variables: Vec<VarMeta>,
    settings: Vec<Setting>,
}

#[derive(Debug)]
pub struct Catalog {
    pub model: String,
    pub board: String,
    pub bios: String,
    pub variables: Vec<VarMeta>,
    pub settings: Vec<Rc<Setting>>,
}

#[derive(Debug, Clone, Default)]
pub struct Machine {
    pub product: String,
    pub board: String,
    pub bios: String,
    pub board_version: String,
    pub bios_date: String,
}

impl Machine {
    pub fn read() -> Self {
        fn s(p: &str) -> String {
            fs::read_to_string(p).unwrap_or_default().trim().to_string()
        }
        Self {
            product: s("/sys/class/dmi/id/product_name"),
            board: s("/sys/class/dmi/id/board_name"),
            bios: s("/sys/class/dmi/id/bios_version"),
            board_version: s("/sys/class/dmi/id/board_version"),
            bios_date: s("/sys/class/dmi/id/bios_date"),
        }
    }

    pub fn validate(&self, cat: &Catalog) -> Result<(), String> {
        if self.product != cat.model {
            return Err(format!(
                "Modelo no compatible: se esperaba '{}' y se encontró '{}'.",
                cat.model, self.product
            ));
        }
        if self.board != cat.board {
            return Err(format!(
                "Placa no compatible: se esperaba '{}' y se encontró '{}'.",
                cat.board, self.board
            ));
        }
        if self.bios != cat.bios {
            return Err(format!(
                "Versión de BIOS no compatible: se esperaba '{}' y se encontró '{}'.",
                cat.bios, self.bios
            ));
        }
        Ok(())
    }
}

impl Catalog {
    pub fn load() -> Result<Self> {
        let raw: RawCatalog = serde_json::from_str(CATALOG_JSON)
            .context("no se pudo parsear assets/catalog.json")?;
        if raw.format != 1 {
            bail!("formato de catálogo no soportado: {}", raw.format);
        }
        Ok(Self {
            model: raw.model,
            board: raw.board,
            bios: raw.bios,
            variables: raw.variables,
            settings: raw.settings.into_iter().map(Rc::new).collect(),
        })
    }

    pub fn var(&self, name: &str) -> Option<&VarMeta> {
        self.variables.iter().find(|v| v.name == name)
    }

    pub fn setting(&self, var: &str, offset: usize, width: usize) -> Option<&Setting> {
        self.settings
            .iter()
            .map(|s| s.as_ref())
            .find(|s| s.var == var && s.offset == offset && s.width == width)
    }
}

#[derive(Debug, Clone)]
pub struct LiveVar {
    pub attrs: u32,
    pub data: Vec<u8>,
}

/// Convierte un GUID canónico a los 16 bytes EFI (Data1/2/3 little-endian).
pub fn guid_to_efi_bytes(guid: &str) -> Result<[u8; 16]> {
    let parts: Vec<&str> = guid.split('-').collect();
    if parts.len() != 5 {
        bail!("GUID inválido: {}", guid);
    }
    let d1 = u32::from_str_radix(parts[0], 16).context("GUID Data1")?;
    let d2 = u16::from_str_radix(parts[1], 16).context("GUID Data2")?;
    let d3 = u16::from_str_radix(parts[2], 16).context("GUID Data3")?;
    let d4 = hex::decode(parts[3]).context("GUID Data4")?;
    let d5 = hex::decode(parts[4]).context("GUID Data5")?;
    if d4.len() != 2 || d5.len() != 6 {
        bail!("GUID inválido: {}", guid);
    }
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&d1.to_le_bytes());
    out[4..6].copy_from_slice(&d2.to_le_bytes());
    out[6..8].copy_from_slice(&d3.to_le_bytes());
    out[8..10].copy_from_slice(&d4);
    out[10..16].copy_from_slice(&d5);
    Ok(out)
}

pub fn efivar_path(name: &str, guid: &str) -> PathBuf {
    Path::new(EFIVARS).join(format!("{}-{}", name, guid.to_ascii_lowercase()))
}

pub fn read_live_var(meta: &VarMeta) -> Result<LiveVar> {
    let path = efivar_path(&meta.name, &meta.guid);
    let raw = fs::read(&path).with_context(|| {
        format!(
            "no se pudo leer {} (¿efivarfs montado y variable presente?)",
            path.display()
        )
    })?;
    if raw.len() < 4 {
        bail!("{}: archivo efivarfs demasiado corto", path.display());
    }
    let attrs = u32::from_le_bytes(raw[0..4].try_into().unwrap());
    let data = raw[4..].to_vec();
    if data.len() != meta.size {
        bail!(
            "{}: tamaño inesperado: {} bytes, se esperaban {}",
            meta.name,
            data.len(),
            meta.size
        );
    }
    Ok(LiveVar { attrs, data })
}

pub fn write_live_var(meta: &VarMeta, attrs: u32, data: &[u8]) -> Result<()> {
    if data.len() != meta.size {
        bail!(
            "{}: se intentó escribir un tamaño incorrecto ({} vs {})",
            meta.name,
            data.len(),
            meta.size
        );
    }
    let path = efivar_path(&meta.name, &meta.guid);
    let mut out = Vec::with_capacity(4 + data.len());
    out.extend_from_slice(&attrs.to_le_bytes());
    out.extend_from_slice(data);
    fs::write(&path, out).with_context(|| {
        format!(
            "no se pudo escribir {} (se necesita root y efivarfs en RW)",
            path.display()
        )
    })?;
    Ok(())
}

pub fn read_unsigned(data: &[u8], offset: usize, width: usize) -> Option<u64> {
    if offset + width > data.len() || width == 0 || width > 8 {
        return None;
    }
    let mut buf = [0u8; 8];
    buf[..width].copy_from_slice(&data[offset..offset + width]);
    Some(u64::from_le_bytes(buf))
}

pub fn write_unsigned(data: &mut [u8], offset: usize, width: usize, value: u64) {
    if offset + width > data.len() || width == 0 || width > 8 {
        return;
    }
    let bytes = value.to_le_bytes();
    data[offset..offset + width].copy_from_slice(&bytes[..width]);
}

pub fn decode_value(setting: &Setting, data: &[u8]) -> String {
    let Some(raw) = data.get(setting.offset..setting.offset + setting.width) else {
        return "—".to_string();
    };
    match setting.kind.as_str() {
        "OneOf" => {
            if let Some(v) = read_unsigned(data, setting.offset, setting.width) {
                if let Some((text, _, _)) = setting.options.iter().find(|(_, val, _)| *val == v) {
                    return format!("{} ({})", text, v);
                }
                return format!("0x{:X} ({})", v, v);
            }
            "—".to_string()
        }
        "CheckBox" => {
            let v = raw.first().copied().unwrap_or(0);
            match v {
                0 => "Disabled (0)".to_string(),
                1 => "Enabled (1)".to_string(),
                _ => format!("0x{:X}", v),
            }
        }
        "Numeric" => {
            if let Some(v) = read_unsigned(data, setting.offset, setting.width) {
                format!("{} (0x{:X})", v, v)
            } else {
                "—".to_string()
            }
        }
        "String" => decode_utf16(raw),
        "Password" => {
            if raw.iter().any(|b| *b != 0) {
                "<establecida>".to_string()
            } else {
                "<vacía>".to_string()
            }
        }
        _ => raw
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<_>>()
            .join(" "),
    }
}

pub fn decode_utf16(raw: &[u8]) -> String {
    let mut units = Vec::with_capacity(raw.len() / 2);
    for chunk in raw.chunks_exact(2) {
        let u = u16::from_le_bytes([chunk[0], chunk[1]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    String::from_utf16_lossy(&units)
}

pub fn encode_utf16(text: &str, width: usize) -> Vec<u8> {
    let mut out = vec![0u8; width];
    let mut pos = 0;
    for u in text.encode_utf16() {
        if pos + 2 > width {
            break;
        }
        out[pos..pos + 2].copy_from_slice(&u.to_le_bytes());
        pos += 2;
    }
    out
}

pub fn is_editable(setting: &Setting) -> bool {
    match setting.kind.as_str() {
        "CheckBox" | "OneOf" | "Numeric" => setting.width > 0 && setting.width <= 4,
        "String" => setting.width > 0 && setting.width <= 96 && setting.max_chars.unwrap_or(0) > 0,
        _ => false,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_consistent() {
        let cat = Catalog::load().expect("catálogo válido");
        assert_eq!(cat.variables.len(), 21);
        assert_eq!(cat.settings.len(), 3981);
        for s in &cat.settings {
            let meta = cat.var(&s.var).unwrap_or_else(|| panic!("var {} ausente", s.var));
            assert_eq!(meta.guid, s.guid);
            assert!(
                s.offset + s.width <= meta.size,
                "{} @ 0x{:X}+{} fuera de {}",
                s.var,
                s.offset,
                s.width,
                meta.size
            );
        }
    }

    #[test]
    fn utf16_roundtrip() {
        let text = "A12N08B";
        let raw = encode_utf16(text, 30);
        assert_eq!(decode_utf16(&raw), text);
    }

    #[test]
    fn editable_policy() {
        let cat = Catalog::load().unwrap();
        let oneof = cat.settings.iter().find(|s| s.kind == "OneOf").unwrap();
        assert!(is_editable(oneof));
        let string = cat.settings.iter().find(|s| s.kind == "String").unwrap();
        assert!(is_editable(string) || string.max_chars.unwrap_or(0) == 0);
        let numeric64 = cat
            .settings
            .iter()
            .find(|s| s.kind == "Numeric" && s.width == 8);
        if let Some(s) = numeric64 {
            assert!(!is_editable(s));
        }
    }
}

// ---------------------------------------------------------------------------
// Aplicación de cambios (modo helper ejecutado con pkexec)
// ---------------------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize)]
pub struct Patch {
    pub model: String,
    pub board: String,
    pub bios: String,
    pub changes: Vec<Change>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub var: String,
    pub guid: String,
    pub offset: usize,
    pub width: usize,
    /// Bytes actuales en NVRAM, en hexadecimal (para detectar escrituras obsoletas).
    pub before: String,
    /// Bytes nuevos, en hexadecimal.
    pub after: String,
}

pub fn apply_patch_file(path: &Path) -> Result<()> {
    let text = fs::read_to_string(path).context("no se pudo leer el archivo de parche")?;
    let patch: Patch = serde_json::from_str(&text).context("parche JSON inválido")?;
    let cat = Catalog::load()?;
    let machine = Machine::read();
    machine
        .validate(&cat)
        .map_err(|e| anyhow::anyhow!(e))?;
    if patch.model != cat.model || patch.board != cat.board || patch.bios != cat.bios {
        bail!("el parche no corresponde a este modelo/BIOS");
    }
    if patch.changes.is_empty() {
        bail!("el parche no contiene cambios");
    }

    // Agrupar por variable.
    use std::collections::BTreeMap;
    let mut by_var: BTreeMap<String, Vec<&Change>> = BTreeMap::new();
    for change in &patch.changes {
        let Some(meta) = cat.var(&change.var) else {
            bail!("variable no permitida: {}", change.var);
        };
        if meta.guid.eq_ignore_ascii_case(&change.guid) == false {
            bail!("GUID no coincide para {}", change.var);
        }
        let Some(setting) = cat.setting(&change.var, change.offset, change.width) else {
            bail!(
                "offset no catalogado o no editable: {} @ 0x{:X} ({} bytes)",
                change.var,
                change.offset,
                change.width
            );
        };
        if !is_editable(setting) && setting.kind != "String" {
            bail!(
                "ajuste no editable: {} @ 0x{:X}",
                change.var,
                change.offset
            );
        }
        if change.offset + change.width > meta.size {
            bail!(
                "rango fuera de la variable: {} @ 0x{:X}+{}",
                change.var,
                change.offset,
                change.width
            );
        }
        if change.before.len() != change.width * 2 || change.after.len() != change.width * 2 {
            bail!("longitud hexadecimal incorrecta en {} @ 0x{:X}", change.var, change.offset);
        }
        by_var.entry(change.var.clone()).or_default().push(change);
    }

    // Primera pasada: validar TODO antes de escribir nada.
    let mut prepared: Vec<(VarMeta, u32, Vec<u8>, usize)> = Vec::new();
    for (var, changes) in by_var {
        let meta = cat.var(&var).unwrap().clone();
        let live = read_live_var(&meta)?;
        let mut data = live.data;
        for change in &changes {
            let before = hex::decode(&change.before).context("hex before inválido")?;
            let after = hex::decode(&change.after).context("hex after inválido")?;
            let current = data
                .get(change.offset..change.offset + change.width)
                .context("offset fuera de rango")?;
            if current != before.as_slice() {
                bail!(
                    "{} @ 0x{:X}: los bytes actuales no coinciden con el parche; actualiza la vista",
                    var,
                    change.offset
                );
            }
            data[change.offset..change.offset + change.width].copy_from_slice(&after);
        }
        prepared.push((meta, live.attrs, data, changes.len()));
    }

    // Segunda pasada: escribir.
    for (meta, attrs, data, count) in prepared {
        write_live_var(&meta, attrs, &data)?;
        println!(
            "OK {} ({} cambio{})",
            meta.name,
            count,
            if count == 1 { "" } else { "s" }
        );
    }
    Ok(())
}
