//! Estado y acciones del editor. El dibujo está en `app/view.rs`.
mod theme;
mod view;

use crate::firmware::FirmwareInfo;
use crate::image::{BiosImage, default_image_path};
use crate::index::Index;
use crate::model::{
    Catalog, Change, Machine, Patch, Pending, Setting, decode_utf16, encode_utf16, factory_value,
    guid_to_efi_bytes, high_risk_reason, is_editable, is_milliwatts, read_live_var, read_unsigned,
    switch_values, write_unsigned,
};
use crate::text_input::TextInput;
use crate::uefi_install;
use gpui::{
    Context, Entity, FocusHandle, Focusable, PathPromptOptions, ScrollHandle, ScrollStrategy,
    SharedString, UniformListScrollHandle, Window, actions, prelude::*,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::Output;
use std::rc::Rc;

actions!(
    editor,
    [CloseModal, ConfirmModal, FocusSearch, SelectPrevious, SelectNext]
);

struct VarState {
    attrs: u32,
    original: Vec<u8>,
    current: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Keys,
    Changes,
    Firmware,
    /// Posición en `Index::forms`.
    Form(usize),
}

/// Fila de la barra lateral.
#[derive(Clone, Copy)]
enum SideRow {
    Group(usize),
    Form(usize),
}

enum Modal {
    Info { title: SharedString, message: SharedString },
    Log { content: SharedString },
    Review,
}

pub struct EditorApp {
    focus_handle: FocusHandle,
    catalog: Rc<Catalog>,
    index: Index,
    machine: Machine,
    vars: HashMap<String, VarState>,
    /// Ajustes cuyo valor difiere del leído en NVRAM.
    changed: BTreeSet<usize>,
    view: View,
    search: String,
    only_modified: bool,
    /// Ajustes de la lista actual. Solo se recalcula cuando cambia el filtro.
    visible: Vec<usize>,
    selected: Option<usize>,
    open_groups: BTreeSet<usize>,
    side_rows: Vec<SideRow>,
    search_input: Entity<TextInput>,
    edit_input: Entity<TextInput>,
    modal: Option<Modal>,
    status: SharedString,
    fatal: Option<SharedString>,
    image: Option<BiosImage>,
    image_error: Option<SharedString>,
    firmware: FirmwareInfo,
    pending: Pending,
    busy: bool,
    list_scroll: UniformListScrollHandle,
    side_scroll: UniformListScrollHandle,
    detail_scroll: ScrollHandle,
    firmware_scroll: ScrollHandle,
    log_scroll: ScrollHandle,
}

impl EditorApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let catalog = Rc::new(Catalog::load().expect("catálogo embebido inválido"));
        let index = Index::new(&catalog);
        let machine = Machine::read();
        let fatal = machine.validate(&catalog).err().map(SharedString::from);
        let search_input = cx.new(|cx| {
            TextInput::new(cx, format!("Buscar entre {} ajustes", catalog.settings.len()))
        });
        let edit_input = cx.new(|cx| TextInput::new(cx, "Valor nuevo"));
        let (image, image_error) =
            match BiosImage::open(default_image_path(), &catalog.variables) {
                Ok(img) => (Some(img), None),
                Err(e) => (None, Some(SharedString::from(format!("{e}")))),
            };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            selected: index.keys.first().copied(),
            catalog,
            index,
            machine,
            vars: HashMap::new(),
            changed: BTreeSet::new(),
            view: if std::env::var("HP_NVRAM_START").as_deref() == Ok("firmware") {
                View::Firmware
            } else {
                View::Keys
            },
            search: String::new(),
            only_modified: false,
            visible: Vec::new(),
            open_groups: BTreeSet::from([0, 1]),
            side_rows: Vec::new(),
            search_input: search_input.clone(),
            edit_input,
            modal: None,
            status: "".into(),
            fatal,
            image,
            image_error,
            firmware: FirmwareInfo::default(),
            pending: Pending::None,
            busy: false,
            list_scroll: UniformListScrollHandle::new(),
            side_scroll: UniformListScrollHandle::new(),
            detail_scroll: ScrollHandle::new(),
            firmware_scroll: ScrollHandle::new(),
            log_scroll: ScrollHandle::new(),
        };
        app.rebuild_side_rows();
        app.reload(cx);
        cx.observe(&search_input, |this, input, cx| {
            let text = input.read(cx).content().trim().to_string();
            if this.search != text {
                this.search = text;
                this.list_replaced(cx);
            }
        })
        .detach();
        app
    }

    pub fn focus(&self, window: &mut Window) {
        window.focus(&self.focus_handle);
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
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
        self.status = if !missing.is_empty() {
            format!("Faltan variables: {}", missing.join("; ")).into()
        } else if self.image.is_some() {
            "Valores leídos de la NVRAM.".into()
        } else {
            "Valores leídos de la NVRAM. Sin 08819.bin no se puede guardar una imagen modificada."
                .into()
        };
        self.refresh_firmware();
        self.pending = uefi_install::check_pending(|name| {
            self.vars.get(name).map(|state| hex::encode(&state.original))
        });
        if self.pending == Pending::Applied {
            self.pending = Pending::None;
            self.status = "Los cambios programados se aplicaron correctamente al arrancar.".into();
        }
        self.refresh_changed();
        self.rebuild_visible();
        self.sync_edit_input(cx);
        cx.notify();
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

    fn setting(&self, i: usize) -> Rc<Setting> {
        self.catalog.settings[i].clone()
    }

    fn current_value(&self, s: &Setting) -> Option<u64> {
        let raw = self.current_slice(s)?;
        read_unsigned(raw, 0, raw.len())
    }

    fn is_changed(&self, i: usize) -> bool {
        self.changed.contains(&i)
    }

    fn differs(&self, i: usize) -> bool {
        let s = &self.catalog.settings[i];
        match (self.current_slice(s), self.original_slice(s)) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        }
    }

    fn refresh_changed(&mut self) {
        self.changed = (0..self.catalog.settings.len())
            .filter(|&i| self.differs(i))
            .collect();
        if self.view == View::Changes {
            self.rebuild_visible();
        }
    }

    /// Actualiza los cambios tras editar una variable. Varios ajustes pueden
    /// compartir los mismos bytes, así que se revisan todos los suyos.
    fn after_edit(&mut self, var: &str, cx: &mut Context<Self>) {
        for &i in self.index.settings_of(var) {
            if self.differs(i) {
                self.changed.insert(i);
            } else {
                self.changed.remove(&i);
            }
        }
        if self.view == View::Changes {
            self.rebuild_visible();
        }
        cx.notify();
    }

    fn rebuild_visible(&mut self) {
        let mut list = if !self.search.is_empty() {
            self.index.search(&self.search)
        } else {
            match self.view {
                View::Keys => self.index.keys.clone(),
                View::Changes => self.index.sorted(|i| self.changed.contains(&i)),
                View::Firmware => Vec::new(),
                View::Form(f) => self.index.forms[f].settings.clone(),
            }
        };
        if self.only_modified {
            list.retain(|&i| {
                let s = &self.catalog.settings[i];
                factory_value(s).is_some_and(|f| self.current_value(s).is_some_and(|v| v != f))
            });
        }
        self.visible = list;
    }

    fn rebuild_side_rows(&mut self) {
        self.side_rows.clear();
        let mut last = None;
        for (f, form) in self.index.forms.iter().enumerate() {
            if last != Some(form.group) {
                last = Some(form.group);
                self.side_rows.push(SideRow::Group(form.group));
            }
            if self.open_groups.contains(&form.group) {
                self.side_rows.push(SideRow::Form(f));
            }
        }
    }

    fn toggle_group(&mut self, group: usize, cx: &mut Context<Self>) {
        if !self.open_groups.remove(&group) {
            self.open_groups.insert(group);
        }
        self.rebuild_side_rows();
        cx.notify();
    }

    fn show(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        self.clear_search(cx);
        self.list_replaced(cx);
    }

    /// Muestra una lista nueva desde el principio, con un ajuste suyo elegido.
    fn list_replaced(&mut self, cx: &mut Context<Self>) {
        self.rebuild_visible();
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
        if let Some(&first) = self.visible.first()
            && !self.selected.is_some_and(|i| self.visible.contains(&i))
        {
            self.select(first, cx);
        }
        cx.notify();
    }

    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search.clear();
        self.search_input.update(cx, |input, _| input.reset());
    }

    fn toggle_only_modified(&mut self, cx: &mut Context<Self>) {
        self.only_modified = !self.only_modified;
        self.list_replaced(cx);
    }

    fn select(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.selected != Some(i) {
            self.selected = Some(i);
            self.detail_scroll.set_offset(Default::default());
            self.sync_edit_input(cx);
        }
        cx.notify();
    }

    /// Carga en el campo de edición el valor del ajuste seleccionado.
    fn sync_edit_input(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.selected.map(|i| self.setting(i)) else {
            return;
        };
        let text = match s.kind.as_str() {
            "Numeric" => self.current_value(&s).map(|v| v.to_string()),
            "String" => self.current_slice(&s).map(decode_utf16),
            _ => return,
        };
        self.edit_input
            .update(cx, |input, cx| input.set_content(text.unwrap_or_default(), cx));
    }

    fn set_bytes(&mut self, i: usize, bytes: &[u8], cx: &mut Context<Self>) {
        let s = self.setting(i);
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
        self.after_edit(&s.var, cx);
    }

    fn set_unsigned(&mut self, i: usize, value: u64, cx: &mut Context<Self>) {
        let s = self.setting(i);
        let Some(state) = self.vars.get_mut(&s.var) else {
            return;
        };
        write_unsigned(&mut state.current, s.offset, s.width, value);
        self.after_edit(&s.var, cx);
    }

    fn toggle_switch(&mut self, i: usize, cx: &mut Context<Self>) {
        let s = self.setting(i);
        self.select(i, cx);
        if let (Some((off, on)), Some(value)) = (switch_values(&s), self.current_value(&s)) {
            self.set_unsigned(i, if value == on { off } else { on }, cx);
        }
    }

    fn undo_setting(&mut self, i: usize, cx: &mut Context<Self>) {
        let s = self.setting(i);
        if let Some(original) = self.original_slice(&s).map(<[u8]>::to_vec) {
            self.set_bytes(i, &original, cx);
            self.sync_edit_input(cx);
        }
        if self.changed.is_empty() && matches!(self.modal, Some(Modal::Review)) {
            self.close_modal(cx);
        }
    }

    fn discard_changes(&mut self, cx: &mut Context<Self>) {
        for state in self.vars.values_mut() {
            state.current.clone_from(&state.original);
        }
        self.refresh_changed();
        self.sync_edit_input(cx);
        self.status = "Cambios descartados.".into();
        self.close_modal(cx);
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    fn open_review(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if self.changed.is_empty() {
            self.status = "No hay cambios pendientes.".into();
        } else {
            self.modal = Some(Modal::Review);
        }
        cx.notify();
    }

    fn on_close_modal(&mut self, _: &CloseModal, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal.is_some() {
            self.close_modal(cx);
        } else if !self.search.is_empty() {
            self.clear_search(cx);
            self.list_replaced(cx);
        }
        self.focus(window);
    }

    /// Intro nunca aplica cambios a la NVRAM: la revisión exige un clic.
    fn on_confirm_modal(&mut self, _: &ConfirmModal, window: &mut Window, cx: &mut Context<Self>) {
        match self.modal {
            Some(Modal::Info { .. } | Modal::Log { .. }) => self.close_modal(cx),
            Some(Modal::Review) => {}
            None if self.editing(window, cx) => self.apply_edit_input(cx),
            None => {}
        }
    }

    fn on_focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal.is_none() {
            self.search_input.read(cx).focus(window);
        }
    }

    fn on_select_previous(&mut self, _: &SelectPrevious, window: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(-1, window, cx);
    }

    fn on_select_next(&mut self, _: &SelectNext, window: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(1, window, cx);
    }

    fn editing(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.edit_input.focus_handle(cx).is_focused(window)
    }

    /// Las flechas recorren la lista o, en el campo numérico, cambian el valor.
    fn move_selection(&mut self, step: i64, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal.is_some() {
            return;
        }
        if self.editing(window, cx) {
            if let Some(i) = self.selected
                && self.catalog.settings[i].kind == "Numeric"
            {
                self.adjust_numeric(i, -step * numeric_step(&self.catalog.settings[i]), cx);
            }
            return;
        }
        if self.visible.is_empty() {
            return;
        }
        let last = self.visible.len() - 1;
        let row = self
            .selected
            .and_then(|i| self.visible.iter().position(|&v| v == i))
            .map_or(0, |row| row.saturating_add_signed(step as isize).min(last));
        self.select(self.visible[row], cx);
        self.list_scroll.scroll_to_item(row, ScrollStrategy::Center);
    }

    fn apply_edit_input(&mut self, cx: &mut Context<Self>) {
        let Some(i) = self.selected else { return };
        let s = self.setting(i);
        if !is_editable(&s) {
            return;
        }
        let text = self.edit_input.read(cx).content().to_string();
        match s.kind.as_str() {
            "Numeric" => {
                let Some(value) = parse_number(&text, &s) else {
                    self.status = "Valor numérico inválido".into();
                    cx.notify();
                    return;
                };
                self.set_unsigned(i, value, cx);
                self.sync_edit_input(cx);
            }
            "String" => {
                let max = s.max_chars.unwrap_or(s.width / 2);
                if text.encode_utf16().count() > max {
                    self.status = format!("Máximo {max} caracteres para este campo").into();
                    cx.notify();
                    return;
                }
                self.set_bytes(i, &encode_utf16(&text, s.width), cx);
            }
            _ => {}
        }
    }

    fn collect_changes(&self) -> Vec<Change> {
        self.changed
            .iter()
            .filter_map(|&i| {
                let s = &self.catalog.settings[i];
                Some(Change {
                    var: s.var.clone(),
                    guid: s.guid.clone(),
                    offset: s.offset,
                    width: s.width,
                    before: hex::encode(self.original_slice(s)?),
                    after: hex::encode(self.current_slice(s)?),
                })
            })
            .collect()
    }

    fn collect_risk_warnings(&self) -> Vec<String> {
        self.changed
            .iter()
            .filter_map(|&i| {
                let s = &self.catalog.settings[i];
                let reason = high_risk_reason(s, self.current_slice(s)?)?;
                Some(format!("{}: {}", s.name, reason))
            })
            .collect()
    }

    /// Suma exactamente `delta` al valor, sin salir de los límites del campo.
    fn adjust_numeric(&mut self, i: usize, delta: i64, cx: &mut Context<Self>) {
        let s = self.setting(i);
        if let Some(current) = self.current_value(&s) {
            self.set_unsigned(i, clamp_value(current.saturating_add_signed(delta), &s), cx);
            self.sync_edit_input(cx);
        }
    }

    fn save_auto_backup(&self) -> Result<PathBuf, String> {
        #[cfg(target_os = "macos")]
        let base = crate::macos::data_dir()
            .unwrap_or_else(|| std::env::temp_dir().join("hp-nvram-editor"));
        #[cfg(not(target_os = "macos"))]
        let base = std::env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("hp-nvram-editor");
        let dir = base.join("backups");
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
        self.refresh_changed();
        self.sync_edit_input(cx);
        if applied > 0 {
            self.show(View::Changes, cx);
        }
        cx.notify();
    }

    /// Recupera como ediciones los cambios que estaban programados.
    fn restore_scheduled(&mut self, scheduled: &BTreeMap<String, String>) {
        for (name, data) in scheduled {
            if let (Some(state), Ok(data)) = (self.vars.get_mut(name), hex::decode(data)) {
                merge_unedited(&mut state.current, &state.original, &data);
            }
        }
    }

    /// Vuelve a leer los valores guardados sin perder las ediciones. Tras
    /// cancelar, lo que estaba programado reaparece como cambio pendiente.
    fn reread_originals(&mut self, cx: &mut Context<Self>) {
        for meta in &self.catalog.variables {
            if let (Ok(live), Some(state)) = (read_live_var(meta), self.vars.get_mut(&meta.name)) {
                state.original = live.data;
            }
        }
        self.refresh_changed();
        cx.notify();
    }

    fn show_error(&mut self, title: &'static str, message: String, cx: &mut Context<Self>) {
        self.status = title.into();
        self.modal = Some(Modal::Info {
            title: title.into(),
            message: message.into(),
        });
        cx.notify();
    }

    /// Muestra el error de un comando con privilegios.
    fn show_failure(&mut self, title: &'static str, out: &Output, cx: &mut Context<Self>) {
        let stderr = String::from_utf8_lossy(&out.stderr);
        if out.status.code() == Some(126) || stderr.contains("(-128)") {
            self.status = "Autenticación cancelada; no se ha cambiado nada.".into();
            cx.notify();
            return;
        }
        let text = if stderr.trim().is_empty() {
            String::from_utf8_lossy(&out.stdout).to_string()
        } else {
            stderr.to_string()
        };
        self.show_error(title, clean_error(&text), cx);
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
        if self.pending == Pending::Scheduled {
            self.show_error(
                "Ya hay cambios programados",
                "Un segundo parche sustituiría al primero. Reinicia para aplicar los cambios programados, o cancélalos para aplicarlos todos juntos.".into(),
                cx,
            );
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
        let mut vars: Vec<&str> = changes.iter().map(|c| c.var.as_str()).collect();
        vars.sort_unstable();
        vars.dedup();
        let nvars = vars.len();
        let scheduled: BTreeMap<String, String> = vars
            .iter()
            .filter_map(|name| {
                Some((name.to_string(), hex::encode(&self.vars.get(*name)?.current)))
            })
            .collect();

        self.busy = true;
        self.status = "Esperando autenticación para instalar el helper UEFI...".into();
        cx.notify();

        let path_for_bg = path.clone();
        let task = cx.background_executor().spawn(async move {
            let out = uefi_install::elevated(
                &exe,
                &["--install-uefi".as_ref(), path_for_bg.as_os_str()],
            )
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
                        this.refresh_changed();
                        this.pending = Pending::Scheduled;
                        uefi_install::mark_scheduled(scheduled);
                        let message = format!(
                            "Se programaron {} variable(s) para el próximo reinicio.\n\n{}\n\n{}\n\nPodrás ver el resultado pulsando «Log UEFI» en la barra superior.",
                            nvars, backup_note, uefi_install::REBOOT_HELP
                        );
                        this.status = format!("Cambios programados. {backup_note}").into();
                        this.modal = Some(Modal::Info {
                            title: "Cambios programados".into(),
                            message: message.into(),
                        });
                    }
                    Ok(out) => this.show_failure("No se pudieron programar los cambios", &out, cx),
                    Err(e) => {
                        this.show_error(
                            "No se pudo pedir la contraseña",
                            format!("{}: {e}", uefi_install::ELEVATION_TOOL),
                            cx,
                        );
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
        self.busy = true;
        self.status = "Cancelando aplicación UEFI pendiente...".into();
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            uefi_install::elevated(&exe, &["--cancel-uefi".as_ref()]).output()
        });
        cx.spawn(async move |this, cx| {
            let output = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match output {
                    Ok(out) if out.status.success() => {
                        this.pending = Pending::None;
                        this.restore_scheduled(&uefi_install::scheduled_vars());
                        uefi_install::clear_scheduled();
                        this.reread_originals(cx);
                        this.status = uefi_install::CANCELLED_MESSAGE.into();
                    }
                    Ok(out) => this.show_failure("No se pudo cancelar", &out, cx),
                    Err(e) => {
                        this.show_error(
                            "No se pudo pedir la contraseña",
                            format!("{}: {e}", uefi_install::ELEVATION_TOOL),
                            cx,
                        );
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
        if let Ok(dir) = uefi_install::esp_dir() {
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
        self.busy = true;
        self.status = "Leyendo log UEFI...".into();
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            uefi_install::elevated(&exe, &["--uefi-log".as_ref()]).output()
        });
        cx.spawn(async move |this, cx| {
            let output = task.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match output {
                    Ok(out) if out.status.success() => {
                        let log = String::from_utf8_lossy(&out.stdout).to_string();
                        if !uefi_install::log_is_pending(&log) {
                            this.pending = Pending::None;
                            uefi_install::clear_scheduled();
                        }
                        this.status = "Log UEFI leído.".into();
                        this.modal = Some(Modal::Log {
                            content: log.trim().to_string().into(),
                        });
                    }
                    Ok(out) => this.show_failure("No se pudo leer el log UEFI", &out, cx),
                    Err(e) => {
                        this.show_error(
                            "No se pudo pedir la contraseña",
                            format!("{}: {e}", uefi_install::ELEVATION_TOOL),
                            cx,
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn execute_save_image(&mut self, cx: &mut Context<Self>) {
        let Some(image) = &self.image else {
            self.status = "No hay imagen editable. Define HP_NVRAM_IMAGE.".into();
            cx.notify();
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
}

/// Copia en `current` los bytes programados, salvo donde ya hay una edición.
fn merge_unedited(current: &mut [u8], original: &[u8], scheduled: &[u8]) {
    if current.len() != scheduled.len() || current.len() != original.len() {
        return;
    }
    for ((byte, original), scheduled) in current.iter_mut().zip(original).zip(scheduled) {
        if byte == original {
            *byte = *scheduled;
        }
    }
}

/// Quita lo que añade AppleScript: `103:180: execution error: … (1)`.
fn clean_error(text: &str) -> String {
    let text = text.trim();
    let text = text.split_once("execution error: ").map_or(text, |(_, t)| t);
    let text = text.strip_prefix("ERROR: ").unwrap_or(text);
    let text = match text.rsplit_once(" (") {
        Some((message, code))
            if code.strip_suffix(')').is_some_and(|c| c.parse::<i32>().is_ok()) =>
        {
            message
        }
        _ => text,
    };
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_else(|| "Error desconocido.".into())
}

/// Incremento que HP define para un ajuste numérico.
fn numeric_step(s: &Setting) -> i64 {
    s.step.unwrap_or(1).clamp(1, u32::MAX.into()) as i64
}

fn clamp_value(value: u64, s: &Setting) -> u64 {
    let width_max = if s.width >= 8 {
        u64::MAX
    } else {
        (1u64 << (s.width * 8)) - 1
    };
    value
        .max(s.min.unwrap_or(0))
        .min(s.max.unwrap_or(u64::MAX))
        .min(width_max)
}

/// Interpreta un número decimal o `0x…` y lo ajusta a los límites del campo.
fn parse_number(text: &str, s: &Setting) -> Option<u64> {
    let text = text.trim().replace('_', "").to_lowercase();
    let value = match text.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok()?,
        None => text.parse().ok()?,
    };
    Some(clamp_value(value, s))
}

/// Incrementos de los botones: pequeño y grande.
fn button_steps(s: &Setting) -> (i64, i64) {
    if is_milliwatts(s) {
        (1000, 5000)
    } else {
        (numeric_step(s), numeric_step(s) * 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelled_changes_return_without_losing_new_edits() {
        let mut current = [1, 9, 3];
        merge_unedited(&mut current, &[1, 2, 3], &[1, 5, 7]);
        assert_eq!(current, [1, 9, 7]);
        let mut short = [1, 2];
        merge_unedited(&mut short, &[1, 2], &[5]);
        assert_eq!(short, [1, 2]);
    }

    #[test]
    fn errors_are_shown_without_applescript_noise() {
        assert_eq!(
            clean_error("103:180: execution error: ERROR: falta X (ver README) (1)\n"),
            "Falta X (ver README)"
        );
        assert_eq!(clean_error("ERROR: falta X (ver README)"), "Falta X (ver README)");
        assert_eq!(clean_error(""), "Error desconocido.");
    }

    #[test]
    fn numbers_are_parsed_and_clamped() {
        let cat = Catalog::load().unwrap();
        let s = cat.setting("CpuSetup", 0xCA, 1).unwrap();
        assert_eq!(parse_number("0x5", s), Some(5));
        assert_eq!(parse_number(" 7 ", s), Some(7));
        assert_eq!(parse_number("-1", s), None);
        assert_eq!(parse_number("abc", s), None);
        assert!(parse_number("99999", s).unwrap() <= s.max.unwrap_or(255));
    }

    /// El firmware define un paso de 125 mW; «+1 W» debe sumar 1000, no 125000.
    #[test]
    fn step_buttons_add_what_they_say() {
        let cat = Catalog::load().unwrap();
        let pl2 = cat.setting("CpuSetup", 0x38, 4).unwrap();
        assert_eq!(numeric_step(pl2), 125);
        assert_eq!(button_steps(pl2), (1000, 5000));
        assert_eq!(clamp_value(35000u64.saturating_add_signed(1000), pl2), 36000);
        assert_eq!(clamp_value(500u64.saturating_add_signed(-1000), pl2), pl2.min.unwrap_or(0));
        assert_eq!(clamp_value(u64::MAX, pl2), pl2.max.unwrap());
    }
}
