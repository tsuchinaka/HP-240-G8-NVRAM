mod app;
mod firmware;
mod image;
mod model;
mod text_input;
mod uefi_install;

use gpui::{
    App, AppContext, Application, AssetSource, Bounds, KeyBinding, SharedString, TitlebarOptions,
    WindowBounds, WindowOptions, px, size,
};
use std::borrow::Cow;
use std::path::Path;

struct EmbeddedAssets;

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match path {
            "hp-logo.svg" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/hp-logo.svg")))),
            "ami-logo.svg" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/ami-logo.svg")))),
            _ => Ok(None),
        }
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(vec!["hp-logo.svg".into(), "ami-logo.svg".into()])
    }
}
use text_input::{
    Backspace, Copy, Cut, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft,
    SelectRight, ShowCharacterPalette,
};
use app::{CloseModal, ConfirmModal, FocusSearch};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Modo helper: se ejecuta como root vía pkexec.
    if args.get(1).map(|s| s.as_str()) == Some("--firmware") {
        let cat = match model::Catalog::load() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(2);
            }
        };
        let image_path = std::env::var("HP_NVRAM_IMAGE")
            .unwrap_or_else(|_| "/home/tsu/Documents/HP/08819.bin".to_string());
        let image = image::BiosImage::open(&image_path, &cat.variables).ok();
        let me_setup = cat
            .var("MeSetup")
            .and_then(|m| model::read_live_var(m).ok());
        let me_storage = cat
            .var("MeSetupStorage")
            .and_then(|m| model::read_live_var(m).ok());
        let info = firmware::collect(
            image.as_ref(),
            me_setup.as_ref().map(|v| v.data.as_slice()),
            me_storage.as_ref().map(|v| v.data.as_slice()),
        );
        println!("Intel ME presente: {}", info.me_present);
        println!(
            "Intel ME versión: {}",
            info.me_version
                .as_deref()
                .unwrap_or("—")
                .replace('\n', " / ")
        );
        println!("Intel ME estado: {}", info.me_state.as_deref().unwrap_or("—"));
        println!("AMT Manageability: {}", info.amt_manageability_text());
        println!("AMT BIOS Features: {}", info.amt_bios_text());
        println!("Absolute/Computrace presente: {}", info.absolute_present);
        println!("Absolute versión: {}", info.absolute_version.as_deref().unwrap_or("—"));
        println!("Firmado por Absolute: {}", info.absolute_signed_by_absolute);
        println!("Estado Absolute: {}", info.absolute_state_text());
        for a in &info.hp_attributes {
            println!(
                "HP attr {} ({}) actual={} posibles={}",
                a.display_name, a.name, a.current, a.possible
            );
        }
        std::process::exit(0);
    }

    if args.get(1).map(|s| s.as_str()) == Some("--uefi-log") {
        match uefi_install::read_log() {
            Ok(s) => {
                print!("{}", s);
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(1);
            }
        }
    }

    if args.get(1).map(|s| s.as_str()) == Some("--cancel-uefi") {
        match uefi_install::cancel() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(1);
            }
        }
    }

    if args.get(1).map(|s| s.as_str()) == Some("--install-uefi") {
        if args.len() < 3 {
            eprintln!("Uso: hp-nvram-editor --install-uefi <parche.bin>");
            std::process::exit(2);
        }
        match uefi_install::install(Path::new(&args[2])) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(1);
            }
        }
    }

    if args.get(1).map(|s| s.as_str()) == Some("--apply") {
        if args.len() < 3 {
            eprintln!("Uso: hp-nvram-editor --apply <parche.json>");
            std::process::exit(2);
        }
        match model::apply_patch_file(Path::new(&args[2])) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(1);
            }
        }
    }

    if args.iter().any(|a| a == "--verify") {
        match model::Catalog::load() {
            Ok(cat) => {
                let machine = model::Machine::read();
                println!("Modelo detectado: {}", machine.product);
                println!("Placa: {} (rev {})", machine.board, machine.board_version);
                println!("BIOS: {} ({})", machine.bios, machine.bios_date);
                match machine.validate(&cat) {
                    Ok(()) => {
                        println!(
                            "OK: compatible con {} / {} / BIOS {}",
                            cat.model, cat.board, cat.bios
                        );
                        println!(
                            "Catálogo: {} variables, {} ajustes",
                            cat.variables.len(),
                            cat.settings.len()
                        );
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("ERROR: {}", e);
                        std::process::exit(2);
                    }
                }
            }
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(2);
            }
        }
    }

    Application::new().with_assets(EmbeddedAssets).run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, None),
            KeyBinding::new("delete", Delete, None),
            KeyBinding::new("left", Left, None),
            KeyBinding::new("right", Right, None),
            KeyBinding::new("shift-left", SelectLeft, None),
            KeyBinding::new("shift-right", SelectRight, None),
            KeyBinding::new("ctrl-a", SelectAll, None),
            KeyBinding::new("ctrl-v", Paste, None),
            KeyBinding::new("ctrl-c", Copy, None),
            KeyBinding::new("ctrl-x", Cut, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("end", End, None),
            KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
            KeyBinding::new("escape", CloseModal, None),
            KeyBinding::new("enter", ConfirmModal, None),
            KeyBinding::new("ctrl-f", FocusSearch, None),
        ]);

        let bounds = Bounds::centered(None, size(px(1200.0), px(700.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("HP 240 G8 · NVRAM Editor (BIOS F.30)".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(900.0), px(560.0))),
                app_id: Some("hp-nvram-editor".into()),
                ..Default::default()
            },
            |_, cx| cx.new(app::EditorApp::new),
        )
        .unwrap();
        cx.activate(true);
    });
}
