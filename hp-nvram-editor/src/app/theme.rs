//! Colores de la interfaz; siguen el tema claro u oscuro del sistema.
use gpui::{Rgba, WindowAppearance, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Rgba,
    pub surface: Rgba,
    pub raised: Rgba,
    pub border: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_faint: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_soft: Rgba,
    pub on_accent: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub warning_bg: Rgba,
    pub danger: Rgba,
    pub scrim: Rgba,
    pub thumb: Rgba,
}

impl Theme {
    pub fn from_appearance(appearance: WindowAppearance) -> Self {
        if matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ) {
            Self {
                bg: rgb(0x101214),
                surface: rgb(0x16191C),
                raised: rgb(0x20252A),
                border: rgb(0x2A3036),
                text: rgb(0xE9ECEE),
                text_muted: rgb(0xA9B1B8),
                text_faint: rgb(0x8B949C),
                accent: rgb(0x4AA8EE),
                accent_hover: rgb(0x68B7F2),
                accent_soft: rgb(0x152A3B),
                on_accent: rgb(0x06131D),
                success: rgb(0x5BC98A),
                warning: rgb(0xEAB04F),
                warning_bg: rgb(0x2B2213),
                danger: rgb(0xFF8A7A),
                scrim: rgba(0x0000008C),
                thumb: rgba(0xFFFFFF38),
            }
        } else {
            Self {
                bg: rgb(0xFFFFFF),
                surface: rgb(0xF3F5F7),
                raised: rgb(0xE6EBEE),
                border: rgb(0xD6DDE2),
                text: rgb(0x14191D),
                text_muted: rgb(0x4A555D),
                text_faint: rgb(0x5F6A73),
                accent: rgb(0x0A69AD),
                accent_hover: rgb(0x085A95),
                accent_soft: rgb(0xDFEEFA),
                on_accent: rgb(0xFFFFFF),
                success: rgb(0x1A7F37),
                warning: rgb(0x855200),
                warning_bg: rgb(0xFFF1D6),
                danger: rgb(0xB3261E),
                scrim: rgba(0x0F172A66),
                thumb: rgba(0x00000038),
            }
        }
    }
}
