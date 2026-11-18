use crate::firmware::FirmwareInfo;
use crate::image::BiosImage;
use crate::model::{
    Catalog, Change, Machine, Patch, Setting, decode_utf16, decode_value, encode_utf16,
    gms_prealloc_mib, guid_to_efi_bytes, high_risk_reason, is_aperture_size, is_dvmt_prealloc,
    is_editable, is_key_setting, option_is_extended, read_live_var, read_unsigned,
    recommended_setting, var_description, write_unsigned,
};
use crate::text_input::TextInput;
use gpui::{
    AnyElement, ClickEvent, Context, Entity, FocusHandle, FontWeight, IntoElement,
    PathPromptOptions, Point, Render, Rgba, ScrollHandle, SharedString, Window, WindowAppearance,
    actions, div, prelude::*, px, relative, rgb, rgba, svg,
};

actions!(editor, [CloseModal, ConfirmModal, FocusSearch]);

#[derive(Clone, Copy)]
struct Theme {
    bg: Rgba,
    surface: Rgba,
    surface_alt: Rgba,
    surface_hover: Rgba,
    border: Rgba,
    border_subtle: Rgba,
    text: Rgba,
    text_muted: Rgba,
    text_faint: Rgba,
    accent: Rgba,
    accent_hover: Rgba,
    accent_soft: Rgba,
    accent_text: Rgba,
    on_accent: Rgba,
    success: Rgba,
    success_bg: Rgba,
    success_hover: Rgba,
    warning: Rgba,
    warning_bg: Rgba,
    warning_border: Rgba,
    danger: Rgba,
    scrim: Rgba,
}

impl Theme {
    fn from_appearance(appearance: WindowAppearance) -> Self {
        let is_dark = matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        if is_dark {
            Self {
                bg: rgb(0x111317),
                surface: rgb(0x181B20),
                surface_alt: rgb(0x20242B),
                surface_hover: rgb(0x282D36),
                border: rgb(0x2A2F38),
                border_subtle: rgb(0x20242B),
                text: rgb(0xECEFF4),
                text_muted: rgb(0x9AA4B2),
                text_faint: rgb(0x6E7785),
                accent: rgb(0x2F81F7),
                accent_hover: rgb(0x4690FA),
                accent_soft: rgb(0x17263D),
                accent_text: rgb(0x58A6FF),
                on_accent: rgb(0xFFFFFF),
                success: rgb(0x3FB950),
                success_bg: rgb(0x1E6F3A),
                success_hover: rgb(0x268547),
                warning: rgb(0xD29922),
                warning_bg: rgb(0x2B210B),
                warning_border: rgb(0x7A5912),
                danger: rgb(0xF85149),
                scrim: rgba(0x00000088),
            }
        } else {
            Self {
                bg: rgb(0xF7F8FA),
                surface: rgb(0xFFFFFF),
                surface_alt: rgb(0xEFF2F6),
                surface_hover: rgb(0xE3E8EF),
                border: rgb(0xDCE1E8),
                border_subtle: rgb(0xEBEEF2),
                text: rgb(0x1A1F26),
                text_muted: rgb(0x596370),
                text_faint: rgb(0x818B98),
                accent: rgb(0x0969DA),
                accent_hover: rgb(0x0550AE),
                accent_soft: rgb(0xEBF3FE),
                accent_text: rgb(0x0969DA),
                on_accent: rgb(0xFFFFFF),
                success: rgb(0x1A7F37),
                success_bg: rgb(0x1F883D),
                success_hover: rgb(0x1A7F37),
                warning: rgb(0x9A6700),
                warning_bg: rgb(0xFFF8E6),
                warning_border: rgb(0xD4A72C),
                danger: rgb(0xCF222E),
                scrim: rgba(0x0F172A44),
            }
        }
    }
}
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

#[derive(Clone, Copy)]
enum ApplyTarget {
    Uefi,
    Image,
}

enum Modal {
    Options { setting: Rc<Setting> },
    Numeric { setting: Rc<Setting> },
    Text { setting: Rc<Setting> },
    Info { title: SharedString, message: SharedString },
    Log { content: SharedString },
    ConfirmRisk { target: ApplyTarget, warnings: Vec<String> },
}

pub struct EditorApp {
    focus_handle: FocusHandle,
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
    pending_bootnext: bool,
    busy: bool,
    forms_scroll: ScrollHandle,
    settings_scroll: ScrollHandle,
    options_scroll: ScrollHandle,
    firmware_scroll: ScrollHandle,
    log_scroll: ScrollHandle,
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

        let search_input = cx.new(|cx| TextInput::new(cx, "Buscar ajuste o ayuda... (Ctrl+F)"));
        let edit_input = cx.new(|cx| TextInput::new(cx, "Valor"));

