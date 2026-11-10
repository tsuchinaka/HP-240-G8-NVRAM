use crate::firmware::FirmwareInfo;
use crate::image::BiosImage;
use crate::model::{
    Catalog, Change, Machine, Setting, decode_utf16, decode_value, encode_utf16, gms_prealloc_mib,
    guid_to_efi_bytes, is_aperture_size, is_dvmt_prealloc, is_editable, option_is_extended,
    read_live_var, read_unsigned, write_unsigned,
};
use crate::text_input::TextInput;
use gpui::{
    AnyElement, ClickEvent, Context, Entity, FontWeight, IntoElement, Render, SharedString, Window,
    div, prelude::*, px, rgb, rgba,
};
macro_rules! eid {
    ($($arg:tt)*) => { SharedString::from(format!($($arg)*)) };
}

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Category {
    All,
    Cpu,
    Nvme,
    Memory,
    Security,
    Network,
    Usb,
    Devices,
    Power,
    Graphics,
}

impl Category {
    const ALL: [Category; 10] = [
        Category::All,
        Category::Cpu,
        Category::Graphics,
        Category::Nvme,
        Category::Memory,
        Category::Security,
        Category::Network,
        Category::Usb,
        Category::Devices,
        Category::Power,
    ];

    fn label(self) -> &'static str {
        match self {
            Category::All => "Todo",
            Category::Cpu => "CPU",
            Category::Nvme => "NVMe/PCIe",
            Category::Memory => "Memoria",
            Category::Security => "Seguridad",
            Category::Network => "Red",
            Category::Usb => "USB",
            Category::Devices => "Dispositivos",
            Category::Power => "Energía",
            Category::Graphics => "Gráficos",
        }
    }

    fn matches(self, form: &str) -> bool {
        let f = form.to_lowercase();
        match self {
            Category::All => true,
            Category::Cpu => [
                "cpu",
                "processor",
                "power & performance",
                "turbo",
                "c-state",
                "overclock",
                "voltage",
                "p-state",
                "uncore",
                "ring",
                "gt ",
                "pll",
                "thermal",
                "acoustic",
                "race to halt",
                "tdp",
                "power limit",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Nvme => [
                "nvme",
                "pci",
                "vmd",
                "sata",
                "rst",
                "storage",
                "root port",
                "thunderbolt",
                "tcss",
                "pcie",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Memory => ["memory", "dram", "ddr", "system agent", "sa configuration"]
                .iter()
                .any(|k| f.contains(k)),
            Category::Security => [
                "security",
                "secure boot",
                "tpm",
                "trusted",
                "bios",
                "guard",
                "dma",
                "txt",
                "sgx",
                "iommu",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Network => [
                "network",
                "connectivity",
                "wireless",
                "lan",
                "bluetooth",
                "wlan",
                "pxe",
                "ipv4",
                "ipv6",
                "wifi",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Usb => f.contains("usb"),
            Category::Devices => [
                "camera",
                "audio",
                "microphone",
                "built-in device",
                "sensor",
                "sdio",
                "card reader",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Power => [
                "power",
                "battery",
                "thermal",
                "fan",
                "acpi",
                "d3cold",
                "wake",
                "energy",
                "rtc",
                "tdp",
                "power limit",
            ]
            .iter()
            .any(|k| f.contains(k)),
            Category::Graphics => ["graphic", "display", "igfx", "igd", "gop"]
                .iter()
                .any(|k| f.contains(k)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OptionFilter {
    All,
    Menu,
    From128,
    From512,
}

impl OptionFilter {
    const DVMT: [OptionFilter; 4] = [
        OptionFilter::All,
        OptionFilter::Menu,
        OptionFilter::From128,
        OptionFilter::From512,
    ];

    fn label(self) -> &'static str {
        match self {
            OptionFilter::All => "Todas",
            OptionFilter::Menu => "Menú HP",
            OptionFilter::From128 => "≥128M",
            OptionFilter::From512 => "≥512M",
        }
    }

    fn id_suffix(self) -> &'static str {
        match self {
            OptionFilter::All => "all",
            OptionFilter::Menu => "menu",
            OptionFilter::From128 => "128",
            OptionFilter::From512 => "512",
        }
    }
}

fn form_priority(form: &str) -> u8 {
    let f = form.to_lowercase();
    if form == "CPU Configuration" {
        0
    } else if f.contains("cpu") || f.contains("processor") {
        1
    } else if f.contains("system agent") {
        2
    } else if f.contains("memory") {
        3
    } else if f.contains("pci") || f.contains("vmd") || f.contains("sata") || f.contains("nvme") {
        4
    } else if f.contains("security") || f.contains("secure") || f.contains("tpm") {
        5
    } else if f.contains("connectivity") || f.contains("network") || f.contains("wireless") {
        6
    } else if f.contains("usb") {
        7
    } else if f.contains("power") || f.contains("thermal") || f.contains("battery") {
        8
    } else {
        9
    }
}

struct VarState {
    attrs: u32,
    original: Vec<u8>,
    current: Vec<u8>,
}

enum Modal {
    Options { setting: Rc<Setting> },
    Numeric { setting: Rc<Setting> },
    Text { setting: Rc<Setting> },
    Info { title: SharedString, message: SharedString },
}

pub struct EditorApp {
    catalog: Rc<Catalog>,
    machine: Machine,
    vars: HashMap<String, VarState>,
    forms: Vec<(String, usize)>,
    selected_form: SharedString,
    category: Category,
    search_input: Entity<TextInput>,
    edit_input: Entity<TextInput>,
    search: String,
    option_filter: OptionFilter,
    modal: Option<Modal>,
    status: SharedString,
    fatal: Option<SharedString>,
    image: Option<BiosImage>,
    image_error: Option<SharedString>,
    firmware: FirmwareInfo,
}

impl EditorApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let catalog = Rc::new(Catalog::load().expect("catálogo embebido inválido"));
        let machine = Machine::read();
        let fatal = machine.validate(&catalog).err().map(SharedString::from);

        let mut forms: Vec<(String, usize)> = Vec::new();
        for s in &catalog.settings {
            if let Some((_, count)) = forms.iter_mut().find(|(f, _)| f == &s.form) {
                *count += 1;
            } else {
                forms.push((s.form.clone(), 1));
            }
        }
        forms.sort_by_key(|(form, _)| (form_priority(form), form.to_lowercase()));

        let initial_form = forms
            .iter()
            .find(|(f, _)| f == "CPU Configuration")
            .map(|(f, _)| f.clone())
            .or_else(|| forms.first().map(|(f, _)| f.clone()))
            .unwrap_or_else(|| "CPU Configuration".to_string());

        let search_input = cx.new(|cx| TextInput::new(cx, "Buscar nombre, variable u offset..."));
        let edit_input = cx.new(|cx| TextInput::new(cx, "Valor"));

        let image_path = std::env::var("HP_NVRAM_IMAGE")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                let p = PathBuf::from("/home/tsu/Documents/HP/08819.bin");
                if p.exists() { Some(p) } else { None }
            })
            .or_else(|| {
                let p = PathBuf::from("08819.bin");
                if p.exists() { Some(p) } else { None }
            })
            .unwrap_or_else(|| PathBuf::from("/home/tsu/Documents/HP/08819.bin"));
        let (image, image_error) = match BiosImage::open(&image_path, &catalog.variables) {
            Ok(img) => (Some(img), None),
            Err(e) => (None, Some(SharedString::from(format!("{}", e)))),
        };

        let mut app = Self {
            catalog,
            machine,
            vars: HashMap::new(),
            forms,
            selected_form: if std::env::var("HP_NVRAM_START").as_deref() == Ok("firmware") {
                "__FIRMWARE__".into()
            } else {
                initial_form.into()
            },
            category: Category::All,
            search_input: search_input.clone(),
            edit_input,
            search: String::new(),
            option_filter: OptionFilter::All,
            modal: None,
            status: "Listo. Edición offline de la imagen; HP bloquea la escritura en vivo de Setup/CpuSetup/...".into(),
            fatal,
            image,
            image_error,
            firmware: FirmwareInfo::default(),
        };
        app.reload();
        cx.observe(&search_input, |this, _, cx| {
            let text = this.search_input.read(cx).content().to_string();
            if this.search != text {
                this.search = text;
                cx.notify();
            }
        })
        .detach();
        cx.notify();
        app
    }

    fn reload(&mut self) {
        self.vars.clear();
        let mut missing = Vec::new();
        for meta in &self.catalog.variables {
            match read_live_var(meta) {
                Ok(live) => {
                    self.vars.insert(
                        meta.name.clone(),
                        VarState {
                            attrs: live.attrs,
                            original: live.data.clone(),
                            current: live.data,
                        },
                    );
                }
                Err(e) => missing.push(format!("{}: {}", meta.name, e)),
            }
        }
        let image_status = match &self.image {
            Some(img) => format!("imagen editable: {}", img.path.display()),
            None => match &self.image_error {
                Some(e) => format!("imagen no disponible: {}", e),
                None => "imagen no disponible".to_string(),
            },
        };
        if missing.is_empty() {
            self.status = format!(
                "{} variables cargadas. {} ajustes en {} formularios. {}.",
                self.vars.len(),
                self.catalog.settings.len(),
                self.forms.len(),
                image_status
            )
            .into();
        } else {
            self.status = format!(
                "Faltan variables: {}. {}.",
                missing.join("; "),
                image_status
            )
            .into();
        }
        self.refresh_firmware();
    }

    fn refresh_firmware(&mut self) {
        let me_setup = self.vars.get("MeSetup").map(|v| v.current.as_slice());
        let me_storage = self
            .vars
            .get("MeSetupStorage")
            .map(|v| v.current.as_slice());
        self.firmware = crate::firmware::collect(self.image.as_ref(), me_setup, me_storage);
    }

    fn var_state(&self, var: &str) -> Option<&VarState> {
        self.vars.get(var)
    }

    fn current_slice(&self, s: &Setting) -> Option<&[u8]> {
        self.var_state(&s.var)?
            .current
            .get(s.offset..s.offset + s.width)
    }

    fn original_slice(&self, s: &Setting) -> Option<&[u8]> {
        self.var_state(&s.var)?
            .original
            .get(s.offset..s.offset + s.width)
    }

    fn is_changed(&self, s: &Setting) -> bool {
        match (self.current_slice(s), self.original_slice(s)) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        }
    }

    fn changed_count(&self) -> usize {
        self.catalog
            .settings
            .iter()
            .filter(|s| self.is_changed(s))
            .count()
    }

    fn set_bytes(&mut self, s: &Setting, bytes: &[u8], cx: &mut Context<Self>) {
        let Some(state) = self.vars.get_mut(&s.var) else {
            self.status = format!("Variable {} no disponible", s.var).into();
            cx.notify();
            return;
        };
        if s.offset + s.width > state.current.len() || bytes.len() != s.width {
            self.status = "Rango de escritura inválido".into();
            cx.notify();
            return;
        }
        state.current[s.offset..s.offset + s.width].copy_from_slice(bytes);
        cx.notify();
    }

    fn set_unsigned(&mut self, s: &Setting, value: u64, cx: &mut Context<Self>) {
        let Some(state) = self.vars.get_mut(&s.var) else {
            return;
        };
        write_unsigned(&mut state.current, s.offset, s.width, value);
        cx.notify();
    }

    fn toggle_checkbox(&mut self, s: &Setting, cx: &mut Context<Self>) {
        let Some(raw) = self.current_slice(s) else { return };
        let v = raw.first().copied().unwrap_or(0);
        let new = if v == 0 { 1 } else { 0 };
        self.set_unsigned(s, new, cx);
    }

    fn adjust_numeric(&mut self, s: &Setting, direction: i64, factor: u64, cx: &mut Context<Self>) {
        let Some(state) = self.var_state(&s.var) else { return };
        let Some(current) = read_unsigned(&state.current, s.offset, s.width) else {
            return;
        };
        let step = s.step.unwrap_or(1).max(1) * factor;
        let delta = step as i128 * direction as i128;
        let mut new = current as i128 + delta;
        if let Some(min) = s.min {
            new = new.max(min as i128);
        } else {
            new = new.max(0);
        }
        if let Some(max) = s.max {
            new = new.min(max as i128);
        } else {
            let max = if s.width >= 8 {
                u64::MAX
            } else {
                (1u64 << (s.width * 8)) - 1
            };
            new = new.min(max as i128);
        }
        self.set_unsigned(s, new.max(0) as u64, cx);
    }

    fn undo_setting(&mut self, s: &Setting, cx: &mut Context<Self>) {
        let Some(original) = self.original_slice(s).map(|b| b.to_vec()) else {
            return;
        };
        self.set_bytes(s, &original, cx);
    }

    fn open_options(&mut self, s: Rc<Setting>, cx: &mut Context<Self>) {
        self.option_filter = OptionFilter::All;
        self.modal = Some(Modal::Options { setting: s });
        cx.notify();
    }

    fn open_numeric(&mut self, s: Rc<Setting>, cx: &mut Context<Self>) {
        if let Some(state) = self.var_state(&s.var) {
            if let Some(v) = read_unsigned(&state.current, s.offset, s.width) {
                self.edit_input
                    .update(cx, |input, cx| input.set_content(v.to_string(), cx));
            }
        }
        self.modal = Some(Modal::Numeric { setting: s });
        cx.notify();
    }

    fn open_text(&mut self, s: Rc<Setting>, cx: &mut Context<Self>) {
        if let Some(raw) = self.current_slice(&s) {
            let text = decode_utf16(raw);
            self.edit_input
                .update(cx, |input, cx| input.set_content(text, cx));
        }
        self.modal = Some(Modal::Text { setting: s });
        cx.notify();
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    fn apply_numeric_input(&mut self, s: Rc<Setting>, cx: &mut Context<Self>) {
        let text = self.edit_input.read(cx).content().to_string();
        let text = text.trim().replace('_', "");
        let value = if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
            u64::from_str_radix(hex, 16).ok()
        } else {
            text.parse::<u64>().ok()
        };
        if let Some(mut v) = value {
            if let Some(min) = s.min {
                v = v.max(min);
            }
            if let Some(max) = s.max {
                v = v.min(max);
            }
            let width_max = if s.width >= 8 {
                u64::MAX
            } else {
                (1u64 << (s.width * 8)) - 1
            };
            self.set_unsigned(&s, v.min(width_max), cx);
            self.close_modal(cx);
        } else {
            self.status = "Valor numérico inválido".into();
            cx.notify();
        }
    }

    fn apply_text_input(&mut self, s: Rc<Setting>, cx: &mut Context<Self>) {
        let text = self.edit_input.read(cx).content().to_string();
        let max = s.max_chars.unwrap_or(s.width / 2);
        let chars = text.encode_utf16().count();
        if chars > max {
            self.status = format!("Máximo {} caracteres para este campo", max).into();
            cx.notify();
            return;
        }
        let bytes = encode_utf16(&text, s.width);
        self.set_bytes(&s, &bytes, cx);
        self.close_modal(cx);
    }

    fn collect_changes(&self) -> Vec<Change> {
        let mut changes = Vec::new();
        for s in &self.catalog.settings {
            if !self.is_changed(s) {
                continue;
            }
            let (Some(current), Some(original)) = (self.current_slice(s), self.original_slice(s))
            else {
                continue;
            };
            changes.push(Change {
                var: s.var.clone(),
                guid: s.guid.clone(),
                offset: s.offset,
                width: s.width,
                before: hex::encode(original),
                after: hex::encode(current),
            });
        }
        changes
    }

    fn discard_changes(&mut self, cx: &mut Context<Self>) {
        for state in self.vars.values_mut() {
            state.current.clone_from(&state.original);
        }
        self.status = "Cambios descartados; se muestran los valores actuales de NVRAM.".into();
        cx.notify();
    }

    fn build_uefi_patch(&self, changes: &[Change]) -> Vec<u8> {
        let mut names: Vec<&str> = changes.iter().map(|c| c.var.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        let mut out = Vec::new();
        out.extend_from_slice(b"HPNV");
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&(names.len() as u16).to_le_bytes());
        for name in names {
            let Some(state) = self.vars.get(name) else { continue };
            let Some(meta) = self.catalog.var(name) else { continue };
            let Ok(guid) = guid_to_efi_bytes(&meta.guid) else { continue };
            out.extend_from_slice(&guid);
            out.extend_from_slice(&state.attrs.to_le_bytes());
            let units: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            out.extend_from_slice(&((units.len() * 2) as u16).to_le_bytes());
            for u in units {
                out.extend_from_slice(&u.to_le_bytes());
            }
            out.extend_from_slice(&(state.current.len() as u32).to_le_bytes());
            out.extend_from_slice(&state.current);
        }
        out
    }

    fn apply_uefi(&mut self, cx: &mut Context<Self>) {
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes.".into();
            cx.notify();
            return;
        }
        let patch = self.build_uefi_patch(&changes);
        let path = std::env::temp_dir().join(format!(
            "hp-nvram-uefi-{}.bin",
            std::process::id()
        ));
        let write_result = (|| -> std::io::Result<()> {
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&path)?;
            f.write_all(&patch)?;
            Ok(())
        })();
        if let Err(e) = write_result {
            self.status = format!("No se pudo crear el parche UEFI: {}", e).into();
            cx.notify();
            return;
        }
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                self.status = format!("No se pudo obtener el ejecutable: {}", e).into();
                cx.notify();
                return;
            }
        };
        let pkexec = if std::path::Path::new("/usr/bin/pkexec").exists() {
            "/usr/bin/pkexec"
        } else {
            "pkexec"
        };
        self.status = "Instalando helper UEFI y programando el reinicio...".into();
        cx.notify();
        let output = Command::new(pkexec)
            .arg(&exe)
            .arg("--install-uefi")
            .arg(&path)
            .output();
        let _ = fs::remove_file(&path);
        match output {
            Ok(out) if out.status.success() => {
                let mut vars: Vec<&str> = changes.iter().map(|c| c.var.as_str()).collect();
                vars.sort_unstable();
                vars.dedup();
                let nvars = vars.len();
                // Los cambios ya están en el parche del ESP: dejamos de
                // mostrarlos como pendientes en la sesión actual.
                for state in self.vars.values_mut() {
                    state.original.clone_from(&state.current);
                }
                let message = format!(
                    "Se programaron {} variable(s) para el próximo reinicio.\n\nReinicia el equipo para que el helper UEFI las aplique. Se ejecutará una sola vez y después volverá tu arranque normal.\n\nPodrás ver el resultado con el botón «Log UEFI» o en /boot/EFI/hp-nvram/result.txt.",
                    nvars
                );
                self.status = "Cambios programados. Reinicia para aplicarlos.".into();
                self.modal = Some(Modal::Info {
                    title: "Cambios programados".into(),
                    message: message.into(),
                });
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                self.status = format!(
                    "No se pudo programar (código {:?}): {} {}",
                    out.status.code(),
                    err,
                    stdout
                )
                .into();
            }
            Err(e) => {
                self.status = format!("No se pudo ejecutar pkexec: {}", e).into();
            }
        }
        cx.notify();
    }

    fn show_uefi_log(&mut self, cx: &mut Context<Self>) {
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                self.status = format!("No se pudo obtener el ejecutable: {}", e).into();
                cx.notify();
                return;
            }
        };
        let pkexec = if std::path::Path::new("/usr/bin/pkexec").exists() {
            "/usr/bin/pkexec"
        } else {
            "pkexec"
        };
        match Command::new(pkexec)
            .arg(&exe)
            .arg("--uefi-log")
            .output()
        {
            Ok(out) => {
                let text = if out.status.success() {
                    String::from_utf8_lossy(&out.stdout).to_string()
                } else {
                    format!(
                        "ERROR: {} {}",
                        String::from_utf8_lossy(&out.stderr),
                        String::from_utf8_lossy(&out.stdout)
                    )
                };
                self.status = text.trim().replace('\n', " | ").into();
            }
            Err(e) => {
                self.status = format!("No se pudo ejecutar pkexec: {}", e).into();
            }
        }
        cx.notify();
    }

    fn save_image(&mut self, cx: &mut Context<Self>) {
        let Some(image) = &self.image else {
            self.status = match &self.image_error {
                Some(e) => format!("No hay imagen editable: {}", e).into(),
                None => "No hay imagen editable. Define HP_NVRAM_IMAGE.".into(),
            };
            cx.notify();
            return;
        };
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes.".into();
            cx.notify();
            return;
        }
        let output = image.default_output_path();
        match image.save_with_changes(&output, &changes) {
            Ok(path) => {
                self.status = format!(
                    "Imagen modificada guardada en {}. Firma .sig invalidada: NO la flashes con HP Update; usa programador SPI o un método que acepte imágenes sin firmar. Reinicia/resetea NVRAM para que la BIOS cargue los valores.",
                    path.display()
                )
                .into();
            }
            Err(e) => {
                self.status = format!("No se pudo guardar la imagen: {:#}", e).into();
            }
        }
        cx.notify();
    }

    fn forms_filtered(&self) -> Vec<(String, usize)> {
        let q = self.search.to_lowercase();
        self.forms
            .iter()
            .filter(|(form, _)| self.category.matches(form))
            .filter(|(form, _)| {
                if q.is_empty() {
                    return true;
                }
                if form.to_lowercase().contains(&q) {
                    return true;
                }
                self.catalog.settings.iter().any(|s| {
                    s.form == *form
                        && (s.name.to_lowercase().contains(&q)
                            || s.var.to_lowercase().contains(&q)
                            || format!("0x{:x}", s.offset).contains(&q))
                })
            })
            .cloned()
            .collect()
    }

    fn matches_search(&self, s: &Setting) -> bool {
        if self.search.is_empty() {
            return true;
        }
        let q = self.search.to_lowercase();
        s.name.to_lowercase().contains(&q)
            || s.var.to_lowercase().contains(&q)
            || s.form.to_lowercase().contains(&q)
            || format!("0x{:x}", s.offset).contains(&q)
            || format!("{}", s.offset).contains(&q)
    }

    fn visible_settings(&self) -> (Vec<Rc<Setting>>, bool) {
        if self.selected_form.as_ref() == "__CHANGES__" {
            let mut v: Vec<_> = self
                .catalog
                .settings
                .iter()
                .filter(|s| self.is_changed(s) && self.matches_search(s))
                .cloned()
                .collect();
            v.sort_by(|a, b| (a.form.clone(), a.offset).cmp(&(b.form.clone(), b.offset)));
            return (v, false);
        }
        if !self.search.is_empty() {
            let mut v: Vec<_> = self
                .catalog
                .settings
                .iter()
                .filter(|s| self.matches_search(s))
                .cloned()
                .collect();
            v.sort_by(|a, b| (a.form.clone(), a.offset).cmp(&(b.form.clone(), b.offset)));
            let truncated = v.len() > 600;
            v.truncate(600);
            return (v, truncated);
        }
        let mut v: Vec<_> = self
            .catalog
            .settings
            .iter()
            .filter(|s| s.form == self.selected_form.as_ref())
            .cloned()
            .collect();
        v.sort_by_key(|s| s.offset);
        (v, false)
    }

    fn select_form(&mut self, form: String, cx: &mut Context<Self>) {
        self.selected_form = form.into();
        self.search_input.update(cx, |input, _cx| input.reset());
        self.search.clear();
        cx.notify();
    }

    fn select_category(&mut self, category: Category, cx: &mut Context<Self>) {
        self.category = category;
        let forms = self.forms_filtered();
        if !forms
            .iter()
            .any(|(f, _)| f.as_str() == self.selected_form.as_ref())
        {
            if let Some((first, _)) = forms.first() {
                self.selected_form = first.clone().into();
            }
        }
        cx.notify();
    }

    fn render_value_control(&self, s: Rc<Setting>, cx: &mut Context<Self>) -> AnyElement {
        let unavailable = self.var_state(&s.var).is_none();
        let value = if unavailable {
            "variable no disponible".to_string()
        } else {
            decode_value(&s, &self.var_state(&s.var).unwrap().current)
        };
        let changed = self.is_changed(&s);

        if unavailable {
            return div()
                .text_xs()
                .text_color(rgb(0xF85149))
                .child(value)
                .into_any_element();
        }

        if !is_editable(&s) {
            return div()
                .flex()
                .flex_col()
                .items_end()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .text_color(if changed { rgb(0xD29922) } else { rgb(0xE6EDF3) })
                        .child(value),
                )
                .child(div().text_xs().text_color(rgb(0x8B949E)).child("solo lectura"))
                .into_any_element();
        }

        match s.kind.as_str() {
            "CheckBox" => {
                let label = if value.starts_with("Enabled") { "Enabled" } else { "Disabled" };
                let color = if label == "Enabled" { rgb(0x3FB950) } else { rgb(0x8B949E) };
                let click = s.clone();
                div()
                    .id(eid!("toggle-{}-{}", s.var, s.offset))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .border_color(if changed { rgb(0xD29922) } else { rgb(0x30363D) })
                    .bg(rgb(0x21262D))
                    .text_sm()
                    .text_color(color)
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x30363D)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.toggle_checkbox(&click, cx);
                    }))
                    .child(label)
                    .into_any_element()
            }
            "OneOf" => {
                let click = s.clone();
                let undo = s.clone();
                let shown = if is_dvmt_prealloc(&s) {
                    format!("{value} · {} opciones", s.options.len())
                } else {
                    value
                };
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(eid!("oneof-{}-{}", s.var, s.offset))
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { rgb(0xD29922) } else { rgb(0x30363D) })
                            .bg(rgb(0x21262D))
                            .text_sm()
                            .text_color(if changed { rgb(0xD29922) } else { rgb(0xE6EDF3) })
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_options(click.clone(), cx);
                            }))
                            .child(shown),
                    )
                    .child(
                        div()
                            .id(eid!("oneof-undo-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .text_xs()
                            .text_color(rgb(0x8B949E))
                            .cursor_pointer()
                            .hover(|d| d.text_color(rgb(0xE6EDF3)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.undo_setting(&undo, cx);
                            }))
                            .child("↶"),
                    )
                    .into_any_element()
            }
            "Numeric" => {
                let minus = s.clone();
                let plus = s.clone();
                let edit = s.clone();
                let undo = s.clone();
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(eid!("num-minus-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(0x21262D))
                            .border_1()
                            .border_color(rgb(0x30363D))
                            .text_sm()
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                let factor = if event.modifiers().shift { 10 } else { 1 };
                                this.adjust_numeric(&minus, -1, factor, cx);
                            }))
                            .child("−"),
                    )
                    .child(
                        div()
                            .id(eid!("num-edit-{}-{}", s.var, s.offset))
                            .px_3()
                            .py_1()
                            .min_w(px(120.))
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { rgb(0xD29922) } else { rgb(0x30363D) })
                            .bg(rgb(0x21262D))
                            .text_sm()
                            .text_color(if changed { rgb(0xD29922) } else { rgb(0xE6EDF3) })
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_numeric(edit.clone(), cx);
                            }))
                            .child(value),
                    )
                    .child(
                        div()
                            .id(eid!("num-plus-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(0x21262D))
                            .border_1()
                            .border_color(rgb(0x30363D))
                            .text_sm()
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                let factor = if event.modifiers().shift { 10 } else { 1 };
                                this.adjust_numeric(&plus, 1, factor, cx);
                            }))
                            .child("+"),
                    )
                    .child(
                        div()
                            .id(eid!("num-undo-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .text_xs()
                            .text_color(rgb(0x8B949E))
                            .cursor_pointer()
                            .hover(|d| d.text_color(rgb(0xE6EDF3)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.undo_setting(&undo, cx);
                            }))
                            .child("↶"),
                    )
                    .into_any_element()
            }
            "String" => {
                let click = s.clone();
                let undo = s.clone();
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(eid!("str-{}-{}", s.var, s.offset))
                            .px_3()
                            .py_1()
                            .max_w(px(260.))
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { rgb(0xD29922) } else { rgb(0x30363D) })
                            .bg(rgb(0x21262D))
                            .text_sm()
                            .text_color(if changed { rgb(0xD29922) } else { rgb(0xE6EDF3) })
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_text(click.clone(), cx);
                            }))
                            .child(if value.is_empty() { "—".to_string() } else { value }),
                    )
                    .child(
                        div()
                            .id(eid!("str-undo-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .text_xs()
                            .text_color(rgb(0x8B949E))
                            .cursor_pointer()
                            .hover(|d| d.text_color(rgb(0xE6EDF3)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.undo_setting(&undo, cx);
                            }))
                            .child("↶"),
                    )
                    .into_any_element()
            }
            _ => div()
                .text_sm()
                .text_color(rgb(0x8B949E))
                .child("solo lectura")
                .into_any_element(),
        }
    }

    fn render_options(&self, setting: &Rc<Setting>, cx: &mut Context<Self>) -> AnyElement {
        let current = self
            .current_slice(setting)
            .and_then(|b| read_unsigned(b, 0, b.len()));
        let dvmt = is_dvmt_prealloc(setting);
        let mut options = setting.options.clone();
        if dvmt {
            options.sort_by_key(|(_, value, _)| {
                (gms_prealloc_mib(*value).unwrap_or(u32::MAX), *value)
            });
            options.retain(|(_, value, _)| match self.option_filter {
                OptionFilter::All => true,
                OptionFilter::Menu => !option_is_extended(setting, *value),
                OptionFilter::From128 => gms_prealloc_mib(*value).unwrap_or(0) >= 128,
                OptionFilter::From512 => gms_prealloc_mib(*value).unwrap_or(0) >= 512,
            });
        }

        let extra = setting
            .options
            .iter()
            .filter(|(_, value, _)| option_is_extended(setting, *value))
            .count();
        let summary = if extra > 0 {
            format!(
                "{} opciones · {} del menú HP · {} extra{}",
                setting.options.len(),
                setting.options.len() - extra,
                extra,
                if options.len() == setting.options.len() {
                    String::new()
                } else {
                    format!(" · mostrando {}", options.len())
                }
            )
        } else {
            format!("{} opciones", setting.options.len())
        };

        let mut body = div().flex().flex_col().gap_2();
        if dvmt {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(rgb(0xD29922))
                    .child("HP solo lista hasta 160M y el rango 4–60M. Los valores «extra» no están en ese menú: Tiger Lake los lee del registro GGC como N×32 MiB (0x10 = 512M, 0x20 = 1024M, 0x40 = 2048M). Reservan RAM fija. Por encima de 512M el equipo puede no arrancar; en ese caso vuelve a 128M o 160M."),
            );
        } else if is_aperture_size(setting) {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(rgb(0xD29922))
                    .child("2048MB está en el FSP de Intel (valor 15) y en la ayuda de este ajuste, pero HP no lo lista. Exige CSM desactivado y MMIO por encima de 4 GB."),
            );
        }
        body = body.child(
            div()
                .text_xs()
                .text_color(rgb(0x8B949E))
                .child(summary),
        );

        if dvmt {
            let mut filters = div().flex().flex_wrap().gap_1();
            for filter in OptionFilter::DVMT {
                let selected = self.option_filter == filter;
                filters = filters.child(
                    div()
                        .id(eid!("opt-filter-{}", filter.id_suffix()))
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .bg(if selected { rgb(0x1F6FEB) } else { rgb(0x21262D) })
                        .text_color(if selected { rgb(0xFFFFFF) } else { rgb(0xC9D1D9) })
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(0x30363D)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.option_filter = filter;
                            cx.notify();
                        }))
                        .child(filter.label()),
                );
            }
            let undo = setting.clone();
            filters = filters.child(
                div()
                    .id("opt-undo")
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_xs()
                    .bg(rgb(0x21262D))
                    .text_color(rgb(0xC9D1D9))
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x30363D)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.undo_setting(&undo, cx);
                        this.close_modal(cx);
                    }))
                    .child("Volver al valor leído"),
            );
            body = body.child(filters);
        }

        let mut list = div()
            .id("options-list")
            .flex()
            .flex_wrap()
            .gap_1()
            .max_h(px(420.))
            .overflow_y_scroll()
            .scrollbar_width(px(10.));
        if options.is_empty() {
            list = list.child(
                div()
                    .text_sm()
                    .text_color(rgb(0x8B949E))
                    .child("Ninguna opción con este filtro."),
            );
        }
        for (text, value, is_default) in options {
            let selected = current == Some(value);
            let extended = option_is_extended(setting, value);
            let s = setting.clone();
            let label = if extended {
                format!("{text}  (0x{value:02X})  · extra")
            } else if is_default {
                format!("{text}  ({value})  · default")
            } else {
                format!("{text}  ({value})")
            };
            let picked = if extended && dvmt {
                gms_prealloc_mib(value)
                    .map(|mib| {
                        format!(
                            "DVMT Pre-Allocated = {mib}M (0x{value:02X}). No está en el menú de HP y reserva esa RAM de forma fija. Si no arranca, vuelve a 128M o 160M."
                        )
                    })
                    .unwrap_or_default()
            } else if dvmt {
                format!("DVMT Pre-Allocated = {text} ({value}).")
            } else if extended && is_aperture_size(setting) {
                "Aperture Size = 2048MB (15). No está en el menú de HP. Desactiva CSM si la BIOS lo exige.".to_string()
            } else {
                String::new()
            };
            list = list.child(
                div()
                    .id(eid!("opt-{}-{}-{}", setting.var, setting.offset, value))
                    .w(px(268.))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(if selected { rgb(0x1F6FEB) } else { rgb(0x0D1117) })
                    .border_1()
                    .border_color(if selected {
                        rgb(0x58A6FF)
                    } else if extended {
                        rgb(0x9E6A03)
                    } else {
                        rgb(0x30363D)
                    })
                    .text_sm()
                    .text_color(if selected {
                        rgb(0xFFFFFF)
                    } else if extended {
                        rgb(0xE3B341)
                    } else {
                        rgb(0xE6EDF3)
                    })
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x21262D)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.set_unsigned(&s, value, cx);
                        if !picked.is_empty() {
                            this.status = picked.clone().into();
                        }
                        this.close_modal(cx);
                    }))
                    .child(label),
            );
        }
        body.child(list).into_any_element()
    }

    fn render_modal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = self.modal.as_ref()?;
        if let Modal::Info { title, message } = modal {
            let close = div()
                .id("modal-info-close")
                .px_4()
                .py_2()
                .rounded_md()
                .bg(rgb(0x238636))
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .hover(|d| d.bg(rgb(0x2EA043)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Entendido");
            return Some(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .bg(rgba(0x000000AA))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px(620.))
                            .bg(rgb(0x161B22))
                            .border_1()
                            .border_color(rgb(0x2F81F7))
                            .rounded_lg()
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0x58A6FF))
                                    .child(title.clone()),
                            )
                            .child(div().text_sm().child(message.clone()))
                            .child(div().flex().justify_end().child(close)),
                    )
                    .into_any_element(),
            );
        }
        let setting = match modal {
            Modal::Options { setting } => setting.clone(),
            Modal::Numeric { setting } => setting.clone(),
            Modal::Text { setting } => setting.clone(),
            Modal::Info { .. } => unreachable!(),
        };
        let title = setting.name.clone();
        let subtitle = format!(
            "{} @ 0x{:X} · {} · {} bytes",
            setting.var, setting.offset, setting.form, setting.width
        );
        let close = {
            div()
                .id("modal-close")
                .px_3()
                .py_1()
                .rounded_md()
                .bg(rgb(0x21262D))
                .text_sm()
                .cursor_pointer()
                .hover(|d| d.bg(rgb(0x30363D)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Cerrar")
        };

        let body: AnyElement = match modal {
            Modal::Options { setting } => self.render_options(setting, cx),
            Modal::Numeric { setting } => {
                let value = self
                    .current_slice(setting)
                    .and_then(|b| read_unsigned(b, 0, b.len()))
                    .unwrap_or(0);
                let reset = {
                    let s = setting.clone();
                    div()
                        .id("modal-default")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(0x21262D))
                        .text_sm()
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(0x30363D)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.undo_setting(&s, cx);
                        }))
                        .child("Volver al valor leído")
                };
                let apply = {
                    let s = setting.clone();
                    div()
                        .id("modal-apply-num")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(0x238636))
                        .text_sm()
                        .cursor_pointer()
                        .hover(|d| d.bg(rgb(0x2EA043)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.apply_numeric_input(s.clone(), cx);
                        }))
                        .child("Aplicar valor")
                };
                let mut body = div().flex().flex_col().gap_2();
                body = body.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8B949E))
                        .child(format!(
                            "Actual: {} · Min: {} · Max: {} · Step: {}",
                            value,
                            setting.min.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string()),
                            setting.max.map(|v| v.to_string()).unwrap_or_else(|| "—".to_string()),
                            setting.step.unwrap_or(1)
                        )),
                );
                body = body.child(self.edit_input.clone());
                let mut steps = div().flex().gap_2().flex_wrap();
                for factor in [-100i64, -10, -1, 1, 10, 100] {
                    let s = setting.clone();
                    let label = if factor > 0 {
                        format!("+{}", factor)
                    } else {
                        format!("{}", factor)
                    };
                    steps = steps.child(
                        div()
                            .id(eid!("step-{}-{}-{}", setting.var, setting.offset, factor))
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(0x21262D))
                            .border_1()
                            .border_color(rgb(0x30363D))
                            .text_sm()
                            .cursor_pointer()
                            .hover(|d| d.bg(rgb(0x30363D)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.adjust_numeric(&s, factor.signum(), factor.unsigned_abs(), cx);
                                if let Some(v) = this
                                    .current_slice(&s)
                                    .and_then(|b| read_unsigned(b, 0, b.len()))
                                {
                                    this.edit_input.update(cx, |input, cx| {
                                        input.set_content(v.to_string(), cx)
                                    });
                                }
                            }))
                            .child(label),
                    );
                }
                body = body.child(steps);
                body = body.child(div().flex().gap_2().child(reset).child(apply));
                body.into_any_element()
            }
            Modal::Text { setting } => {
                let s = setting.clone();
                let apply = div()
                    .id("modal-apply-text")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x238636))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x2EA043)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.apply_text_input(s.clone(), cx);
                    }))
                    .child("Guardar");
                let mut body = div().flex().flex_col().gap_2();
                body = body.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8B949E))
                        .child(format!(
                            "Máximo {} caracteres · UTF-16LE",
                            setting.max_chars.unwrap_or(setting.width / 2)
                        )),
                );
                body = body.child(self.edit_input.clone());
                body = body.child(div().flex().gap_2().child(apply));
                body.into_any_element()
            }
            Modal::Info { .. } => unreachable!(),
        };

        let wide = matches!(modal, Modal::Options { .. });
        Some(
            div()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .w_full()
                .h_full()
                .bg(rgba(0x00000099))
                .flex()
                .items_center()
                .justify_center()
                .p_4()
                .child(
                    div()
                        .w(px(if wide { 860. } else { 620. }))
                        .max_w_full()
                        .max_h(px(if wide { 640. } else { 620. }))
                        .bg(rgb(0x161B22))
                        .border_1()
                        .border_color(rgb(0x30363D))
                        .rounded_lg()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_lg()
                                                .font_weight(FontWeight::BOLD)
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(0x8B949E))
                                                .child(subtitle),
                                        ),
                                )
                                .child(close),
                        )
                        .child(body),
                )
                .into_any_element(),
        )
    }

    fn render_firmware_page(&self, _cx: &mut Context<Self>) -> AnyElement {
        let f = &self.firmware;
        let row = |label: &str, value: String, color: gpui::Rgba| {
            div()
                .flex()
                .justify_between()
                .gap_4()
                .py_1()
                .border_b_1()
                .border_color(rgb(0x21262D))
                .child(div().text_xs().text_color(rgb(0x8B949E)).child(label.to_string()))
                .child(div().text_xs().text_color(color).child(value))
        };

        let me_color = if f.me_present { rgb(0x3FB950) } else { rgb(0xF85149) };
        let amt_color = if f.amt_manageability == Some(0) { rgb(0x8B949E) } else { rgb(0xD29922) };
        let abs_color = if f.absolute_present { rgb(0xD29922) } else { rgb(0x8B949E) };

        let mut page = div()
            .id("firmware-page")
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .flex_1()
            .min_h(px(0.));

        page = page.child(
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x58A6FF))
                .child("Intel Management Engine / AMT"),
        );
        page = page.child(row(
            "Intel ME",
            if f.me_present { "Presente y activo".to_string() } else { "No detectado".to_string() },
            me_color,
        ));
        page = page.child(row(
            "Versión de firmware",
            f.me_version.clone().unwrap_or_else(|| "—".to_string()).replace('\n', " / "),
            rgb(0xE6EDF3),
        ));
        page = page.child(row(
            "Estado del dispositivo",
            f.me_state.clone().unwrap_or_else(|| "—".to_string()),
            rgb(0xE6EDF3),
        ));
        page = page.child(row(
            "Manageability Features State",
            f.amt_manageability_text(),
            amt_color,
        ));
        page = page.child(row(
            "AMT BIOS Features",
            f.amt_bios_text(),
            amt_color,
        ));
        page = page.child(
            div()
                .text_xs()
                .text_color(rgb(0x8B949E))
                .child("AMT/MEBx está deshabilitado en este equipo; el ME sigue siendo parte del chipset y es normal que esté activo."),
        );

        page = page.child(
            div()
                .mt_3()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x58A6FF))
                .child("Absolute / Computrace"),
        );
        page = page.child(row(
            "Módulo en la BIOS",
            if f.absolute_present { "Presente".to_string() } else { "No encontrado".to_string() },
            abs_color,
        ));
        page = page.child(row(
            "Versión detectada",
            f.absolute_version.clone().unwrap_or_else(|| "—".to_string()),
            rgb(0xE6EDF3),
        ));
        page = page.child(row(
            "Firmado por",
            if f.absolute_signed_by_absolute {
                "Absolute Software Corp.".to_string()
            } else {
                "No detectado".to_string()
            },
            rgb(0xE6EDF3),
        ));
        page = page.child(row(
            "Estado de activación",
            f.absolute_state_text().to_string(),
            if f.absolute_attr.is_some() { rgb(0xD29922) } else { rgb(0x8B949E) },
        ));
        if let Some(attr) = &f.absolute_attr {
            page = page.child(row("Atributo HP", format!("{} ({})", attr.display_name, attr.name), rgb(0xE6EDF3)));
            page = page.child(row("Valor actual", if attr.current.is_empty() { "—".to_string() } else { attr.current.clone() }, rgb(0xE6EDF3)));
            page = page.child(row("Valores posibles", if attr.possible.is_empty() { "—".to_string() } else { attr.possible.clone() }, rgb(0xE6EDF3)));
        }
        page = page.child(
            div()
                .p_2()
                .rounded_md()
                .bg(rgb(0x2A1F00))
                .border_1()
                .border_color(rgb(0xD29922))
                .text_xs()
                .text_color(rgb(0xD29922))
                .child("El módulo Absolute/Computrace puede estar presente pero inactivo. Su activación no está en el catálogo NVAR de esta app; compruébala en BIOS Setup → Security → Absolute Persistence Module o con HP BCU en Windows. No se edita desde aquí. Deshabilitarlo permanentemente es irreversible."),
        );

        if !f.hp_attributes.is_empty() {
            page = page.child(
                div()
                    .mt_3()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(0x58A6FF))
                    .child("Atributos HP expuestos por hp-bioscfg"),
            );
            for attr in &f.hp_attributes {
                page = page.child(row(
                    &attr.display_name,
                    format!(
                        "{} · actual: {} · posibles: {}",
                        attr.kind,
                        if attr.current.is_empty() { "—" } else { &attr.current },
                        if attr.possible.is_empty() { "—" } else { &attr.possible }
                    ),
                    rgb(0xE6EDF3),
                ));
            }
        }

        page.into_any_element()
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let forms = self.forms_filtered();
        let changed = self.changed_count();
        let mut list = div()
            .id("forms-list")
            .flex()
            .flex_col()
            .gap_1()
            .overflow_y_scroll()
            .flex_1();
        list = list.child(
            div()
                .id("form-firmware")
                .px_3()
                .py_2()
                .rounded_md()
                .bg(if self.selected_form.as_ref() == "__FIRMWARE__" {
                    rgb(0x1F6FEB)
                } else {
                    rgb(0x161B22)
                })
                .border_1()
                .border_color(rgb(0x30363D))
                .text_sm()
                .cursor_pointer()
                .hover(|d| d.bg(rgb(0x21262D)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected_form = "__FIRMWARE__".into();
                    this.search_input.update(cx, |input, _cx| input.reset());
                    this.search.clear();
                    cx.notify();
                }))
                .child("Firmware / Absolute"),
        );
        list = list.child(
            div()
                .id("form-changes")
                .px_3()
                .py_2()
                .rounded_md()
                .bg(if self.selected_form.as_ref() == "__CHANGES__" {
                    rgb(0x1F6FEB)
                } else if changed > 0 {
                    rgb(0x3D2B00)
                } else {
                    rgb(0x161B22)
                })
                .border_1()
                .border_color(if changed > 0 { rgb(0xD29922) } else { rgb(0x30363D) })
                .text_sm()
                .cursor_pointer()
                .hover(|d| d.bg(rgb(0x21262D)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected_form = "__CHANGES__".into();
                    this.search_input.update(cx, |input, _cx| input.reset());
                    this.search.clear();
                    cx.notify();
                }))
                .child(format!("Cambios pendientes ({})", changed)),
        );
        for (form, count) in forms {
            let selected = self.selected_form.as_ref() == form.as_str();
            let click_form = form.clone();
            list = list.child(
                div()
                    .id(eid!("form-{}", form))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(if selected { rgb(0x1F6FEB) } else { rgb(0x0D1117) })
                    .text_sm()
                    .text_color(if selected { rgb(0xFFFFFF) } else { rgb(0xC9D1D9) })
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x21262D)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_form(click_form.clone(), cx);
                    }))
                    .child(format!("{}  ({})", form, count)),
            );
        }
        let mut categories = div().flex().flex_wrap().gap_1();
        for cat in Category::ALL {
            let selected = self.category == cat;
            categories = categories.child(
                div()
                    .id(eid!("cat-{:?}", cat))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .text_xs()
                    .bg(if selected { rgb(0x1F6FEB) } else { rgb(0x21262D) })
                    .text_color(if selected { rgb(0xFFFFFF) } else { rgb(0xC9D1D9) })
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(0x30363D)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_category(cat, cx);
                    }))
                    .child(cat.label()),
            );
        }

        div()
            .w(px(320.))
            .h_full()
            .bg(rgb(0x161B22))
            .border_r_1()
            .border_color(rgb(0x30363D))
            .flex()
            .flex_col()
            .child(
                div()
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(0x30363D))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x8B949E))
                            .child(format!(
                                "{} · {} · BIOS {}",
                                self.machine.product, self.machine.board, self.machine.bios
                            )),
                    )
                    .child(self.search_input.clone())
                    .child(categories),
            )
            .child(div().p_2().flex().flex_col().flex_1().min_h(px(0.)).child(list))
            .into_any_element()
    }
}

