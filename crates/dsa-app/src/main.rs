mod keymap;
mod shell;
#[allow(dead_code)]
mod state;
#[allow(dead_code)]
mod theme;
mod views;
#[allow(dead_code)]
mod viz;

use std::borrow::Cow;
use std::time::Duration;

use anyhow::{Context as _, Result};
use dsa_content::{load_curriculum, load_sheet_validated, paths};
use dsa_storage::migrations::default_db_path;
use dsa_storage::repo::Storage;
use gpui_kit::prelude::*;
use gpui_kit::{
    TitlebarOptions, WindowBounds, WindowOptions, px, size,
};

const FONT_BRICOLAGE: &[u8] =
    include_bytes!("../../../assets/fonts/BricolageGrotesque-Variable.ttf");
const FONT_PLEX: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Variable.ttf");
const FONT_PLEX_ITALIC: &[u8] =
    include_bytes!("../../../assets/fonts/IBMPlexSans-Italic-Variable.ttf");
const FONT_JETBRAINS: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Variable.ttf");
const FONT_JETBRAINS_ITALIC: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Italic-Variable.ttf");

fn bootstrap() -> Result<shell::BootData> {
    let paths = paths::resolve().context("resolving RustyLeet content paths")?;
    let curriculum = load_curriculum(&paths).context("loading curriculum")?;
    let sheet = load_sheet_validated(&paths).context("loading validated DSA sheet")?;
    let db_path = default_db_path().context("resolving RustyLeet progress database path")?;
    let storage = Storage::open(&db_path)
        .with_context(|| format!("opening progress database {}", db_path.display()))?;
    let prefs = shell::restore_prefs(&storage);
    Ok(shell::BootData {
        paths,
        curriculum,
        sheet,
        storage,
        prefs,
    })
}

fn main() {
    let smoke = std::env::args().skip(1).any(|arg| arg == "--smoke");
    let boot = match bootstrap() {
        Ok(boot) => boot,
        Err(err) => {
            eprintln!("RustyLeet failed to start: {err:#}");
            std::process::exit(1);
        }
    };
    launch(boot, smoke);
}

fn launch(boot: shell::BootData, smoke: bool) {
    let assets = shell::DiskAssets {
        paths: boot.paths.clone(),
    };
    gpui_kit::application().with_assets(assets).run(move |cx| {
        gpui_kit::init(cx);
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(FONT_BRICOLAGE),
            Cow::Borrowed(FONT_PLEX),
            Cow::Borrowed(FONT_PLEX_ITALIC),
            Cow::Borrowed(FONT_JETBRAINS),
            Cow::Borrowed(FONT_JETBRAINS_ITALIC),
        ];
        if let Err(err) = cx.text_system().add_fonts(fonts) {
            eprintln!("RustyLeet failed to load bundled fonts: {err:#}");
            std::process::exit(1);
        }
        cx.bind_keys(keymap::app_bindings());

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1280.), px(820.)), cx)),
            titlebar: Some(TitlebarOptions {
                title: Some("RustyLeet".into()),
                ..Default::default()
            }),
            app_id: Some("rustyleet".into()),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            let view = cx.new(move |cx| shell::RustyLeetApp::new(boot, cx));
            view.update(cx, |app, cx| app.observe_window(window, cx));
            view
        })
        .detach_and_log_err(cx);

        if smoke {
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                cx.update(|cx| {
                    println!("smoke ok");
                    cx.quit();
                });
            })
            .detach();
        }
    });
}