        let image_path = std::env::var("HP_NVRAM_IMAGE")
            .ok()
            .map(PathBuf::from)
            .or_else(|| {
                [
                    "/home/tsu/Documents/HP/08819.bin",
                    "/home/tsu/Documents/hp bios/08819.bin",
                    "08819.bin",
                ]
                .into_iter()
                .map(PathBuf::from)
                .find(|p| p.exists())
            })
            .unwrap_or_else(|| PathBuf::from("/home/tsu/Documents/HP/08819.bin"));
        let (image, image_error) = match BiosImage::open(&image_path, &catalog.variables) {
            Ok(img) => (Some(img), None),
            Err(e) => (None, Some(SharedString::from(format!("{}", e)))),
        };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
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
            pending_bootnext: false,
            busy: false,
            forms_scroll: ScrollHandle::new(),
            settings_scroll: ScrollHandle::new(),
            options_scroll: ScrollHandle::new(),
            firmware_scroll: ScrollHandle::new(),
            log_scroll: ScrollHandle::new(),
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
        self.pending_bootnext = crate::uefi_install::has_pending_bootnext();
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
        self.options_scroll.set_offset(Point::default());
        self.modal = Some(Modal::Options { setting: s });
        cx.notify();
    }

    fn open_numeric(&mut self, s: Rc<Setting>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.var_state(&s.var)
            && let Some(v) = read_unsigned(&state.current, s.offset, s.width)
        {
            self.edit_input
                .update(cx, |input, cx| input.set_content(v.to_string(), cx));
        }
        self.modal = Some(Modal::Numeric { setting: s });
        self.edit_input.read(cx).focus(window);
        cx.notify();
    }

    fn open_text(&mut self, s: Rc<Setting>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(raw) = self.current_slice(&s) {
            let text = decode_utf16(raw);
            self.edit_input
                .update(cx, |input, cx| input.set_content(text, cx));
        }
        self.modal = Some(Modal::Text { setting: s });
        self.edit_input.read(cx).focus(window);
        cx.notify();
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    fn on_close_modal(&mut self, _: &CloseModal, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal.is_some() {
            self.close_modal(cx);
            window.focus(&self.focus_handle);
        }
    }

    fn on_confirm_modal(&mut self, _: &ConfirmModal, window: &mut Window, cx: &mut Context<Self>) {
        match self.modal.take() {
            Some(Modal::Numeric { setting }) => {
                self.modal = Some(Modal::Numeric {
                    setting: setting.clone(),
                });
                self.apply_numeric_input(setting, cx);
                window.focus(&self.focus_handle);
            }
            Some(Modal::Text { setting }) => {
                self.modal = Some(Modal::Text {
                    setting: setting.clone(),
                });
                self.apply_text_input(setting, cx);
                window.focus(&self.focus_handle);
            }
            Some(Modal::Info { .. } | Modal::Log { .. }) => {
                cx.notify();
            }
            other => {
                self.modal = other;
            }
        }
    }

    fn on_focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input.read(cx).focus(window);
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

    fn collect_risk_warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        for s in &self.catalog.settings {
            if !self.is_changed(s) {
                continue;
            }
            let Some(current) = self.current_slice(s) else {
                continue;
            };
            if let Some(reason) = high_risk_reason(s, current) {
                warnings.push(format!("{}: {}", s.name, reason));
            }
        }
        warnings
    }

    fn save_auto_backup(&self) -> Result<PathBuf, String> {
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|_| std::env::temp_dir());
        let dir = base.join("hp-nvram-editor/backups");
        fs::create_dir_all(&dir).map_err(|e| format!("mkdir backup: {e}"))?;
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let path = dir.join(format!("nvram-backup-{secs}.json"));
        let mut vars_map = serde_json::Map::new();
        for meta in &self.catalog.variables {
            if let Some(state) = self.vars.get(&meta.name) {
                vars_map.insert(
                    meta.name.clone(),
                    serde_json::json!({
                        "guid": meta.guid,
                        "attrs": state.attrs,
                        "hex": hex::encode(&state.original),
                    }),
                );
            }
        }
        let doc = serde_json::json!({
            "model": self.catalog.model,
            "board": self.catalog.board,
            "bios": self.catalog.bios,
            "timestamp": secs,
            "variables": vars_map,
        });
        let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
        fs::write(&path, text).map_err(|e| format!("write backup: {e}"))?;
        Ok(path)
    }

    fn export_profile(&mut self, cx: &mut Context<Self>) {
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes para exportar.".into();
            cx.notify();
            return;
        }
        let patch = Patch {
            model: self.catalog.model.clone(),
            board: self.catalog.board.clone(),
            bios: self.catalog.bios.clone(),
            changes,
        };
        let Ok(json) = serde_json::to_string_pretty(&patch) else {
            return;
        };
        let dir = std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&dir, Some("hp-nvram-perfil.json"));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let res = fs::write(&path, json);
                let _ = this.update(cx, |this, cx| {
                    match res {
                        Ok(()) => {
                            this.status =
                                format!("Perfil exportado en {}.", path.display()).into();
                        }
                        Err(e) => {
                            this.status = format!("No se pudo exportar: {e}").into();
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn import_profile(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Selecciona un perfil JSON de hp-nvram-editor".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let content = fs::read_to_string(&path);
                let _ = this.update(cx, |this, cx| {
                    match content {
                        Ok(text) => this.apply_imported_json(&text, cx),
                        Err(e) => {
                            this.status = format!("No se pudo leer {}: {e}", path.display()).into();
                            cx.notify();
                        }
                    }
                });
            }
        })
        .detach();
    }

    fn apply_imported_json(&mut self, text: &str, cx: &mut Context<Self>) {
        let patch: Patch = match serde_json::from_str(text) {
            Ok(p) => p,
            Err(e) => {
                self.status = format!("Perfil JSON inválido: {e}").into();
                cx.notify();
                return;
            }
        };
        if patch.model != self.catalog.model
            || patch.board != self.catalog.board
            || patch.bios != self.catalog.bios
        {
            self.status = "El perfil no corresponde a este modelo/placa/BIOS.".into();
            cx.notify();
            return;
        }
        let mut applied = 0usize;
        for c in &patch.changes {
            let Some(setting) = self.catalog.setting(&c.var, c.offset, c.width) else {
                continue;
            };
            if !is_editable(setting) {
                continue;
            }
            let Ok(bytes) = hex::decode(&c.after) else {
                continue;
            };
            if bytes.len() != c.width {
                continue;
            }
            if let Some(state) = self.vars.get_mut(&c.var)
                && c.offset + c.width <= state.current.len()
            {
                state.current[c.offset..c.offset + c.width].copy_from_slice(&bytes);
                applied += 1;
            }
        }
        self.status = format!("Perfil importado: {} ajuste(s) cargados.", applied).into();
        if applied > 0 {
            self.selected_form = "__CHANGES__".into();
        }
        cx.notify();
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
        if self.busy {
            return;
        }
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes.".into();
            cx.notify();
            return;
        }
        let warnings = self.collect_risk_warnings();
        if !warnings.is_empty() {
            self.modal = Some(Modal::ConfirmRisk {
                target: ApplyTarget::Uefi,
                warnings,
            });
            cx.notify();
            return;
        }
        self.execute_uefi_apply(cx);
    }

    fn execute_uefi_apply(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes.".into();
            cx.notify();
            return;
        }
        let backup_note = match self.save_auto_backup() {
            Ok(p) => format!("Respaldo guardado en {}.", p.display()),
            Err(e) => format!("Sin respaldo ({e})."),
        };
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
        let mut vars: Vec<&str> = changes.iter().map(|c| c.var.as_str()).collect();
        vars.sort_unstable();
        vars.dedup();
        let nvars = vars.len();

        self.busy = true;
        self.status = "Esperando autenticación para instalar el helper UEFI...".into();
        cx.notify();

        let path_for_bg = path.clone();
        let task = cx.background_executor().spawn(async move {
            let out = Command::new(pkexec)
                .arg(&exe)
                .arg("--install-uefi")
                .arg(&path_for_bg)
                .output();
            let _ = fs::remove_file(&path_for_bg);
            out
        });
        cx.spawn(async move |this, cx| {
            let output = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match output {
                    Ok(out) if out.status.success() => {
                        for state in this.vars.values_mut() {
                            state.original.clone_from(&state.current);
                        }
                        this.pending_bootnext = true;
                        let message = format!(
                            "Se programaron {} variable(s) para el próximo reinicio.\n\n{}\n\nReinicia el equipo para que el helper UEFI las aplique. Se ejecutará una sola vez y después volverá tu arranque normal.\n\nPodrás ver el resultado pulsando «Log UEFI» en la barra superior.",
                            nvars, backup_note
                        );
                        this.status = format!("Cambios programados. {backup_note}").into();
                        this.modal = Some(Modal::Info {
                            title: "Cambios programados".into(),
                            message: message.into(),
                        });
                    }
                    Ok(out) => {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        this.status = format!(
                            "No se pudo programar (código {:?}): {} {}",
                            out.status.code(),
                            err,
                            stdout
                        )
                        .into();
                    }
                    Err(e) => {
                        this.status = format!("No se pudo ejecutar pkexec: {}", e).into();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn cancel_uefi(&mut self, cx: &mut Context<Self>) {
        if self.busy {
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
        self.busy = true;
        self.status = "Cancelando aplicación UEFI pendiente...".into();
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            Command::new(pkexec).arg(&exe).arg("--cancel-uefi").output()
        });
        cx.spawn(async move |this, cx| {
            let output = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match output {
                    Ok(out) if out.status.success() => {
                        this.pending_bootnext = false;
                        this.status = "BootNext y parche UEFI cancelados.".into();
                    }
                    Ok(out) => {
                        this.status = format!(
                            "No se pudo cancelar: {} {}",
                            String::from_utf8_lossy(&out.stderr).trim(),
                            String::from_utf8_lossy(&out.stdout).trim()
                        )
                        .into();
                    }
                    Err(e) => {
                        this.status = format!("No se pudo ejecutar pkexec: {}", e).into();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn show_uefi_log(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Ok(dir) = crate::uefi_install::esp_dir() {
            let log_path = dir.join("result.txt");
            match fs::read_to_string(&log_path) {
                Ok(s) => {
                    self.modal = Some(Modal::Log {
                        content: s.trim().to_string().into(),
                    });
                    cx.notify();
                    return;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    self.modal = Some(Modal::Log {
                        content: format!(
                            "Todavía no existe {}.\n\nCuando apliques cambios en NVRAM y reinicies, el resultado aparecerá aquí.",
                            log_path.display()
                        )
                        .into(),
                    });
                    cx.notify();
                    return;
                }
                Err(_) => {}
            }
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
        self.busy = true;
        self.status = "Leyendo log UEFI...".into();
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            Command::new(pkexec).arg(&exe).arg("--uefi-log").output()
        });
        cx.spawn(async move |this, cx| {
            let output = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match output {
                    Ok(out) => {
                        let text = if out.status.success() {
                            String::from_utf8_lossy(&out.stdout).to_string()
                        } else {
                            format!(
                                "ERROR: {} {}",
                                String::from_utf8_lossy(&out.stderr).trim(),
                                String::from_utf8_lossy(&out.stdout).trim()
                            )
                        };
                        this.modal = Some(Modal::Log {
                            content: text.trim().to_string().into(),
                        });
                    }
                    Err(e) => {
                        this.status = format!("No se pudo ejecutar pkexec: {}", e).into();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save_image(&mut self, cx: &mut Context<Self>) {
        if self.image.is_none() {
            self.status = match &self.image_error {
                Some(e) => format!("No hay imagen editable: {}", e).into(),
                None => "No hay imagen editable. Define HP_NVRAM_IMAGE.".into(),
            };
            cx.notify();
            return;
        }
        let changes = self.collect_changes();
        if changes.is_empty() {
            self.status = "No hay cambios pendientes.".into();
            cx.notify();
            return;
        }
        let warnings = self.collect_risk_warnings();
        if !warnings.is_empty() {
            self.modal = Some(Modal::ConfirmRisk {
                target: ApplyTarget::Image,
                warnings,
            });
            cx.notify();
            return;
        }
        self.execute_save_image(cx);
    }

    fn execute_save_image(&mut self, cx: &mut Context<Self>) {
        let Some(image) = &self.image else {
            return;
        };
        let changes = self.collect_changes();
        if changes.is_empty() {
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
                            || s.help.to_lowercase().contains(&q)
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
            || s.help.to_lowercase().contains(&q)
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
            v.sort_by_key(|a| (a.form.clone(), a.offset));
            return (v, false);
        }
        if self.selected_form.as_ref() == "__KEY_SETTINGS__" {
            let mut v: Vec<_> = self
                .catalog
                .settings
                .iter()
                .filter(|s| is_key_setting(s) && self.matches_search(s))
                .cloned()
                .collect();
            v.sort_by_key(|a| (a.form.clone(), a.offset));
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
            v.sort_by_key(|a| (a.form.clone(), a.offset));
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
        self.settings_scroll.set_offset(Point::default());
        cx.notify();
    }

    fn select_category(&mut self, category: Category, cx: &mut Context<Self>) {
        self.category = category;
        let forms = self.forms_filtered();
        if !forms
            .iter()
            .any(|(f, _)| f.as_str() == self.selected_form.as_ref())
            && let Some((first, _)) = forms.first()
        {
            self.selected_form = first.clone().into();
        }
        cx.notify();
    }

    fn render_value_control(&self, s: Rc<Setting>, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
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
                .text_color(t.danger)
                .child(value)
                .into_any_element();
        }

        if !is_editable(&s) {
            return div()
                .flex()
                .flex_col()
                .items_end()
                .gap_0p5()
                .child(
                    div()
                        .text_sm()
                        .text_color(if changed { t.warning } else { t.text_muted })
                        .child(value),
                )
                .child(div().text_xs().text_color(t.text_faint).child("Solo lectura"))
                .into_any_element();
        }

        let undo_btn = |id: SharedString, setting: Rc<Setting>| {
            div()
                .id(id)
                .px_2()
                .py_1()
                .rounded_md()
                .text_xs()
                .text_color(t.text_muted)
                .cursor_pointer()
                .hover(|d| d.bg(t.surface_hover).text_color(t.text))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.undo_setting(&setting, cx);
                }))
                .child("↶")
        };

        match s.kind.as_str() {
            "CheckBox" => {
                let enabled = value.starts_with("Enabled");
                let label = if enabled { "Enabled" } else { "Disabled" };
                let color = if enabled { t.success } else { t.text_muted };
                let click = s.clone();
                div()
                    .id(eid!("toggle-{}-{}", s.var, s.offset))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .border_1()
                    .border_color(if changed { t.warning_border } else { t.border })
                    .bg(if changed { t.warning_bg } else { t.surface_alt })
                    .text_sm()
                    .font_weight(if enabled { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                    .text_color(color)
                    .cursor_pointer()
                    .hover(|d| d.bg(t.surface_hover))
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
                    format!("{value} · {} opc. ▾", s.options.len())
                } else {
                    format!("{value} ▾")
                };
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .when(changed, |d| {
                        d.child(undo_btn(eid!("oneof-undo-{}-{}", s.var, s.offset), undo))
                    })
                    .child(
                        div()
                            .id(eid!("oneof-{}-{}", s.var, s.offset))
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { t.warning_border } else { t.border })
                            .bg(if changed { t.warning_bg } else { t.surface_alt })
                            .text_sm()
                            .text_color(if changed { t.warning } else { t.text })
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.open_options(click.clone(), cx);
                            }))
                            .child(shown),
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
                    .when(changed, |d| {
                        d.child(undo_btn(eid!("num-undo-{}-{}", s.var, s.offset), undo))
                    })
                    .child(
                        div()
                            .id(eid!("num-minus-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(t.surface_alt)
                            .border_1()
                            .border_color(t.border)
                            .text_sm()
                            .text_color(t.text_muted)
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover).text_color(t.text))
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
                            .min_w(px(110.))
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { t.warning_border } else { t.border })
                            .bg(if changed { t.warning_bg } else { t.surface_alt })
                            .text_sm()
                            .text_color(if changed { t.warning } else { t.text })
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.open_numeric(edit.clone(), window, cx);
                            }))
                            .child(value),
                    )
                    .child(
                        div()
                            .id(eid!("num-plus-{}-{}", s.var, s.offset))
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(t.surface_alt)
                            .border_1()
                            .border_color(t.border)
                            .text_sm()
                            .text_color(t.text_muted)
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover).text_color(t.text))
                            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                                let factor = if event.modifiers().shift { 10 } else { 1 };
                                this.adjust_numeric(&plus, 1, factor, cx);
                            }))
                            .child("+"),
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
                    .when(changed, |d| {
                        d.child(undo_btn(eid!("str-undo-{}-{}", s.var, s.offset), undo))
                    })
                    .child(
                        div()
                            .id(eid!("str-{}-{}", s.var, s.offset))
                            .px_3()
                            .py_1()
                            .max_w(px(260.))
                            .rounded_md()
                            .border_1()
                            .border_color(if changed { t.warning_border } else { t.border })
                            .bg(if changed { t.warning_bg } else { t.surface_alt })
                            .text_sm()
                            .text_color(if changed { t.warning } else { t.text })
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
                            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                                this.open_text(click.clone(), window, cx);
                            }))
                            .child(if value.is_empty() { "—".to_string() } else { value }),
                    )
                    .into_any_element()
            }
            _ => div()
                .text_sm()
                .text_color(t.text_faint)
                .child("Solo lectura")
                .into_any_element(),
        }
    }

    fn render_options(&self, setting: &Rc<Setting>, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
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

        let mut body = div()
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_h(px(0.))
            .overflow_hidden();
        if dvmt {
            body = body.child(
                div()
                    .flex_none()
                    .p_2()
                    .rounded_md()
                    .bg(t.warning_bg)
                    .border_1()
                    .border_color(t.warning_border)
                    .text_xs()
                    .text_color(t.warning)
                    .child("HP solo lista hasta 160M y el rango 4–60M. Los valores «extra» no están en ese menú: Tiger Lake los lee del registro GGC como N×32 MiB (0x10 = 512M, 0x20 = 1024M, 0x40 = 2048M). Reservan RAM fija; por encima de 512M puede no arrancar."),
            );
        } else if is_aperture_size(setting) {
            body = body.child(
                div()
                    .flex_none()
                    .p_2()
                    .rounded_md()
                    .bg(t.warning_bg)
                    .border_1()
                    .border_color(t.warning_border)
                    .text_xs()
                    .text_color(t.warning)
                    .child("2048MB está en el FSP de Intel (valor 15) y en la ayuda de este ajuste, pero HP no lo lista. Exige CSM desactivado y MMIO por encima de 4 GB."),
            );
        }
        body = body.child(
            div()
                .flex_none()
                .text_xs()
                .text_color(t.text_muted)
                .child(summary),
        );

        if dvmt {
            let mut filters = div().flex_none().flex().flex_wrap().gap_1();
            for filter in OptionFilter::DVMT {
                let selected = self.option_filter == filter;
                filters = filters.child(
                    div()
                        .id(eid!("opt-filter-{}", filter.id_suffix()))
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .bg(if selected { t.accent } else { t.surface_alt })
                        .text_color(if selected { t.on_accent } else { t.text_muted })
                        .cursor_pointer()
                        .hover(|d| d.bg(if selected { t.accent_hover } else { t.surface_hover }))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.option_filter = filter;
                            this.options_scroll.set_offset(Point::default());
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
                    .bg(t.surface_alt)
                    .text_color(t.text_muted)
                    .cursor_pointer()
                    .hover(|d| d.bg(t.surface_hover).text_color(t.text))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.undo_setting(&undo, cx);
                        this.close_modal(cx);
                    }))
                    .child("Restaurar leído"),
            );
            body = body.child(filters);
        }

        let mut grid = div().flex().flex_wrap().gap_2().w_full();
        if options.is_empty() {
            grid = grid.child(
                div()
                    .text_sm()
                    .text_color(t.text_muted)
                    .child("Ninguna opción con este filtro."),
            );
        }
        for (text, value, is_default) in options {
            let selected = current == Some(value);
            let extended = option_is_extended(setting, value);
            let s = setting.clone();
            let label = if extended {
                format!("{text}  (0x{value:02X}) · extra")
            } else if is_default {
                format!("{text}  ({value}) · default")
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
            grid = grid.child(
                div()
                    .id(eid!("opt-{}-{}-{}", setting.var, setting.offset, value))
                    .w(px(248.))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(if selected {
                        t.accent
                    } else if extended {
                        t.warning_bg
                    } else {
                        t.surface_alt
                    })
                    .border_1()
                    .border_color(if selected {
                        t.accent
                    } else if extended {
                        t.warning_border
                    } else {
                        t.border
                    })
                    .text_sm()
                    .text_color(if selected {
                        t.on_accent
                    } else if extended {
                        t.warning
                    } else {
                        t.text
                    })
                    .cursor_pointer()
                    .hover(|d| d.bg(if selected { t.accent_hover } else { t.surface_hover }))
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
        let list = div()
            .id("options-list")
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&self.options_scroll)
            .scrollbar_width(px(8.))
            .child(grid);
        body.child(list).into_any_element()
    }

    fn render_modal(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = self.modal.as_ref()?;
        if let Modal::Info { title, message } = modal {
            let close = div()
                .id("modal-info-close")
                .px_4()
                .py_2()
                .rounded_md()
                .bg(t.accent)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.on_accent)
                .cursor_pointer()
                .hover(|d| d.bg(t.accent_hover))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Entendido");
            return Some(
                div()
                    .id("modal-info-backdrop")
                    .occlude()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .bg(t.scrim)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .child(
                        div()
                            .w(px(580.))
                            .max_w_full()
                            .max_h(relative(0.88))
                            .overflow_hidden()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .rounded_lg()
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text)
                                    .child(title.clone()),
                            )
                            .child(div().text_sm().text_color(t.text_muted).child(message.clone()))
                            .child(div().flex().justify_end().child(close)),
                    )
                    .into_any_element(),
            );
        }
        if let Modal::Log { content } = modal {
            let mut log_lines = div()
                .id("uefi-log-scroll")
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .max_h(px(340.))
                .min_h(px(0.))
                .overflow_y_scroll()
                .track_scroll(&self.log_scroll)
                .rounded_md()
                .bg(t.bg)
                .border_1()
                .border_color(t.border_subtle);
            for line in content.lines() {
                let color = if line.starts_with("OK ") {
                    t.success
                } else if line.starts_with("ERR") {
                    t.danger
                } else {
                    t.text_muted
                };
                log_lines = log_lines.child(
                    div()
                        .text_xs()
                        .text_color(color)
                        .child(line.to_string()),
                );
            }
            let reload = div()
                .id("modal-log-reload")
                .px_3()
                .py_1p5()
                .rounded_md()
                .bg(t.surface_alt)
                .text_xs()
                .text_color(t.text)
                .cursor_pointer()
                .hover(|d| d.bg(t.surface_hover))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.show_uefi_log(cx);
                }))
                .child("Recargar");
            let close = div()
                .id("modal-log-close")
                .px_4()
                .py_1p5()
                .rounded_md()
                .bg(t.accent)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.on_accent)
                .cursor_pointer()
                .hover(|d| d.bg(t.accent_hover))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Cerrar");
            return Some(
                div()
                    .id("modal-log-backdrop")
                    .occlude()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .bg(t.scrim)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .child(
                        div()
                            .w(px(620.))
                            .max_w_full()
                            .max_h(relative(0.88))
                            .overflow_hidden()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .rounded_lg()
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text)
                                            .child("Log del helper UEFI"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child("Resultado de la última ejecución al arranque"),
                                    ),
                            )
                            .child(log_lines)
                            .child(div().flex().justify_end().gap_2().child(reload).child(close)),
                    )
                    .into_any_element(),
            );
        }
        if let Modal::ConfirmRisk { target, warnings } = modal {
            let target = *target;
            let mut warn_list = div().flex().flex_col().gap_1().p_3().rounded_md().bg(t.warning_bg).border_1().border_color(t.warning_border);
            for w in warnings {
                warn_list = warn_list.child(
                    div()
                        .text_xs()
                        .text_color(t.warning)
                        .child(format!("• {}", w)),
                );
            }
            let cancel = div()
                .id("modal-risk-cancel")
                .px_3()
                .py_1p5()
                .rounded_md()
                .bg(t.surface_alt)
                .text_xs()
                .text_color(t.text)
                .cursor_pointer()
                .hover(|d| d.bg(t.surface_hover))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Cancelar");
            let confirm = div()
                .id("modal-risk-confirm")
                .px_4()
                .py_1p5()
                .rounded_md()
                .bg(t.danger)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.on_accent)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                    match target {
                        ApplyTarget::Uefi => this.execute_uefi_apply(cx),
                        ApplyTarget::Image => this.execute_save_image(cx),
                    }
                }))
                .child("Confirmar y continuar");
            return Some(
                div()
                    .id("modal-risk-backdrop")
                    .occlude()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w_full()
                    .h_full()
                    .bg(t.scrim)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .child(
                        div()
                            .w(px(580.))
                            .max_w_full()
                            .max_h(relative(0.88))
                            .overflow_hidden()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.warning_border)
                            .rounded_lg()
                            .p_5()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.warning)
                                    .child("Confirmar cambios de alto riesgo"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child("Los siguientes cambios pueden impedir el arranque o dejar sin pantalla al equipo:"),
                            )
                            .child(warn_list)
                            .child(div().flex().justify_end().gap_2().child(cancel).child(confirm)),
                    )
                    .into_any_element(),
            );
        }
        let setting = match modal {
            Modal::Options { setting } => setting.clone(),
            Modal::Numeric { setting } => setting.clone(),
            Modal::Text { setting } => setting.clone(),
            Modal::Info { .. } | Modal::Log { .. } | Modal::ConfirmRisk { .. } => unreachable!(),
        };
        let title = setting.name.clone();
        let subtitle = format!(
            "{} @ 0x{:X} · {} · {} B",
            setting.var, setting.offset, setting.form, setting.width
        );
        let close = {
            div()
                .id("modal-close")
                .px_3()
                .py_1()
                .rounded_md()
                .bg(t.surface_alt)
                .text_sm()
                .text_color(t.text_muted)
                .cursor_pointer()
                .hover(|d| d.bg(t.surface_hover).text_color(t.text))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.close_modal(cx);
                }))
                .child("Cerrar")
        };

        let body: AnyElement = match modal {
            Modal::Options { setting } => self.render_options(setting, t, cx),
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
                        .bg(t.surface_alt)
                        .text_sm()
                        .text_color(t.text_muted)
                        .cursor_pointer()
                        .hover(|d| d.bg(t.surface_hover).text_color(t.text))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.undo_setting(&s, cx);
                        }))
                        .child("Restaurar leído")
                };
                let apply = {
                    let s = setting.clone();
                    div()
                        .id("modal-apply-num")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(t.accent)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.on_accent)
                        .cursor_pointer()
                        .hover(|d| d.bg(t.accent_hover))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.apply_numeric_input(s.clone(), cx);
                        }))
                        .child("Aplicar")
                };
                let mut body = div().flex().flex_col().gap_3();
                body = body.child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(format!(
                            "Actual: {} · Mín: {} · Máx: {} · Paso: {}",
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
                            .bg(t.surface_alt)
                            .border_1()
                            .border_color(t.border)
                            .text_sm()
                            .text_color(t.text)
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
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
                body = body.child(div().flex().justify_end().gap_2().child(reset).child(apply));
                body.into_any_element()
            }
            Modal::Text { setting } => {
                let s = setting.clone();
                let apply = div()
                    .id("modal-apply-text")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(t.accent)
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.on_accent)
                    .cursor_pointer()
                    .hover(|d| d.bg(t.accent_hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.apply_text_input(s.clone(), cx);
                    }))
                    .child("Guardar");
                let mut body = div().flex().flex_col().gap_3();
                body = body.child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
                        .child(format!(
                            "Máximo {} caracteres · UTF-16LE",
                            setting.max_chars.unwrap_or(setting.width / 2)
                        )),
                );
                body = body.child(self.edit_input.clone());
                body = body.child(div().flex().justify_end().gap_2().child(apply));
                body.into_any_element()
            }
            Modal::Info { .. } | Modal::Log { .. } | Modal::ConfirmRisk { .. } => unreachable!(),
        };

        let wide = matches!(modal, Modal::Options { .. });
        let mut card = div()
            .w(px(if wide { 840. } else { 560. }))
            .max_w_full()
            .max_h(relative(0.9))
            .overflow_hidden()
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .rounded_lg()
            .p_5()
            .flex()
            .flex_col()
            .gap_3();
        if wide {
            card = card.h(px(600.));
        }
        Some(
            div()
                .id("modal-edit-backdrop")
                .occlude()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .w_full()
                .h_full()
                .bg(t.scrim)
                .flex()
                .items_center()
                .justify_center()
                .p_4()
                .child(
                    card.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(subtitle),
                                    ),
                            )
                            .child(close),
                    )
                    .child(
                        div()
                            .flex_none()
                            .p_2p5()
                            .rounded_md()
                            .bg(t.bg)
                            .border_1()
                            .border_color(t.border_subtle)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(!setting.help.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text)
                                        .child(setting.help.clone()),
                                )
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.accent_text)
                                    .child(format!(
                                        "Recommended setting: {}",
                                        recommended_setting(&setting)
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_faint)
                                    .child(format!(
                                        "{}: {}",
                                        setting.var,
                                        var_description(&setting.var)
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_hidden()
                            .child(body),
                    ),
                )
                .into_any_element(),
        )
    }

    fn render_firmware_page(&self, t: &Theme, _cx: &mut Context<Self>) -> AnyElement {
        let f = &self.firmware;
        let row = |label: &str, value: String, color: Rgba| {
            div()
                .flex()
                .justify_between()
                .gap_4()
                .py_1p5()
                .border_b_1()
                .border_color(t.border_subtle)
                .child(div().text_xs().text_color(t.text_muted).child(label.to_string()))
                .child(div().text_xs().text_color(color).child(value))
        };

        let me_color = if f.me_present { t.success } else { t.danger };
        let amt_color = if f.amt_manageability == Some(0) { t.text_muted } else { t.warning };
        let abs_color = if f.absolute_present { t.warning } else { t.text_muted };

        let mut page = div()
            .id("firmware-page")
            .flex()
            .flex_col()
            .gap_2()
            .p_5()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.firmware_scroll);

        page = page.child(
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(t.accent_text)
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
            t.text,
        ));
        page = page.child(row(
            "Estado del dispositivo",
            f.me_state.clone().unwrap_or_else(|| "—".to_string()),
            t.text,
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
                .text_color(t.text_faint)
                .child("AMT/MEBx está deshabilitado en este equipo; el ME sigue siendo parte del chipset y es normal que esté activo."),
        );

        page = page.child(
            div()
                .mt_4()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(t.accent_text)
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
            t.text,
        ));
        page = page.child(row(
            "Firmado por",
            if f.absolute_signed_by_absolute {
                "Absolute Software Corp.".to_string()
            } else {
                "No detectado".to_string()
            },
            t.text,
        ));
        page = page.child(row(
            "Estado de activación",
            f.absolute_state_text().to_string(),
            if f.absolute_attr.is_some() { t.warning } else { t.text_muted },
        ));
        if let Some(attr) = &f.absolute_attr {
            page = page.child(row("Atributo HP", format!("{} ({})", attr.display_name, attr.name), t.text));
            page = page.child(row("Valor actual", if attr.current.is_empty() { "—".to_string() } else { attr.current.clone() }, t.text));
            page = page.child(row("Valores posibles", if attr.possible.is_empty() { "—".to_string() } else { attr.possible.clone() }, t.text));
        }
        page = page.child(
            div()
                .mt_1()
                .p_3()
                .rounded_md()
                .bg(t.warning_bg)
                .border_1()
                .border_color(t.warning_border)
                .text_xs()
                .text_color(t.warning)
                .child("El módulo Absolute/Computrace puede estar presente pero inactivo. Su activación no está en el catálogo NVAR de esta app; compruébala en BIOS Setup → Security → Absolute Persistence Module o con HP BCU en Windows. No se edita desde aquí. Deshabilitarlo permanentemente es irreversible."),
        );

        if !f.hp_attributes.is_empty() {
            page = page.child(
                div()
                    .mt_4()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(t.accent_text)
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
                    t.text,
                ));
            }
        }

        page.into_any_element()
    }

    fn render_sidebar(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let forms = self.forms_filtered();
        let changed = self.changed_count();
        let mut list = div()
            .id("forms-list")
            .flex()
            .flex_col()
            .gap_0p5()
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.forms_scroll)
            .flex_1();

        let changes_selected = self.selected_form.as_ref() == "__CHANGES__";
        list = list.child(
            div()
                .id("form-changes")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_1p5()
                .rounded_md()
                .bg(if changes_selected {
                    t.accent
                } else if changed > 0 {
                    t.warning_bg
                } else {
                    t.surface
                })
                .border_1()
                .border_color(if changes_selected {
                    t.accent
                } else if changed > 0 {
                    t.warning_border
                } else {
                    t.surface
                })
                .text_sm()
                .font_weight(if changed > 0 { FontWeight::MEDIUM } else { FontWeight::NORMAL })
                .text_color(if changes_selected {
                    t.on_accent
                } else if changed > 0 {
                    t.warning
                } else {
                    t.text_muted
                })
                .cursor_pointer()
                .hover(|d| d.bg(if changes_selected { t.accent_hover } else { t.surface_hover }))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected_form = "__CHANGES__".into();
                    this.search_input.update(cx, |input, _cx| input.reset());
                    this.search.clear();
                    this.settings_scroll.set_offset(Point::default());
                    cx.notify();
                }))
                .child("Cambios pendientes")
                .child(div().text_xs().child(format!("{}", changed))),
        );

        let key_selected = self.selected_form.as_ref() == "__KEY_SETTINGS__";
        let key_count = self.catalog.settings.iter().filter(|s| is_key_setting(s)).count();
        list = list.child(
            div()
                .id("form-key-settings")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_1p5()
                .rounded_md()
                .bg(if key_selected { t.accent } else { t.surface })
                .text_sm()
                .font_weight(if key_selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                .text_color(if key_selected { t.on_accent } else { t.text })
                .cursor_pointer()
                .hover(|d| d.bg(if key_selected { t.accent_hover } else { t.surface_hover }))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected_form = "__KEY_SETTINGS__".into();
                    this.search_input.update(cx, |input, _cx| input.reset());
                    this.search.clear();
                    this.settings_scroll.set_offset(Point::default());
                    cx.notify();
                }))
                .child("Ajustes clave")
                .child(
                    div()
                        .text_xs()
                        .text_color(if key_selected { t.on_accent } else { t.text_faint })
                        .child(format!("{}", key_count)),
                ),
        );

        let fw_selected = self.selected_form.as_ref() == "__FIRMWARE__";
        list = list.child(
            div()
                .id("form-firmware")
                .px_3()
                .py_1p5()
                .rounded_md()
                .bg(if fw_selected { t.accent } else { t.surface })
                .text_sm()
                .text_color(if fw_selected { t.on_accent } else { t.text_muted })
                .cursor_pointer()
                .hover(|d| d.bg(if fw_selected { t.accent_hover } else { t.surface_hover }))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.selected_form = "__FIRMWARE__".into();
                    this.search_input.update(cx, |input, _cx| input.reset());
                    this.search.clear();
                    this.firmware_scroll.set_offset(Point::default());
                    cx.notify();
                }))
                .child("Info Firmware / ME"),
        );

        list = list.child(div().my_1p5().h(px(1.)).bg(t.border_subtle));

        for (form, count) in forms {
            let selected = self.selected_form.as_ref() == form.as_str();
            let click_form = form.clone();
            list = list.child(
                div()
                    .id(eid!("form-{}", form))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .rounded_md()
                    .bg(if selected { t.accent_soft } else { t.surface })
                    .text_sm()
                    .font_weight(if selected { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(if selected { t.accent_text } else { t.text })
                    .cursor_pointer()
                    .hover(|d| d.bg(if selected { t.accent_soft } else { t.surface_hover }))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_form(click_form.clone(), cx);
                    }))
                    .child(div().flex_1().min_w(px(0.)).overflow_hidden().child(form))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if selected { t.accent_text } else { t.text_faint })
                            .child(format!("{}", count)),
                    ),
            );
        }

        let mut categories = div().flex().flex_wrap().gap_1();
        for cat in Category::ALL {
            let selected = self.category == cat;
            categories = categories.child(
                div()
                    .id(eid!("cat-{:?}", cat))
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .text_xs()
                    .bg(if selected { t.accent } else { t.surface_alt })
                    .text_color(if selected { t.on_accent } else { t.text_muted })
                    .cursor_pointer()
                    .hover(|d| d.bg(if selected { t.accent_hover } else { t.surface_hover }))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_category(cat, cx);
                    }))
                    .child(cat.label()),
            );
        }

        div()
            .w(px(300.))
            .flex_none()
            .h_full()
            .overflow_hidden()
            .bg(t.surface)
            .border_r_1()
            .border_color(t.border)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .p_3()
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.search_input.clone())
                    .child(categories),
            )
            .child(
                div()
                    .p_2()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .child(list),
            )
            .child(
                div()
                    .flex_none()
                    .p_2()
                    .border_t_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("import-profile")
                            .flex_1()
                            .min_w(px(0.))
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .bg(t.surface_alt)
                            .text_xs()
                            .text_color(t.text)
                            .text_center()
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.import_profile(cx);
                            }))
                            .child("Importar"),
                    )
                    .child(
                        div()
                            .id("export-profile")
                            .flex_1()
                            .min_w(px(0.))
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .bg(t.surface_alt)
                            .text_xs()
                            .text_color(if changed > 0 { t.text } else { t.text_muted })
                            .text_center()
                            .cursor_pointer()
                            .hover(|d| d.bg(t.surface_hover))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.export_profile(cx);
                            }))
                            .child("Exportar"),
                    ),
            )
            .into_any_element()
    }
}

