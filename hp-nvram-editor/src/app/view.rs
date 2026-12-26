//! Dibujo de la ventana. Las listas solo construyen las filas visibles.
use super::theme::Theme;
use super::{EditorApp, Modal, SideRow, View, button_steps};
use crate::index::GROUPS;
use crate::model::{
    Pending, Setting, factory_value, gms_prealloc_mib, high_risk_reason, is_aperture_size,
    is_dvmt_prealloc, is_editable, is_milliwatts, option_is_extended, recommended_setting, short_value,
    switch_values, value_label, var_description,
};
use crate::uefi_install;
use gpui::{
    AnyElement, ClickEvent, Context, Div, Focusable, FontWeight, IntoElement, Pixels, Render, Rgba,
    ScrollHandle, SharedString, Stateful, UniformListScrollHandle, Window, div, prelude::*, px,
    relative, svg, uniform_list,
};
use std::ops::Range;
use std::rc::Rc;

const ROW_HEIGHT: f32 = 48.;
const SIDE_ROW_HEIGHT: f32 = 30.;
const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "monospace"
};

macro_rules! eid {
    ($($arg:tt)*) => { SharedString::from(format!($($arg)*)) };
}

/// Medidas que dependen del ancho de la ventana.
#[derive(Clone, Copy)]
struct Layout {
    sidebar: f32,
    detail: f32,
    factory_column: bool,
}

impl Layout {
    fn for_width(width: Pixels) -> Self {
        if width < px(1140.) {
            Self {
                sidebar: 212.,
                detail: 284.,
                factory_column: false,
            }
        } else {
            Self {
                sidebar: 264.,
                detail: 324.,
                factory_column: true,
            }
        }
    }
}

/// Recorta el texto con «…». `truncate()` no sirve: con `nowrap`, gpui 0.2.2
/// reutiliza la primera medida del texto, hecha antes de conocer el ancho.
fn one_line(d: Div) -> Div {
    d.overflow_hidden().text_ellipsis().line_clamp(1)
}

fn display_name(s: &Setting) -> SharedString {
    if s.name == "(sin nombre)" {
        "Campo interno sin nombre".into()
    } else {
        s.name.clone().into()
    }
}

