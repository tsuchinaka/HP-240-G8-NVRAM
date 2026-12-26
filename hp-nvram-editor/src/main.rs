mod app;
mod firmware;
mod image;
mod index;
#[cfg(target_os = "macos")]
mod macos;
mod model;
mod text_input;
#[cfg_attr(target_os = "macos", path = "uefi_install_macos.rs")]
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
            "search.svg" => Ok(Some(Cow::Borrowed(include_bytes!("../assets/search.svg")))),
            "chevron-right.svg" => {
                Ok(Some(Cow::Borrowed(include_bytes!("../assets/chevron-right.svg"))))
            }
            "chevron-down.svg" => {
                Ok(Some(Cow::Borrowed(include_bytes!("../assets/chevron-down.svg"))))
            }
            _ => Ok(None),
        }
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok([
            "hp-logo.svg",
            "ami-logo.svg",
            "search.svg",
            "chevron-right.svg",
            "chevron-down.svg",
        ]
        .map(SharedString::from)
        .to_vec())
    }
}
use text_input::{
    Backspace, Copy, Cut, Delete, End, Home, Left, Paste, Right, SelectAll, SelectLeft,
    SelectRight, ShowCharacterPalette,
};
use app::{CloseModal, ConfirmModal, FocusSearch, SelectNext, SelectPrevious};

#[cfg(target_os = "macos")]
gpui::actions!(hp_nvram_editor, [Quit]);

/// gpui 0.2.2 supone una pantalla 2x mientras la ventana aún no tiene pantalla.
/// En una 1x el contenido puede quedar a la mitad de tamaño hasta que la ventana
/// cambia de medidas, así que se cambia en un píxel nada más abrirla.
#[cfg(target_os = "macos")]
fn fix_initial_scale(window: gpui::AnyWindowHandle, cx: &mut App) {
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(std::time::Duration::from_millis(100))
            .await;
        let _ = cx.update_window(window, |_, window, _| {
            let current = window.viewport_size();
            window.resize(size(current.width, current.height - px(1.0)));
        });
    })
    .detach();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Modo helper: se ejecuta como root vía pkexec u osascript.
    if args.get(1).map(|s| s.as_str()) == Some("--firmware") {
        let cat = match model::Catalog::load() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("ERROR: {:#}", e);
                std::process::exit(2);
            }
        };
        let image_path = image::default_image_path();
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
                println!(
                    "Modelo detectado: {}",
                    if machine.product.is_empty() {
                        "no disponible"
                    } else {
                        &machine.product
                    }
                );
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
            KeyBinding::new("secondary-a", SelectAll, None),
            KeyBinding::new("secondary-v", Paste, None),
            KeyBinding::new("secondary-c", Copy, None),
            KeyBinding::new("secondary-x", Cut, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("end", End, None),
            KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
            #[cfg(target_os = "macos")]
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("escape", CloseModal, None),
            KeyBinding::new("enter", ConfirmModal, None),
            KeyBinding::new("secondary-f", FocusSearch, None),
            KeyBinding::new("up", SelectPrevious, None),
            KeyBinding::new("down", SelectNext, None),
        ]);

        // macOS mantiene viva la app al cerrar la ventana y necesita un menú.
        #[cfg(target_os = "macos")]
        {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.set_menus(vec![gpui::Menu {
                name: "HP NVRAM Editor".into(),
                items: vec![gpui::MenuItem::action("Salir", Quit)],
            }]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
        }

        // Deja sitio para la barra de menús, el título y el Dock.
        let mut window_size = size(px(1280.0), px(800.0));
        if let Some(display) = cx.primary_display() {
            let screen = display.bounds().size;
            window_size.width = window_size.width.min(screen.width - px(40.0)).max(px(900.0));
            window_size.height = window_size.height.min(screen.height - px(130.0)).max(px(560.0));
        }
        let bounds = Bounds::centered(None, window_size, cx);
        let _window = cx.open_window(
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
            |window, cx| {
                let editor = cx.new(app::EditorApp::new);
                editor.read(cx).focus(window);
                editor
            },
        )
        .unwrap();
        #[cfg(target_os = "macos")]
        fix_initial_scale(_window.into(), cx);
        cx.activate(true);
    });
}