impl Render for EditorApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::from_appearance(window.appearance());

        if let Some(fatal) = &self.fatal {
            return div()
                .size_full()
                .bg(t.bg)
                .text_color(t.text)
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
                        .text_color(t.danger)
                        .child("Equipo no compatible"),
                )
                .child(div().text_sm().max_w(px(700.)).child(fatal.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(t.text_muted)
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
                        .text_color(t.text_faint)
                        .child("Este programa está bloqueado a HP 240 G8 / placa 8819 / BIOS F.30."),
                );
        }

        let changed = self.changed_count();
        let image_ready = self.image.is_some();
        let (settings, truncated) = self.visible_settings();
        let selected = self.selected_form.clone();
        let (title, subtitle_hint) = if selected.as_ref() == "__CHANGES__" {
            (
                format!("Cambios pendientes ({})", changed),
                "Revisa Antes → Después antes de aplicar al reiniciar (UEFI) o guardar imagen.",
            )
        } else if selected.as_ref() == "__KEY_SETTINGS__" {
            (
                format!("Ajustes clave ({})", settings.len()),
                "Opciones principales para Hackintosh, Linux, virtualización, energía y arranque.",
            )
        } else if selected.as_ref() == "__FIRMWARE__" {
            (
                "Info Firmware · Intel ME, AMT y Absolute".to_string(),
                "Vista informativa de solo lectura sobre el estado del chipset y módulos.",
            )
        } else {
            (
                format!("{} · {} ajustes", selected, settings.len()),
                "Haz clic en un valor para editarlo.",
            )
        };

        let mut settings_list = div()
            .id("settings-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.settings_scroll);

        if truncated {
            settings_list = settings_list.child(
                div()
                    .px_5()
                    .py_2()
                    .text_xs()
                    .text_color(t.warning)
                    .child("Mostrando los primeros 600 resultados. Usa el buscador para filtrar."),
            );
        }

        let empty = settings.is_empty();
        for s in settings {
            let changed_row = self.is_changed(&s);
            let var_state = self.var_state(&s.var);
            let available = var_state.is_some();
            let value_control = self.render_value_control(s.clone(), &t, cx);
            let diff_label = if changed_row {
                if let (Some(orig), Some(curr)) = (var_state.map(|v| &v.original), var_state.map(|v| &v.current)) {
                    Some(format!(
                        "Antes: {} → Nuevo: {}",
                        decode_value(&s, orig),
                        decode_value(&s, curr)
                    ))
                } else {
                    None
                }
            } else {
                None
            };
            let rec = recommended_setting(&s);
            let mut detail = format!("{} @ 0x{:X} · {}B", s.var, s.offset, s.width);
            if !s.default.is_empty() {
                detail.push_str(&format!(" · default: {}", s.default));
            }
            if s.forms.contains(" | ") {
                detail.push_str(&format!(" · {}", s.forms));
            }
            let display_name = if s.name == "(sin nombre)" {
                "(campo interno sin nombre)".to_string()
            } else {
                s.name.clone()
            };
            settings_list = settings_list.child(
                div()
                    .id(eid!("setting-{}-{}", s.var, s.offset))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_5()
                    .py_3()
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .bg(if changed_row { t.warning_bg } else { t.bg })
                    .opacity(if available { 1.0 } else { 0.55 })
                    .hover(|d| d.bg(if changed_row { t.warning_bg } else { t.surface }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(if s.name == "(sin nombre)" {
                                                t.text_muted
                                            } else {
                                                t.text
                                            })
                                            .child(display_name),
                                    )
                                    .when(changed_row, |d| {
                                        d.child(
                                            div()
                                                .px_1p5()
                                                .py_0p5()
                                                .rounded_sm()
                                                .bg(t.warning_border)
                                                .text_xs()
                                                .text_color(t.on_accent)
                                                .child("Modificado"),
                                        )
                                    }),
                            )
                            .when_some(diff_label, |d, diff| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(t.warning)
                                        .child(diff),
                                )
                            })
                            .when(!s.help.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child(s.help.clone()),
                                )
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.accent_text)
                                    .child(format!("Recommended setting: {}", rec)),
                            )
                            .child(div().text_xs().text_color(t.text_faint).child(detail)),
                    )
                    .child(div().flex_none().child(value_control)),
            );
        }

        if empty {
            settings_list = settings_list.child(
                div()
                    .p_8()
                    .text_sm()
                    .text_color(t.text_muted)
                    .child(if selected.as_ref() == "__CHANGES__" {
                        "No tienes cambios pendientes todavía."
                    } else {
                        "No hay ajustes que coincidan con este filtro."
                    }),
            );
        }

        let mut root = div()
            .relative()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_close_modal))
            .on_action(cx.listener(Self::on_confirm_modal))
            .on_action(cx.listener(Self::on_focus_search))
            .bg(t.bg)
            .text_color(t.text)
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_4()
                    .py_2p5()
                    .bg(t.surface)
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                svg()
                                    .path("hp-logo.svg")
                                    .size(px(26.))
                                    .text_color(t.accent),
                            )
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text)
                                    .child("HP 240 G8 · NVRAM"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(t.surface_alt)
                                    .child(
                                        svg()
                                            .path("ami-logo.svg")
                                            .w(px(36.))
                                            .h(px(15.))
                                            .text_color(t.danger),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(format!(
                                                "{} · {}",
                                                self.machine.board, self.machine.bios
                                            )),
                                    ),
                            )
                            .when(self.pending_bootnext, |d| {
                                d.child(
                                    div()
                                        .id("cancel-bootnext")
                                        .px_2()
                                        .py_0p5()
                                        .rounded_md()
                                        .bg(t.warning_bg)
                                        .border_1()
                                        .border_color(t.warning_border)
                                        .text_xs()
                                        .text_color(t.warning)
                                        .cursor_pointer()
                                        .hover(|d| d.bg(t.surface_hover))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            this.cancel_uefi(cx);
                                        }))
                                        .child("BootNext activo · Cancelar"),
                                )
                            })
                            .when(changed > 0, |d| {
                                d.child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_md()
                                        .bg(t.warning_bg)
                                        .border_1()
                                        .border_color(t.warning_border)
                                        .text_xs()
                                        .text_color(t.warning)
                                        .child(format!("{} pendiente(s)", changed)),
                                )
                            }),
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
                                    .py_1p5()
                                    .rounded_md()
                                    .bg(t.surface_alt)
                                    .text_xs()
                                    .text_color(t.text)
                                    .cursor_pointer()
                                    .hover(|d| d.bg(t.surface_hover))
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
                                    .py_1p5()
                                    .rounded_md()
                                    .bg(t.surface_alt)
                                    .text_xs()
                                    .text_color(t.text)
                                    .cursor_pointer()
                                    .hover(|d| d.bg(t.surface_hover))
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
                                        .py_1p5()
                                        .rounded_md()
                                        .bg(t.surface_alt)
                                        .text_xs()
                                        .text_color(t.warning)
                                        .cursor_pointer()
                                        .hover(|d| d.bg(t.surface_hover))
                                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                            this.discard_changes(cx);
                                        }))
                                        .child("Descartar"),
                                )
                            })
                            .child(
                                div()
                                    .id("save-image")
                                    .px_3()
                                    .py_1p5()
                                    .rounded_md()
                                    .bg(if changed > 0 && image_ready {
                                        t.success_bg
                                    } else {
                                        t.surface_alt
                                    })
                                    .text_xs()
                                    .font_weight(if changed > 0 && image_ready {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if changed > 0 && image_ready {
                                        t.on_accent
                                    } else {
                                        t.text_muted
                                    })
                                    .cursor_pointer()
                                    .hover(|d| {
                                        d.bg(if changed > 0 && image_ready {
                                            t.success_hover
                                        } else {
                                            t.surface_hover
                                        })
                                    })
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.save_image(cx);
                                    }))
                                    .child(format!("Guardar imagen ({})", changed)),
                            )
                            .child(
                                div()
                                    .id("apply-uefi")
                                    .px_3()
                                    .py_1p5()
                                    .rounded_md()
                                    .bg(if changed > 0 { t.accent } else { t.surface_alt })
                                    .text_xs()
                                    .font_weight(if changed > 0 {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if changed > 0 { t.on_accent } else { t.text_muted })
                                    .cursor_pointer()
                                    .hover(|d| {
                                        d.bg(if changed > 0 {
                                            t.accent_hover
                                        } else {
                                            t.surface_hover
                                        })
                                    })
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.apply_uefi(cx);
                                    }))
                                    .child(format!("Aplicar en NVRAM ({})", changed)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .child(self.render_sidebar(&t, cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h(px(0.))
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex_none()
                                    .px_5()
                                    .py_2p5()
                                    .border_b_1()
                                    .border_color(t.border_subtle)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .overflow_hidden()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .text_xs()
                                            .text_color(t.text_faint)
                                            .child(subtitle_hint),
                                    ),
                            )
                            .child(if selected.as_ref() == "__FIRMWARE__" {
                                self.render_firmware_page(&t, cx)
                            } else {
                                settings_list.into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .px_4()
                    .py_1p5()
                    .overflow_hidden()
                    .bg(t.surface)
                    .border_t_1()
                    .border_color(t.border)
                    .text_xs()
                    .text_color(t.text_muted)
                    .child(self.status.clone()),
            );

        if let Some(modal) = self.render_modal(&t, cx) {
            root = root.child(modal);
        }
        root
    }
}