impl Render for EditorApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(fatal) = &self.fatal {
            return div()
                .size_full()
                .bg(rgb(0x0D1117))
                .text_color(rgb(0xE6EDF3))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .p_8()
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xF85149))
                        .child("Equipo no compatible"),
                )
                .child(div().text_sm().max_w(px(700.)).child(fatal.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8B949E))
                        .child(format!(
                            "Detectado: {} · placa {} · BIOS {} · board {} · fecha {}",
                            self.machine.product,
                            self.machine.board,
                            self.machine.bios,
                            self.machine.board_version,
                            self.machine.bios_date
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x8B949E))
                        .child("Este programa está bloqueado a HP 240 G8 / placa 8819 / BIOS F.30."),
                );
        }

        let changed = self.changed_count();
        let image_ready = self.image.is_some();
        let (settings, truncated) = self.visible_settings();
        let selected = self.selected_form.clone();
        let title = if selected.as_ref() == "__CHANGES__" {
            format!("Cambios pendientes ({})", changed)
        } else if selected.as_ref() == "__FIRMWARE__" {
            "Firmware / Absolute · Intel ME, AMT y Computrace".to_string()
        } else {
            format!("{}  ·  {} ajustes", selected, settings.len())
        };

        let mut settings_list = div()
            .id("settings-list")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .min_h(px(0.));

        if truncated {
            settings_list = settings_list.child(
                div()
                    .p_2()
                    .text_xs()
                    .text_color(rgb(0xD29922))
                    .child("Mostrando los primeros 600 resultados. Afina la búsqueda."),
            );
        }

        let empty = settings.is_empty();
        for s in settings {
            let changed_row = self.is_changed(&s);
            let var_state = self.var_state(&s.var);
            let available = var_state.is_some();
            let value_control = self.render_value_control(s.clone(), cx);
            let detail = format!(
                "{} @ 0x{:X} · {} bytes{}",
                s.var,
                s.offset,
                s.width,
                if s.forms.contains(" | ") {
                    format!(" · {}", s.forms)
                } else {
                    String::new()
                }
            );
            let default = s.default.clone();
            settings_list = settings_list.child(
                div()
                    .id(eid!("setting-{}-{}", s.var, s.offset))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .border_b_1()
                    .border_color(rgb(0x21262D))
                    .bg(if changed_row { rgb(0x2A1F00) } else { rgb(0x0D1117) })
                    .opacity(if available { 1.0 } else { 0.55 })
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(s.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x8B949E))
                                            .child(detail),
                                    )
                                    .when(!default.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(0x6E7681))
                                                .child(format!("default formulario: {}", default)),
                                        )
                                    }),
                            )
                            .child(div().flex_none().child(value_control)),
                    ),
            );
        }

        if empty {
            settings_list = settings_list.child(
                div()
                    .p_6()
                    .text_sm()
                    .text_color(rgb(0x8B949E))
                    .child("No hay ajustes para este filtro."),
            );
        }

        let mut root = div()
            .relative()
            .size_full()
            .bg(rgb(0x0D1117))
            .text_color(rgb(0xE6EDF3))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_4()
                    .py_3()
                    .bg(rgb(0x161B22))
                    .border_b_1()
                    .border_color(rgb(0x30363D))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .child("HP 240 G8 · NVRAM Editor"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x8B949E))
                                    .child(format!(
                                        "{} · {} · BIOS {} · {} cambios",
                                        self.machine.product, self.machine.board, self.machine.bios, changed
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xD29922))
                                    .child("HP bloquea la escritura en runtime; Aplicar en NVRAM instala un helper UEFI y reinicia una vez."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("refresh")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(0x21262D))
                                    .text_sm()
                                    .cursor_pointer()
                                    .hover(|d| d.bg(rgb(0x30363D)))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.reload();
                                        cx.notify();
                                    }))
                                    .child("Recargar"),
                            )
                            .child(
                                div()
                                    .id("uefi-log")
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(0x21262D))
                                    .text_sm()
                                    .cursor_pointer()
                                    .hover(|d| d.bg(rgb(0x30363D)))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.show_uefi_log(cx);
                                    }))
                                    .child("Log UEFI"),
                            )
                            .when(changed > 0, |this| {
                                this.child(
                                    div()
                                        .id("discard")
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .bg(rgb(0x21262D))
                                        .text_sm()
                                        .text_color(rgb(0xD29922))
                                        .cursor_pointer()
                                        .hover(|d| d.bg(rgb(0x30363D)))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            this.discard_changes(cx);
                                        }))
                                        .child("Descartar"),
                                )
                            })
                            .child(
                                div()
                                    .id("apply-uefi")
                                    .px_4()
                                    .py_2()
                                    .rounded_md()
                                    .bg(if changed > 0 { rgb(0x1F6FEB) } else { rgb(0x21262D) })
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if changed > 0 { rgb(0xFFFFFF) } else { rgb(0x8B949E) })
                                    .cursor_pointer()
                                    .hover(|d| d.bg(if changed > 0 { rgb(0x388BFD) } else { rgb(0x30363D) }))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.apply_uefi(cx);
                                    }))
                                    .child(format!("Aplicar en NVRAM ({})", changed)),
                            )
                            .child(
                                div()
                                    .id("save-image")
                                    .px_4()
                                    .py_2()
                                    .rounded_md()
                                    .bg(if changed > 0 && image_ready { rgb(0x238636) } else { rgb(0x21262D) })
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if changed > 0 && image_ready { rgb(0xFFFFFF) } else { rgb(0x8B949E) })
                                    .cursor_pointer()
                                    .hover(|d| d.bg(if changed > 0 && image_ready { rgb(0x2EA043) } else { rgb(0x30363D) }))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.save_image(cx);
                                    }))
                                    .child(format!("Guardar imagen ({})", changed)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .child(self.render_sidebar(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .px_4()
                                    .py_3()
                                    .border_b_1()
                                    .border_color(rgb(0x30363D))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x8B949E))
                                            .child("Haz clic en el valor para editarlo"),
                                    ),
                            )
                            .child(if selected.as_ref() == "__FIRMWARE__" {
                                self.render_firmware_page(cx)
                            } else {
                                settings_list.into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .px_4()
                    .py_2()
                    .bg(rgb(0x161B22))
                    .border_t_1()
                    .border_color(rgb(0x30363D))
                    .text_xs()
                    .text_color(rgb(0x8B949E))
                    .child(self.status.clone()),
            );

        if let Some(modal) = self.render_modal(cx) {
            root = root.child(modal);
        }
        root
    }
}