fn quiet_button(id: impl Into<SharedString>, label: impl IntoElement, t: &Theme) -> Stateful<Div> {
    let (hover, text) = (t.raised, t.text);
    div()
        .id(id.into())
        .flex_none()
        .h(px(34.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .text_color(t.text_muted)
        .cursor_pointer()
        .hover(move |d| d.bg(hover).text_color(text))
        .child(label)
}

fn outline_button(id: impl Into<SharedString>, label: impl IntoElement, t: &Theme) -> Stateful<Div> {
    quiet_button(id, label, t)
        .border_1()
        .border_color(t.border)
        .text_color(t.text)
}

fn primary_button(
    id: impl Into<SharedString>,
    label: impl IntoElement,
    enabled: bool,
    t: &Theme,
) -> Stateful<Div> {
    let hover = t.accent_hover;
    let button = div()
        .id(id.into())
        .flex_none()
        .h(px(34.))
        .px(px(16.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label);
    if enabled {
        button
            .bg(t.accent)
            .text_color(t.on_accent)
            .cursor_pointer()
            .hover(move |d| d.bg(hover))
    } else {
        button.bg(t.raised).text_color(t.text_faint)
    }
}

fn icon(path: &'static str, size: f32, color: Rgba) -> impl IntoElement {
    svg().path(path).flex_none().size(px(size)).text_color(color)
}

/// Indicador de posición para una lista con `content` píxeles de alto.
fn scroll_thumb(handle: &ScrollHandle, content: f32, t: &Theme) -> Option<Div> {
    let view = f32::from(handle.bounds().size.height);
    let max = content - view;
    if view <= 0. || max <= 0. {
        return None;
    }
    let height = (view * view / content).max(28.);
    let progress = (-f32::from(handle.offset().y) / max).clamp(0., 1.);
    Some(
        div()
            .absolute()
            .right(px(2.))
            .top(px(progress * (view - height)))
            .w(px(5.))
            .h(px(height))
            .rounded(px(3.))
            .bg(t.thumb),
    )
}

fn list_thumb(handle: &UniformListScrollHandle, rows: usize, height: f32, t: &Theme) -> Option<Div> {
    let base = handle.0.borrow().base_handle.clone();
    scroll_thumb(&base, rows as f32 * height, t)
}

fn switch(on: bool, changed: bool, t: &Theme) -> Div {
    div()
        .flex_none()
        .w(px(32.))
        .h(px(18.))
        .p(px(2.))
        .flex()
        .items_center()
        .rounded(px(9.))
        .border_1()
        .when(on, |d| {
            let color = if changed { t.warning } else { t.accent };
            d.justify_end().bg(color).border_color(color)
        })
        .when(!on, |d| {
            d.border_color(if changed { t.warning } else { t.text_faint })
        })
        .child(div().size(px(12.)).rounded(px(6.)).bg(if on {
            t.bg
        } else {
            t.text_faint
        }))
}

fn dialog(width: f32, t: &Theme) -> Div {
    div()
        .w(px(width))
        .max_w_full()
        .max_h(relative(0.92))
        .overflow_hidden()
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .rounded(px(12.))
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(16.))
}

fn dialog_title(title: impl IntoElement) -> Div {
    div()
        .flex_none()
        .text_size(px(20.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

fn notice(text: impl IntoElement, t: &Theme) -> Div {
    div()
        .flex_none()
        .p(px(12.))
        .rounded(px(8.))
        .bg(t.warning_bg)
        .text_color(t.warning)
        .child(text)
}

impl EditorApp {
    fn render_header(&self, layout: Layout, window: &Window, t: &Theme, cx: &mut Context<Self>) -> Div {
        let changes = self.changed.len();
        let searching = self.search_input.focus_handle(cx).is_focused(window);
        let review = match changes {
            0 => "Sin cambios".to_string(),
            1 => "Revisar 1 cambio".to_string(),
            n => format!("Revisar {n} cambios"),
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(12.))
            .pl(px(16.))
            .pr(px(12.))
            .py(px(8.))
            .bg(t.surface)
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .flex_none()
                    .w(px(layout.sidebar - 28.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(icon("hp-logo.svg", 26., t.accent))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("HP 240 G8 NVRAM"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .text_size(px(12.))
                                    .text_color(t.text_faint)
                                    .child(format!("Placa {}", self.machine.board))
                                    .child(
                                        svg()
                                            .path("ami-logo.svg")
                                            .w(px(25.))
                                            .h(px(11.))
                                            .text_color(t.text_faint),
                                    )
                                    .child(self.machine.bios.clone()),
                            ),
                    ),
            )
            .child(
                div().flex_1().min_w(px(120.)).child(
                    div()
                        .w_full()
                        .max_w(px(560.))
                        .h(px(34.))
                        .pl(px(12.))
                        .pr(px(12.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .rounded(px(8.))
                        .bg(t.bg)
                        .border_1()
                        .border_color(if searching { t.accent } else { t.border })
                        .child(icon("search.svg", 15., t.text_faint))
                        .child(div().flex_1().min_w(px(0.)).child(self.search_input.clone()))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(12.))
                                .text_color(t.text_faint)
                                .child(if searching && !self.search.is_empty() {
                                    "Esc"
                                } else if cfg!(target_os = "macos") {
                                    "⌘F"
                                } else {
                                    "Ctrl+F"
                                }),
                        ),
                ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(quiet_button("reload", "Recargar", t).on_click(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            // Recargar perdería las ediciones sin avisar.
                            if this.changed.is_empty() {
                                this.reload(cx);
                            } else {
                                this.status =
                                    "Descarta los cambios pendientes antes de recargar.".into();
                                cx.notify();
                            }
                        },
                    )))
                    .child(quiet_button("import", "Importar", t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.import_profile(cx)),
                    ))
                    .child(quiet_button("export", "Exportar", t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.export_profile(cx)),
                    ))
                    .child(quiet_button("uefi-log", "Log UEFI", t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.show_uefi_log(cx)),
                    ))
                    .child(
                        primary_button("review", review, changes > 0, t)
                            .ml(px(8.))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.open_review(cx)
                            })),
                    ),
            )
    }

    fn render_pin(
        &self,
        id: &'static str,
        label: &'static str,
        count: Option<usize>,
        view: View,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = self.search.is_empty() && self.view == view;
        let hover = t.raised;
        let highlight = view == View::Changes && !self.changed.is_empty();
        div()
            .id(id)
            .h(px(32.))
            .px(px(10.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(6.))
            .cursor_pointer()
            .when(active, |d| {
                d.bg(t.accent_soft).font_weight(FontWeight::SEMIBOLD)
            })
            .when(!active, |d| d.hover(move |d| d.bg(hover)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.show(view, cx)))
            .child(label)
            .when_some(count, |d, n| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .text_color(if highlight { t.warning } else { t.text_faint })
                        .child(n.to_string()),
                )
            })
    }

    fn render_side_row(&self, row: SideRow, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let hover = t.raised;
        let base = |id: SharedString| {
            div()
                .id(id)
                .h(px(SIDE_ROW_HEIGHT))
                .w_full()
                .pr(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(6.))
                .cursor_pointer()
        };
        let count = |n: usize| {
            div()
                .flex_none()
                .text_size(px(12.))
                .font_weight(FontWeight::NORMAL)
                .text_color(t.text_faint)
                .child(n.to_string())
        };
        match row {
            SideRow::Group(group) => {
                let open = self.open_groups.contains(&group);
                let total = self.index.forms.iter().filter(|f| f.group == group).count();
                base(eid!("group-{group}"))
                    .pl(px(6.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_muted)
                    .hover(move |d| d.bg(hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.toggle_group(group, cx)
                    }))
                    .child(icon(
                        if open { "chevron-down.svg" } else { "chevron-right.svg" },
                        12.,
                        t.text_muted,
                    ))
                    .child(div().flex_1().min_w(px(0.)).map(one_line).child(GROUPS[group]))
                    .child(count(total))
                    .into_any_element()
            }
            SideRow::Form(f) => {
                let form = &self.index.forms[f];
                let active = self.search.is_empty() && self.view == View::Form(f);
                base(eid!("form-{f}"))
                    .pl(px(24.))
                    .text_color(if active { t.text } else { t.text_muted })
                    .when(active, |d| d.bg(t.accent_soft))
                    .when(!active, |d| d.hover(move |d| d.bg(hover)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.show(View::Form(f), cx)
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .map(one_line)
                            .child(form.name.clone()),
                    )
                    .child(count(form.settings.len()))
                    .into_any_element()
            }
        }
    }

    fn render_sidebar(&self, layout: Layout, t: &Theme, cx: &mut Context<Self>) -> Div {
        let theme = *t;
        let rows = self.side_rows.len();
        div()
            .flex_none()
            .w(px(layout.sidebar))
            .h_full()
            .flex()
            .flex_col()
            .bg(t.surface)
            .border_r_1()
            .border_color(t.border)
            .child(
                div()
                    .flex_none()
                    .p(px(8.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(self.render_pin(
                        "pin-keys",
                        "Ajustes clave",
                        Some(self.index.keys.len()),
                        View::Keys,
                        t,
                        cx,
                    ))
                    .child(self.render_pin(
                        "pin-changes",
                        "Cambios pendientes",
                        Some(self.changed.len()),
                        View::Changes,
                        t,
                        cx,
                    ))
                    .child(self.render_pin(
                        "pin-firmware",
                        "Firmware e Intel ME",
                        None,
                        View::Firmware,
                        t,
                        cx,
                    )),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(
                        uniform_list(
                            "forms",
                            rows,
                            cx.processor(move |this, range: Range<usize>, _, cx| {
                                range
                                    .map(|i| this.render_side_row(this.side_rows[i], &theme, cx))
                                    .collect::<Vec<_>>()
                            }),
                        )
                        .size_full()
                        .px(px(8.))
                        .py(px(4.))
                        .track_scroll(self.side_scroll.clone()),
                    )
                    .children(list_thumb(&self.side_scroll, rows, SIDE_ROW_HEIGHT, t)),
            )
    }

    fn render_row(&self, i: usize, layout: Layout, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let s = self.setting(i);
        let changed = self.is_changed(i);
        let selected = self.selected == Some(i);
        let hover = t.surface;
        // Fuera de su formulario, cada ajuste indica de cuál procede.
        let detail: SharedString = if !matches!(self.view, View::Form(_)) || !self.search.is_empty()
        {
            s.form.clone().into()
        } else if s.help.is_empty() {
            format!("{} 0x{:X}", s.var, s.offset).into()
        } else {
            s.help.replace(['\n', '\r'], " ").into()
        };
        div()
            .id(eid!("row-{i}"))
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .pl(px(28.))
            .pr(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .border_b_1()
            .border_color(t.border)
            .cursor_pointer()
            .when(selected, |d| d.bg(t.accent_soft))
            .when(!selected, |d| d.hover(move |d| d.bg(hover)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.select(i, cx);
                this.focus(window);
            }))
            .when(changed, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(12.))
                        .top(px(ROW_HEIGHT / 2. - 4.))
                        .size(px(8.))
                        .rounded(px(4.))
                        .bg(t.warning),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .w_full()
                            .map(one_line)
                            .font_weight(FontWeight::MEDIUM)
                            .child(display_name(&s)),
                    )
                    .child(
                        div()
                            .w_full()
                            .map(one_line)
                            .text_size(px(12.))
                            .text_color(t.text_faint)
                            .child(detail),
                    ),
            )
            .when(layout.factory_column, |d| {
                d.child(
                    div()
                        .flex_none()
                        .w(px(124.))
                        .map(one_line)
                        .text_color(t.text_faint)
                        .child(factory_value(&s).map_or("Sin dato".into(), |v| value_label(&s, v))),
                )
            })
            .child(
                div()
                    .flex_none()
                    .w(px(156.))
                    .child(self.render_value(i, &s, changed, t, cx)),
            )
            .into_any_element()
    }

    fn render_value(
        &self,
        i: usize,
        s: &Setting,
        changed: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let color = if changed { t.warning } else { t.text };
        let Some(state) = self.var_state(&s.var) else {
            return div()
                .map(one_line)
                .text_color(t.danger)
                .child("No disponible")
                .into_any_element();
        };
        let value = short_value(s, &state.current);
        if !is_editable(s) {
            return div()
                .map(one_line)
                .text_color(t.text_muted)
                .child(value)
                .into_any_element();
        }
        let current = self.current_value(s);
        if let Some((off, on)) = switch_values(s)
            && (current == Some(off) || current == Some(on))
        {
            return div()
                .id(eid!("switch-{i}"))
                .h(px(ROW_HEIGHT - 2.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_color(color)
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.toggle_switch(i, cx);
                    this.focus(window);
                }))
                .child(switch(current == Some(on), changed, t))
                .child(value)
                .into_any_element();
        }
        div()
            .h(px(32.))
            .w_full()
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(6.))
            .border_1()
            .border_color(t.border)
            .text_color(color)
            .child(div().flex_1().min_w(px(0.)).map(one_line).child(value))
            .child(icon("chevron-right.svg", 12., t.text_faint))
            .into_any_element()
    }

    fn render_list(&self, layout: Layout, t: &Theme, cx: &mut Context<Self>) -> Div {
        let theme = *t;
        let rows = self.visible.len();
        let title: SharedString = if !self.search.is_empty() {
            "Resultados".into()
        } else {
            match self.view {
                View::Keys => "Ajustes clave".into(),
                View::Changes => "Cambios pendientes".into(),
                View::Firmware => "Firmware e Intel ME".into(),
                View::Form(f) => self.index.forms[f].name.clone().into(),
            }
        };
        let column = |label: &'static str, width: f32| {
            div().flex_none().w(px(width)).child(label)
        };
        let filter = self.only_modified;
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .px(px(16.))
                    .py(px(9.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .items_baseline()
                            .gap(px(12.))
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .map(one_line)
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(div().flex_none().text_color(t.text_faint).child(
                                if rows == 1 {
                                    "1 ajuste".to_string()
                                } else {
                                    format!("{rows} ajustes")
                                },
                            )),
                    )
                    .child(
                        outline_button("only-modified", "Solo distintos de fábrica", t)
                            .h(px(32.))
                            .when(filter, |d| d.bg(t.accent_soft).border_color(t.accent))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.toggle_only_modified(cx)
                            })),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .pl(px(28.))
                    .pr(px(16.))
                    .pb(px(6.))
                    .flex()
                    .gap(px(12.))
                    .border_b_1()
                    .border_color(t.border)
                    .text_size(px(12.))
                    .text_color(t.text_faint)
                    .child(div().flex_1().child("Ajuste"))
                    .when(layout.factory_column, |d| d.child(column("De fábrica", 124.)))
                    .child(column("Valor", 156.)),
            )
            .child(if rows == 0 {
                div()
                    .px(px(28.))
                    .py(px(32.))
                    .text_color(t.text_muted)
                    .child(if !self.search.is_empty() || filter {
                        "Ningún ajuste coincide con el filtro."
                    } else {
                        "No tienes cambios pendientes."
                    })
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(
                        uniform_list(
                            "settings",
                            rows,
                            cx.processor(move |this, range: Range<usize>, _, cx| {
                                range
                                    .map(|row| this.render_row(this.visible[row], layout, &theme, cx))
                                    .collect::<Vec<_>>()
                            }),
                        )
                        .size_full()
                        .track_scroll(self.list_scroll.clone()),
                    )
                    .children(list_thumb(&self.list_scroll, rows, ROW_HEIGHT, t))
                    .into_any_element()
            })
    }

    fn render_detail(&self, layout: Layout, window: &Window, t: &Theme, cx: &mut Context<Self>) -> Div {
        let panel = div()
            .relative()
            .flex_none()
            .w(px(layout.detail))
            .h_full()
            .bg(t.surface)
            .border_l_1()
            .border_color(t.border);
        let Some(i) = self.selected else {
            return panel.p(px(16.)).child(
                div()
                    .text_color(t.text_muted)
                    .child("Elige un ajuste para ver su ayuda y sus opciones."),
            );
        };
        let s = self.setting(i);
        let changed = self.is_changed(i);
        let fact = |label: &'static str, value: SharedString| {
            div()
                .flex()
                .gap(px(8.))
                .child(div().flex_none().w(px(92.)).text_color(t.text_faint).child(label))
                .child(div().flex_1().min_w(px(0.)).child(value))
        };
        let original = self
            .var_state(&s.var)
            .map_or("No disponible".into(), |v| short_value(&s, &v.original));
        let current = self
            .var_state(&s.var)
            .map_or(String::new(), |v| short_value(&s, &v.current));
        let factory = factory_value(&s).map_or("Sin dato".into(), |v| value_label(&s, v));
        let risk = self
            .current_slice(&s)
            .filter(|_| changed)
            .and_then(|raw| high_risk_reason(&s, raw));

        let body = div()
            .id("detail")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.detail_scroll)
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(display_name(&s)),
                    )
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(12.))
                            .text_color(t.text_faint)
                            .child(format!(
                                "{} 0x{:X}, {} {}",
                                s.var,
                                s.offset,
                                s.width,
                                if s.width == 1 { "byte" } else { "bytes" }
                            )),
                    ),
            )
            .child(div().text_color(t.text_muted).child(if s.help.is_empty() {
                SharedString::from("HP no incluye ayuda para este ajuste.")
            } else {
                s.help.clone().into()
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(fact("En NVRAM", original.into()))
                    .child(fact("De fábrica", factory.into()))
                    .child(fact("Recomendado", recommended_setting(&s).into())),
            )
            // Siempre ocupa lo mismo: si apareciera al cambiar un valor, movería
            // las opciones justo debajo del cursor.
            .child(
                div()
                    .flex_none()
                    .h(px(42.))
                    .pl(px(12.))
                    .pr(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .rounded(px(8.))
                    .border_1()
                    .map(|d| {
                        if changed {
                            d.bg(t.warning_bg)
                                .border_color(t.warning_bg)
                                .text_color(t.warning)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .map(one_line)
                                        .child(format!("Nuevo: {current}")),
                                )
                                .child(
                                    quiet_button("undo", "Deshacer", t)
                                        .text_color(t.warning)
                                        .on_click(cx.listener(
                                            move |this, _: &ClickEvent, _, cx| {
                                                this.undo_setting(i, cx)
                                            },
                                        )),
                                )
                        } else {
                            d.border_color(t.border)
                                .text_color(t.text_faint)
                                .child("Sin cambios")
                        }
                    }),
            )
            .child(if self.var_state(&s.var).is_none() || !is_editable(&s) {
                div()
                    .text_color(t.text_muted)
                    .child("Este ajuste es de solo lectura.")
                    .into_any_element()
            } else if matches!(s.kind.as_str(), "Numeric" | "String") {
                self.render_editor(i, &s, window, t, cx)
            } else {
                self.render_options(i, &s, layout, t, cx)
            })
            .when_some(risk, |d, reason| {
                d.child(div().text_color(t.danger).child(reason))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .pt(px(14.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(fact("Formulario", s.forms.replace(" | ", ", ").into()))
                    .child(fact("Variable", var_description(&s.var).into())),
            );

        let content =
            f32::from(self.detail_scroll.bounds().size.height + self.detail_scroll.max_offset().height);
        panel
            .child(body)
            .children(scroll_thumb(&self.detail_scroll, content, t))
    }

    fn render_editor(
        &self,
        i: usize,
        s: &Setting,
        window: &Window,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let numeric = s.kind == "Numeric";
        let watts = is_milliwatts(s);
        let limits = if numeric {
            match (s.min, s.max) {
                (Some(min), Some(max)) if watts => {
                    format!("En milivatios, entre {min} y {max}. 1 W = 1000.")
                }
                (Some(min), Some(max)) => format!("Entre {min} y {max}. También admite 0x."),
                _ => "Número decimal o 0x.".to_string(),
            }
        } else {
            format!("Hasta {} caracteres.", s.max_chars.unwrap_or(s.width / 2))
        };
        let steps = numeric.then(|| {
            let (small, large) = button_steps(s);
            let unit = if watts { " W" } else { "" };
            div().flex().gap(px(4.)).children([-large, -small, small, large].map(|step: i64| {
                let shown = if watts { step / 1000 } else { step };
                let label = format!("{shown:+}{unit}").replace('-', "−");
                outline_button(eid!("step-{step}"), label, t)
                    .flex_1()
                    .justify_center()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.adjust_numeric(i, step, cx)
                    }))
            }))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h(px(34.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(8.))
                            .bg(t.bg)
                            .border_1()
                            .border_color(if self.editing(window, cx) {
                                t.accent
                            } else {
                                t.border
                            })
                            .child(self.edit_input.clone()),
                    )
                    .child(primary_button("apply-edit", "Cambiar", true, t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.apply_edit_input(cx)),
                    )),
            )
            .children(steps)
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(t.text_faint)
                    .child(limits),
            )
            .into_any_element()
    }

    fn render_options(
        &self,
        i: usize,
        s: &Rc<Setting>,
        layout: Layout,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let current = self.current_value(s);
        // CheckBox no trae opciones en el catálogo.
        let mut options: Vec<(String, u64)> = if s.options.is_empty() {
            vec![("Disabled".into(), 0), ("Enabled".into(), 1)]
        } else {
            s.options.iter().map(|(text, v, _)| (text.clone(), *v)).collect()
        };
        if is_dvmt_prealloc(s) {
            options.sort_by_key(|(_, v)| (gms_prealloc_mib(*v).unwrap_or(u32::MAX), *v));
        }
        let chips = options.len() > 8 && options.iter().all(|(text, _)| text.chars().count() < 10);
        let width = if chips {
            // Cuatro columnas; 33 = márgenes y borde del panel, 12 = separaciones.
            px(((layout.detail - 33. - 12.) / 4.).floor())
        } else {
            px(layout.detail - 33.)
        };
        let (hidden, listed): (Vec<_>, Vec<_>) =
            options.into_iter().partition(|(_, v)| option_is_extended(s, *v));
        let factory = factory_value(s);

        let section = |title: &'static str, items: Vec<(String, u64)>, cx: &mut Context<Self>| {
            let mut grid = div().flex().flex_wrap().gap(px(4.));
            for (text, value) in items {
                let on = current == Some(value);
                let hover = t.raised;
                grid = grid.child(
                    div()
                        .id(eid!("option-{value}"))
                        .w(width)
                        .min_h(px(if chips { 30. } else { 36. }))
                        .px(px(if chips { 2. } else { 10. }))
                        .py(px(4.))
                        .flex()
                        .items_center()
                        .map(|d| {
                            if chips {
                                d.justify_center()
                            } else {
                                d.justify_between().gap(px(8.))
                            }
                        })
                        .rounded(px(6.))
                        .border_1()
                        .cursor_pointer()
                        .when(on, |d| {
                            d.bg(t.accent)
                                .border_color(t.accent)
                                .text_color(t.on_accent)
                                .font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(!on, |d| {
                            d.border_color(t.border).hover(move |d| d.bg(hover))
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_unsigned(i, value, cx)
                        }))
                        .child(if chips {
                            text.replace(['(', ')'], "")
                        } else {
                            text
                        })
                        .when(!chips && !on && factory == Some(value), |d| {
                            d.child(
                                div()
                                    .flex_none()
                                    .text_size(px(12.))
                                    .text_color(t.text_faint)
                                    .child("de fábrica"),
                            )
                        }),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(t.text_faint)
                        .child(title),
                )
                .child(grid)
        };

        let note = if is_dvmt_prealloc(s) {
            "Tiger Lake admite estos tamaños, pero HP no los lista. Reservan RAM fija; por encima de 512M el equipo puede no arrancar. Si pasa, vuelve a 128M o 160M."
        } else if is_aperture_size(s) {
            "HP no lista este tamaño. Exige CSM desactivado y MMIO por encima de 4 GB."
        } else {
            ""
        };
        let menu = section(
            if hidden.is_empty() { "Opciones" } else { "Menú de HP" },
            listed,
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(menu)
            .when(!hidden.is_empty(), |d| {
                d.child(section("Ocultas en el menú de HP", hidden, cx))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(t.text_muted)
                            .child(note),
                    )
            })
            .into_any_element()
    }

    fn render_firmware_page(&self, t: &Theme) -> Div {
        let f = &self.firmware;
        let row = |label: &str, value: String, color: Rgba| {
            div()
                .flex()
                .justify_between()
                .gap(px(16.))
                .py(px(8.))
                .border_b_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex_none()
                        .text_color(t.text_muted)
                        .child(label.to_string()),
                )
                .child(div().min_w(px(0.)).text_color(color).child(value))
        };
        let heading = |text: &'static str| {
            div()
                .pt(px(16.))
                .pb(px(4.))
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        let or_dash = |text: &str| {
            if text.is_empty() {
                "—".to_string()
            } else {
                text.replace('\n', " / ")
            }
        };
        let amt = if f.amt_manageability == Some(0) {
            t.text
        } else {
            t.warning
        };
        // Sin la imagen no se ha buscado el módulo: no es lo mismo que no tenerlo.
        let searched = self.image.is_some();
        let module = match (f.absolute_present, searched) {
            (true, _) => "Presente",
            (false, true) => "No encontrado",
            (false, false) => "Sin comprobar (falta 08819.bin)",
        };

        let mut page = div()
            .id("firmware-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.firmware_scroll)
            .px(px(28.))
            .pb(px(28.))
            .flex()
            .flex_col()
            .child(heading("Intel Management Engine y AMT"))
            .child(row(
                "Intel ME",
                if f.me_present { "Presente" } else { "No detectado" }.into(),
                if f.me_present { t.success } else { t.danger },
            ))
            .child(row(
                "Versión de firmware",
                or_dash(f.me_version.as_deref().unwrap_or("")),
                t.text,
            ))
            .child(row(
                "Estado del dispositivo",
                or_dash(f.me_state.as_deref().unwrap_or("")),
                t.text,
            ))
            .child(row("Manageability Features State", f.amt_manageability_text(), amt))
            .child(row("AMT BIOS Features", f.amt_bios_text(), amt))
            .child(heading("Absolute / Computrace"))
            .child(row(
                "Módulo en la BIOS",
                module.into(),
                if f.absolute_present { t.warning } else { t.text },
            ));
        if searched {
            page = page
                .child(row(
                    "Versión detectada",
                    or_dash(f.absolute_version.as_deref().unwrap_or("")),
                    t.text,
                ))
                .child(row(
                    "Firmado por",
                    if f.absolute_signed_by_absolute {
                        "Absolute Software Corp."
                    } else {
                        "No detectado"
                    }
                    .into(),
                    t.text,
                ));
        }
        page = page.child(row(
            "Estado de activación",
            f.absolute_state_text().to_string(),
            if f.absolute_attr.is_some() { t.warning } else { t.text },
        ));
        if let Some(attr) = &f.absolute_attr {
            page = page
                .child(row(
                    "Atributo HP",
                    format!("{} ({})", attr.display_name, attr.name),
                    t.text,
                ))
                .child(row("Valor actual", or_dash(&attr.current), t.text))
                .child(row("Valores posibles", or_dash(&attr.possible), t.text));
        }
        page = page.child(
            notice(
                "El módulo Absolute/Computrace puede estar presente pero inactivo. No se edita desde aquí: compruébalo en BIOS Setup → Security → Absolute Persistence Module o con HP BCU en Windows. Deshabilitarlo permanentemente es irreversible.",
                t,
            )
            .mt(px(16.)),
        );
        if !f.hp_attributes.is_empty() {
            page = page.child(heading("Atributos expuestos por hp-bioscfg"));
            for attr in &f.hp_attributes {
                page = page.child(row(
                    &attr.display_name,
                    format!(
                        "{}, actual: {}, posibles: {}",
                        attr.kind,
                        or_dash(&attr.current),
                        or_dash(&attr.possible)
                    ),
                    t.text,
                ));
            }
        }
        div().flex_1().min_w(px(0.)).h_full().child(page)
    }

    fn render_review(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let list = self.changed.iter().map(|&i| {
            let s = self.setting(i);
            let state = self.var_state(&s.var);
            let value = |data: Option<&Vec<u8>>| data.map_or("—".into(), |d| short_value(&s, d));
            div()
                .min_h(px(54.))
                .flex()
                .items_center()
                .gap(px(12.))
                .border_t_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(display_name(&s)))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(6.))
                                .text_color(t.text_muted)
                                .child(value(state.map(|v| &v.original)))
                                .child("→")
                                .child(
                                    div()
                                        .text_color(t.warning)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(value(state.map(|v| &v.current))),
                                ),
                        ),
                )
                .child(quiet_button(eid!("remove-{i}"), "Quitar", t).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.undo_setting(i, cx)),
                ))
        });
        let list = div()
            .id("review-list")
            .flex_1()
            .min_h(px(54.))
            .overflow_y_scroll()
            .children(list.collect::<Vec<_>>());

        let risks = self.collect_risk_warnings();
        let risky = !risks.is_empty();
        let image_ready = self.image.is_some();
        let danger = t.danger;
        let (bg, scrim_text) = (t.danger, t.bg);
        dialog(600., t)
            .child(dialog_title("Revisar cambios"))
            .child(list)
            .when(risky, |d| {
                d.child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .text_color(danger)
                        .children(risks),
                )
            })
            .children(uefi_install::EXTRA_WARNING.map(|text| notice(text, t)))
            .when(!image_ready, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(px(12.))
                        .text_color(t.text_faint)
                        .child(format!(
                            "No se puede guardar como imagen: {}.",
                            self.image_error.clone().unwrap_or_default()
                        )),
                )
            })
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(quiet_button("discard", "Descartar todo", t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.discard_changes(cx)),
                    ))
                    .when(image_ready, |d| {
                        d.child(quiet_button("save-image", "Guardar como imagen", t).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_modal(cx);
                                this.execute_save_image(cx);
                            }),
                        ))
                    })
                    .child(div().flex_1())
                    .child(outline_button("cancel", "Cancelar", t).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.close_modal(cx)),
                    ))
                    .child(
                        primary_button("apply", "Aplicar al reiniciar", true, t)
                            .when(risky, |d| {
                                d.bg(bg)
                                    .text_color(scrim_text)
                                    .hover(move |d| d.bg(bg).opacity(0.9))
                            })
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_modal(cx);
                                this.execute_uefi_apply(cx);
                            })),
                    ),
            )
    }

    fn render_modal(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let close = |label: &'static str, cx: &mut Context<Self>| {
            primary_button("modal-close", label, true, t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_modal(cx)))
        };
        let content = match self.modal.as_ref()? {
            Modal::Review => self.render_review(t, cx),
            Modal::Info { title, message } => dialog(560., t)
                .child(dialog_title(title.clone()))
                .child(div().text_color(t.text_muted).child(message.clone()))
                .child(div().flex().justify_end().child(close("Entendido", cx))),
            Modal::Log { content } => dialog(620., t)
                .child(dialog_title("Log del helper UEFI"))
                .child(
                    div()
                        .id("log")
                        .flex_1()
                        .min_h(px(60.))
                        .max_h(px(360.))
                        .overflow_y_scroll()
                        .track_scroll(&self.log_scroll)
                        .p(px(12.))
                        .rounded(px(8.))
                        .bg(t.bg)
                        .children(content.lines().map(|line| {
                            div()
                                .min_h(px(18.))
                                .text_color(if line.starts_with("OK ") {
                                    t.success
                                } else if line.starts_with("ERR") {
                                    t.danger
                                } else {
                                    t.text_muted
                                })
                                .child(line.to_string())
                        })),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .justify_end()
                        .gap(px(8.))
                        .child(outline_button("log-reload", "Volver a leer", t).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.show_uefi_log(cx)),
                        ))
                        .child(close("Cerrar", cx)),
                ),
        };
        Some(
            div()
                .id("backdrop")
                .occlude()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .p(px(24.))
                .pt(px(72.))
                .flex()
                .items_start()
                .justify_center()
                .bg(t.scrim)
                .child(content)
                .into_any_element(),
        )
    }

    fn render_fatal(&self, reason: &SharedString, t: &Theme) -> Div {
        div()
            .size_full()
            .p(px(32.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .bg(t.bg)
            .text_color(t.text)
            .text_size(px(13.))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.danger)
                    .child("Equipo no compatible"),
            )
            .child(div().max_w(px(640.)).child(reason.clone()))
            .child(div().text_color(t.text_muted).child(format!(
                "Detectado: {}, placa {}, BIOS {} ({}), revisión {}",
                self.machine.product,
                self.machine.board,
                self.machine.bios,
                self.machine.bios_date,
                self.machine.board_version
            )))
            .child(
                div()
                    .text_color(t.text_faint)
                    .child("Este programa solo funciona en el HP 240 G8 con placa 8819 y BIOS F.30."),
            )
    }
}

