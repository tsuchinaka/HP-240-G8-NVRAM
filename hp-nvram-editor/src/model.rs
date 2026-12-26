//! Modelo de datos y acceso a la NVRAM (efivarfs o macOS) para el HP 240 G8 / BIOS F.30.
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;
use std::rc::Rc;

pub const CATALOG_JSON: &str = include_str!("../assets/catalog.json");
#[cfg(not(target_os = "macos"))]
pub const EFIVARS: &str = "/sys/firmware/efi/efivars";

#[derive(Debug, Clone, Deserialize)]
pub struct VarMeta {
    pub name: String,
    pub guid: String,
    pub size: usize,
    /// En macOS sustituye a los atributos vivos, que el sistema no expone.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
    #[serde(default)]
    pub help: String,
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
    #[cfg(target_os = "macos")]
    pub fn read() -> Self {
        use crate::macos;
        Self {
            product: macos::oem_product().unwrap_or_default(),
            board: macos::board().unwrap_or_default(),
            bios: if macos::matches_bios_fingerprint() {
                macos::FINGERPRINT_BIOS.to_string()
            } else {
                "desconocida".to_string()
            },
            board_version: "—".to_string(),
            bios_date: "por huella".to_string(),
        }
    }

    #[cfg(not(target_os = "macos"))]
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
        // En macOS el modelo solo se conoce si OpenCore lo expone; la placa y la
        // huella del firmware se exigen siempre.
        let product_hidden = cfg!(target_os = "macos") && self.product.is_empty();
        if !product_hidden && self.product != cat.model {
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

/// Tamaño en MiB que programa el campo GMS del registro GGC (Intel).
///
/// Por debajo de `0xF0` el tamaño es `N × 32 MiB`. `0xF0..=0xFE` es el rango
/// fino de 4 MiB en 4 MiB (4M…60M). `0xFF` no está definido.
pub fn gms_prealloc_mib(value: u64) -> Option<u32> {
    if value < 0xF0 {
        Some((value as u32).saturating_mul(32))
    } else if value <= 0xFE {
        Some(4 * (value as u32 - 0xF0 + 1))
    } else {
        None
    }
}

pub fn is_dvmt_prealloc(setting: &Setting) -> bool {
    setting.kind == "OneOf"
        && setting.var == "SaSetup"
        && setting.offset == 0x84
        && setting.width == 1
        && setting.name == "DVMT Pre-Allocated"
}

pub fn is_aperture_size(setting: &Setting) -> bool {
    setting.kind == "OneOf"
        && setting.var == "SaSetup"
        && setting.offset == 0x3C
        && setting.width == 1
        && setting.name == "Aperture Size"
}

/// Valores que el IFR de HP F.30 sí publica para DVMT Pre-Allocated.
pub fn is_oem_dvmt_prealloc_value(value: u64) -> bool {
    value <= 5 || (0xF0..=0xFE).contains(&value)
}

pub fn option_is_extended(setting: &Setting, value: u64) -> bool {
    if is_dvmt_prealloc(setting) {
        return !is_oem_dvmt_prealloc_value(value);
    }
    if is_aperture_size(setting) {
        return value == 15;
    }
    false
}

/// Añade tamaños que el silicio acepta y el menú de HP no lista.
///
/// El IFR de este BIOS corta DVMT Pre-Allocated en 160M (más el rango 4–60M).
/// El campo GMS del registro GGC, y el driver i915, interpretan ese byte como
/// `N×32 MiB` mientras sea `< 0xF0`. El FSP de Tiger Lake solo documenta hasta
/// 160M: estos valores extra no están en el menú OEM, reservan RAM fija y uno
/// demasiado alto puede impedir el arranque.
fn enrich_known_options(settings: &mut [Setting]) {
    for setting in settings {
        if is_dvmt_prealloc(setting) {
            enrich_dvmt_prealloc(setting);
        } else if is_aperture_size(setting) {
            enrich_aperture(setting);
        }
    }
}

fn enrich_dvmt_prealloc(setting: &mut Setting) {
    if let Some((label, _, _)) = setting.options.iter_mut().find(|(_, value, _)| *value == 0xF7)
        && label == "32M/F7"
    {
        *label = "32M (F7)".to_string();
    }
    let mut extra: Vec<u64> = (0x06..=0x20).collect();
    extra.push(0x30); // 1536M
    extra.push(0x40); // 2048M
    for value in extra {
        if setting.options.iter().any(|(_, existing, _)| *existing == value) {
            continue;
        }
        let Some(mib) = gms_prealloc_mib(value) else {
            continue;
        };
        setting.options.push((format!("{mib}M"), value, false));
    }
}

fn enrich_aperture(setting: &mut Setting) {
    // Intel FSP: 15 = 2048 MB. La ayuda del IFR lo nombra, pero HP no lo lista.
    if setting.options.iter().any(|(_, value, _)| *value == 15) {
        return;
    }
    setting.options.push(("2048MB".to_string(), 15, false));
}

impl Catalog {
    pub fn load() -> Result<Self> {
        let raw: RawCatalog = serde_json::from_str(CATALOG_JSON)
            .context("no se pudo parsear assets/catalog.json")?;
        if raw.format != 1 {
            bail!("formato de catálogo no soportado: {}", raw.format);
        }
        let mut settings = raw.settings;
        enrich_known_options(&mut settings);
        Ok(Self {
            model: raw.model,
            board: raw.board,
            bios: raw.bios,
            variables: raw.variables,
            settings: settings.into_iter().map(Rc::new).collect(),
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

#[cfg(not(target_os = "macos"))]
pub fn efivar_path(name: &str, guid: &str) -> PathBuf {
    Path::new(EFIVARS).join(format!("{}-{}", name, guid.to_ascii_lowercase()))
}

fn check_size(meta: &VarMeta, data: &[u8]) -> Result<()> {
    if data.len() != meta.size {
        bail!(
            "{}: tamaño inesperado: {} bytes, se esperaban {}",
            meta.name,
            data.len(),
            meta.size
        );
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn read_live_var(meta: &VarMeta) -> Result<LiveVar> {
    let data = crate::macos::read_nvram(&meta.name, &meta.guid)?;
    check_size(meta, &data)?;
    Ok(LiveVar {
        attrs: meta.attrs,
        data,
    })
}

#[cfg(not(target_os = "macos"))]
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
    check_size(meta, &data)?;
    Ok(LiveVar { attrs, data })
}

#[cfg(target_os = "macos")]
pub fn write_live_var(meta: &VarMeta, _attrs: u32, _data: &[u8]) -> Result<()> {
    bail!(
        "{}: la escritura directa no está disponible en macOS; usa el helper UEFI",
        meta.name
    )
}

#[cfg(not(target_os = "macos"))]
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
    for &[lo, hi] in raw.as_chunks::<2>().0 {
        let u = u16::from_le_bytes([lo, hi]);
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

pub fn var_description(var: &str) -> &'static str {
    match var {
        "Setup" => "Ajustes principales AMI/HP: arranque, ACPI, TPM, seguridad y dispositivos integrados",
        "CpuSetup" => "Procesador: CFG Lock, Turbo Boost, C-states, límites de potencia y virtualización",
        "SaSetup" => "System Agent: gráficos integrados (DVMT/Aperture), memoria RAM, VT-d, VMD y PCIe",
        "PchSetup" => "Chipset PCH: SATA/AHCI, audio HD, USB, Wake-on-LAN, BIOS Lock y RTC Lock",
        "MeSetup" => "Intel Management Engine (ME) y funciones AMT/ASF",
        "MeSetupStorage" => "Estado persistente de aprovisionamiento ME/AMT",
        "IccAdvancedSetupDataVar" => "Control de relojes integrados (ICC)",
        "SiSetup" => "Parámetros de inicialización de silicio Intel",
        "DebugConfigData" => "Opciones de depuración de plataforma",
        "AmiWrapperSetup" => "Selección de dispositivo TPM/PTT (AMI)",
        "SioSetupData" => "Super I/O y puertos heredados",
        "UsbSupport" => "Controladores USB, XHCI Hand-off y soporte legado",
        "NetworkStackVar" => "Pila de red UEFI (PXE IPv4/IPv6)",
        "SdioDevConfiguration" => "Configuración de lector SD/SDIO",
        "SecureBootSetup" => "Estado y modo de Secure Boot",
        "ALCSetup" => "Configuración de códec de audio / AMI",
        "ROM_CMN" => "Política común de Option ROM",
        "PCI_COMMON" => "Subsistema PCI: Above 4G Decoding y Resizable BAR",
        "AMITSESetup" => "Configuración del entorno visual AMI TSE",
        "PlatformLang" => "Idioma de la interfaz UEFI (escribible en vivo)",
        "Timeout" => "Tiempo de espera del gestor de arranque EFI en segundos (escribible en vivo)",
        _ => "Variable NVRAM del firmware",
    }
}

/// Valores (apagado, encendido) si el ajuste solo admite Disabled/Enabled.
pub fn switch_values(s: &Setting) -> Option<(u64, u64)> {
    if s.kind == "CheckBox" {
        return Some((0, 1));
    }
    if s.kind != "OneOf" || s.options.len() != 2 {
        return None;
    }
    let find = |label: &str| s.options.iter().find(|o| o.0 == label).map(|o| o.1);
    Some((find("Disabled")?, find("Enabled")?))
}

/// Valor de fábrica del formulario HP, si el catálogo lo conoce.
pub fn factory_value(s: &Setting) -> Option<u64> {
    if let Some((_, value, _)) = s.options.iter().find(|(_, _, default)| *default) {
        return Some(*value);
    }
    let text = s.default.trim();
    let number = text
        .strip_suffix(')')
        .and_then(|t| t.rsplit_once('('))
        .map_or(text, |(_, n)| n);
    number.parse().ok()
}

/// Situación de los cambios programados para el arranque.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pending {
    None,
    /// Se aplicarán en el próximo arranque.
    Scheduled,
    /// Ya se reinició, pero la NVRAM no tiene los valores programados.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Unconfirmed,
    /// La NVRAM ya contiene los valores programados.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Applied,
}

/// Indica si el firmware guarda este número en milivatios.
pub fn is_milliwatts(s: &Setting) -> bool {
    s.kind == "Numeric" && s.width >= 4 && s.help.contains("Milli Watts")
}

/// Texto corto de un valor numérico, sin el número interno del firmware.
pub fn value_label(s: &Setting, value: u64) -> String {
    if let Some((text, _, _)) = s.options.iter().find(|(_, v, _)| *v == value) {
        return text.clone();
    }
    match s.kind.as_str() {
        "CheckBox" if value == 0 => "Disabled".into(),
        "CheckBox" if value == 1 => "Enabled".into(),
        "Numeric" if is_milliwatts(s) => {
            format!("{} W", value as f64 / 1000.0)
        }
        "Numeric" => value.to_string(),
        _ => format!("0x{value:X}"),
    }
}

/// Texto corto del valor actual.
pub fn short_value(s: &Setting, data: &[u8]) -> String {
    match s.kind.as_str() {
        "OneOf" | "CheckBox" | "Numeric" => read_unsigned(data, s.offset, s.width)
            .map_or_else(|| "—".into(), |v| value_label(s, v)),
        _ => {
            let text = decode_value(s, data);
            if text.is_empty() { "—".into() } else { text }
        }
    }
}

pub fn recommended_setting(s: &Setting) -> String {
    match (s.var.as_str(), s.offset) {
        ("CpuSetup", 0x43) => "Disabled (0) — desbloquea MSR 0xE2 para energía nativa".to_string(),
        ("CpuSetup", 0xDF) => "Disabled (0)".to_string(),
        ("SaSetup", 0x84) => "64M (2) o 128M (4) — estándar seguro (evitar >512M)".to_string(),
        ("SaSetup", 0x85) => "MAX (3)".to_string(),
        ("SaSetup", 0x87) => "Disabled (0) (o Enabled con DisableIoMapper)".to_string(),
        ("SaSetup", 0x88) | ("PCI_COMMON", 0x3) => "Enabled (1)".to_string(),
        ("SaSetup", 0x101) => "Disabled (0) — requerido sin driver Intel VMD".to_string(),
        ("SaSetup", 0x13D) => "Disabled (0) — inicialización completa USB/PCIe".to_string(),
        ("SaSetup", 0x431) | ("PCI_COMMON", 0x4) => "Disabled (0)".to_string(),
        ("PchSetup", 0x49) => "AHCI (0)".to_string(),
        ("PchSetup", 0xC) => "Disabled (0) — evita despertares falsos en S3".to_string(),
        ("PchSetup", 0x4CF) => "Enabled (1)".to_string(),
        ("Setup", 0xA45) | ("SecureBootSetup", 0x0) => "Disabled (0) (OpenCore / Linux sin firmar)".to_string(),
        ("Setup", 0x990) => "S3 (Suspend to RAM) (2)".to_string(),
        ("UsbSupport", 0x2B) => "Enabled (1)".to_string(),
        _ => {
            if !s.default.is_empty() {
                s.default.clone()
            } else if let Some((label, val, _)) = s.options.iter().find(|(_, _, d)| *d) {
                format!("{label} ({val})")
            } else {
                "Mantener valor actual".to_string()
            }
        }
    }
}

pub fn is_key_setting(s: &Setting) -> bool {
    matches!(
        (s.var.as_str(), s.offset),
        ("CpuSetup", 0x43)       // CFG Lock
            | ("CpuSetup", 0xDF) // Overclocking Lock
            | ("SaSetup", 0x84)  // DVMT Pre-Allocated
            | ("SaSetup", 0x85)  // DVMT Total Gfx Mem
            | ("SaSetup", 0x87)  // VT-d
            | ("SaSetup", 0x88)  // Above 4GB MMIO BIOS assignment
            | ("SaSetup", 0x101) // Enable VMD controller
            | ("SaSetup", 0x13D) // Fast Boot
            | ("SaSetup", 0x431) // PCIE Resizable BAR Support
            | ("PCI_COMMON", 0x3) // Above 4G Decoding
            | ("PCI_COMMON", 0x4) // Re-Size BAR Support
            | ("PchSetup", 0x1B) // RTC Memory Lock
            | ("PchSetup", 0x1C) // BIOS Lock
            | ("PchSetup", 0x49) // SATA Mode Selection
            | ("PchSetup", 0xC)  // Wake on LAN Enable
            | ("PchSetup", 0x4CF) // HD Audio
            | ("Setup", 0x990)   // ACPI Sleep State
            | ("Setup", 0xA45)   // Secure Boot
            | ("SecureBootSetup", 0x0) // Secure Boot
            | ("UsbSupport", 0x2B) // XHCI Hand-off
    )
}

pub fn high_risk_reason(s: &Setting, new_bytes: &[u8]) -> Option<&'static str> {
    let val = read_unsigned(new_bytes, 0, new_bytes.len())?;
    if is_dvmt_prealloc(s) && (0x11..0xF0).contains(&val) {
        return Some("DVMT Pre-Allocated > 512M reserva RAM fija y puede impedir el arranque");
    }
    match (s.var.as_str(), s.offset) {
        ("SaSetup", 0xC0) if val == 0 => {
            Some("Desactivar Internal Graphics puede dejar el portátil sin salida de vídeo")
        }
        ("SaSetup", 0xBA) if val == 1 || val == 2 => {
            Some("Cambiar Primary Display fuera de Auto/IGFX puede dejar sin imagen la pantalla")
        }
        ("PchSetup", 0x1C) if val == 0 => {
            Some("Desactivar BIOS Lock reduce la protección contra escritura del firmware SPI")
        }
        _ => None,
    }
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
    fn machine_validation_rejects_other_hardware() {
        let cat = Catalog::load().unwrap();
        let good = Machine {
            product: cat.model.clone(),
            board: cat.board.clone(),
            bios: cat.bios.clone(),
            ..Default::default()
        };
        assert!(good.validate(&cat).is_ok());
        let hidden = Machine { product: String::new(), ..good.clone() };
        assert_eq!(hidden.validate(&cat).is_ok(), cfg!(target_os = "macos"));
        for bad in [
            Machine { product: "Otro".into(), ..good.clone() },
            Machine { board: "85F7".into(), ..good.clone() },
            Machine { board: String::new(), ..good.clone() },
            Machine { bios: "desconocida".into(), ..good.clone() },
        ] {
            assert!(bad.validate(&cat).is_err());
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

    #[test]
    fn gms_prealloc_matches_intel_encoding() {
        assert_eq!(gms_prealloc_mib(0), Some(0));
        assert_eq!(gms_prealloc_mib(1), Some(32));
        assert_eq!(gms_prealloc_mib(5), Some(160));
        assert_eq!(gms_prealloc_mib(0x06), Some(192));
        assert_eq!(gms_prealloc_mib(0x10), Some(512));
        assert_eq!(gms_prealloc_mib(0x18), Some(768));
        assert_eq!(gms_prealloc_mib(0x20), Some(1024));
        assert_eq!(gms_prealloc_mib(0x30), Some(1536));
        assert_eq!(gms_prealloc_mib(0x40), Some(2048));
        assert_eq!(gms_prealloc_mib(0xF0), Some(4));
        assert_eq!(gms_prealloc_mib(0xF7), Some(32));
        assert_eq!(gms_prealloc_mib(0xFE), Some(60));
        assert_eq!(gms_prealloc_mib(0xFF), None);
    }

    #[test]
    fn dvmt_prealloc_lists_hidden_ggc_sizes() {
        let cat = Catalog::load().unwrap();
        let setting = cat
            .settings
            .iter()
            .find(|s| is_dvmt_prealloc(s))
            .expect("DVMT Pre-Allocated");
        let values: Vec<u64> = setting.options.iter().map(|(_, value, _)| *value).collect();
        let mut unique = values.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), values.len(), "DVMT no debe repetir valores");
        assert!(values.contains(&0), "0M del menú HP");
        assert!(values.contains(&4), "128M del menú HP");
        assert!(values.contains(&0xFE), "60M del menú HP");
        for value in 0x06..=0x20 {
            assert!(
                values.contains(&value),
                "falta el tamaño GGC 0x{value:02X} ({}M)",
                gms_prealloc_mib(value).unwrap()
            );
            assert!(option_is_extended(setting, value));
        }
        assert!(values.contains(&0x30));
        assert!(values.contains(&0x40));
        assert!(!option_is_extended(setting, 4));
        assert!(!option_is_extended(setting, 0xF7));
        assert_eq!(values.len(), 50);

        let mut data = vec![0u8; setting.offset + setting.width];
        data[setting.offset] = 0x10;
        assert_eq!(decode_value(setting, &data), "512M (16)");
        data[setting.offset] = 0x20;
        assert_eq!(decode_value(setting, &data), "1024M (32)");
        data[setting.offset] = 0xF7;
        assert_eq!(decode_value(setting, &data), "32M (F7) (247)");
    }

    #[test]
    fn aperture_includes_2048mb() {
        let cat = Catalog::load().unwrap();
        let setting = cat
            .settings
            .iter()
            .find(|s| is_aperture_size(s))
            .expect("Aperture Size");
        assert!(setting.options.iter().any(|(label, value, _)| {
            label == "2048MB" && *value == 15
        }));
        assert!(option_is_extended(setting, 15));
        assert!(!option_is_extended(setting, 7));
    }

    #[test]
    fn switches_use_the_firmware_values() {
        let cat = Catalog::load().unwrap();
        // ALS Support guarda «Enabled» como 2, no como 1.
        let als = cat.setting("SaSetup", 0x38, 1).unwrap();
        assert_eq!(switch_values(als), Some((0, 2)));
        assert_eq!(switch_values(cat.setting("SaSetup", 0x84, 1).unwrap()), None);
    }

    #[test]
    fn factory_values_match_the_catalog_text() {
        let cat = Catalog::load().unwrap();
        for s in cat.settings.iter().filter(|s| s.default.ends_with(')')) {
            let v = factory_value(s).unwrap_or_else(|| panic!("{}: {}", s.name, s.default));
            assert!(s.default.ends_with(&format!("({v})")), "{}: {}", s.name, s.default);
        }
        let pl4 = cat.setting("CpuSetup", 0x2B, 4).unwrap();
        assert_eq!(factory_value(pl4), Some(75000));
        assert_eq!(value_label(pl4, 48000), "48 W");
        assert_eq!(factory_value(cat.setting("SaSetup", 0x84, 1).unwrap()), None);
    }

    #[test]
    fn recommended_setting_is_available_for_every_setting() {
        let cat = Catalog::load().unwrap();
        for s in &cat.settings {
            assert!(!recommended_setting(s).is_empty());
        }
        let cfg_lock = cat.setting("CpuSetup", 0x43, 1).unwrap();
        assert!(recommended_setting(cfg_lock).starts_with("Disabled (0)"));
    }

    #[test]
    fn key_settings_and_risk_detection() {
        let cat = Catalog::load().unwrap();
        let key_count = cat.settings.iter().filter(|s| is_key_setting(s)).count();
        assert!(key_count >= 15);
        let dvmt = cat.setting("SaSetup", 0x84, 1).unwrap();
        assert!(high_risk_reason(dvmt, &[0x10]).is_none());
        assert!(high_risk_reason(dvmt, &[0x20]).is_some());
        assert!(high_risk_reason(dvmt, &[0xF7]).is_none());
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
        if !meta.guid.eq_ignore_ascii_case(&change.guid) {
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
        if !is_editable(setting) {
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