impl Render for EditorApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::from_appearance(window.appearance());
        if let Some(reason) = &self.fatal {
            return self.render_fatal(reason, &t).into_any_element();
        }
        let layout = Layout::for_width(window.viewport_size().width);
        if self.list_scroll.0.borrow().base_handle.bounds().size.height <= px(0.)
            && !self.visible.is_empty()
        {
            // La primera vez aún no se conoce el alto de la lista.
            window.request_animation_frame();
        }
        let firmware = self.view == View::Firmware && self.search.is_empty();

        div()
            .relative()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_close_modal))
            .on_action(cx.listener(Self::on_confirm_modal))
            .on_action(cx.listener(Self::on_focus_search))
            .on_action(cx.listener(Self::on_select_previous))
            .on_action(cx.listener(Self::on_select_next))
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.text)
            .text_size(px(13.))
            .line_height(relative(1.4))
            .child(self.render_header(layout, window, &t, cx))
            .when(self.pending != Pending::None, |d| {
                let unconfirmed = self.pending == Pending::Unconfirmed;
                let button = |id: &'static str, label: &'static str| {
                    quiet_button(id, label, &t).text_color(t.warning)
                };
                d.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .pl(px(16.))
                        .pr(px(12.))
                        .py(px(4.))
                        .bg(t.warning_bg)
                        .text_color(t.warning)
                        .child(div().flex_1().min_w(px(0.)).child(if unconfirmed {
                            "No consta que los cambios programados se hayan aplicado. Consulta el log."
                        } else {
                            "Hay cambios programados para el próximo arranque."
                        }))
                        .when(unconfirmed, |d| {
                            d.child(button("pending-log", "Ver log").on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| this.show_uefi_log(cx)),
                            ))
                        })
                        .child(button("cancel-pending", "Cancelar cambios").on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_uefi(cx)),
                        )),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .child(self.render_sidebar(layout, &t, cx))
                    .map(|d| {
                        if firmware {
                            d.child(self.render_firmware_page(&t))
                        } else {
                            d.child(self.render_list(layout, &t, cx))
                                .child(self.render_detail(layout, window, &t, cx))
                        }
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(16.))
                    .py(px(6.))
                    .flex()
                    .justify_between()
                    .gap(px(16.))
                    .bg(t.surface)
                    .border_t_1()
                    .border_color(t.border)
                    .text_size(px(12.))
                    .text_color(t.text_faint)
                    .child(div().flex_1().min_w(px(0.)).map(one_line).child(self.status.clone()))
                    .child(
                        div()
                            .flex_none()
                            .child(format!("{} variables", self.vars.len())),
                    ),
            )
            .children(self.render_modal(&t, cx))
            .into_any_element()
    }
}
