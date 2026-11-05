//! Tauri builder, plugins and setup. See docs/02-arquitectura.md sections 2 and 3.1.

pub mod auth;
pub mod clock;
pub mod commands;
pub mod config;
pub mod db;
pub mod eds;
pub mod error;
pub mod google;
pub mod recurrence;
pub mod reminders;
pub mod sync;
pub mod tray;
pub mod webhook;

use tauri::Manager;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Log to `logs/app.log` with daily rotation and 7 files kept (docs/02 section 9).
/// Returns the guard that flushes the non-blocking writer; it must live as long as the app.
fn init_logging() -> Option<tracing_appender::non_blocking::WorkerGuard> {
    let dir = config::logs_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("cannot create log dir {}: {e}", dir.display());
        return None;
    }
    let appender = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("app")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&dir)
        .ok()?;
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_env("UGC_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let file_layer = fmt::layer()
        .with_ansi(false)
        .with_target(true)
        .with_writer(writer);
    let stderr_layer = if cfg!(debug_assertions) {
        Some(fmt::layer().with_writer(std::io::stderr))
    } else {
        None
    };
    tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(stderr_layer)
        .init();
    Some(guard)
}

/// `--background` starts in the tray with no window, for a login startup entry (docs/06 section 3).
fn starts_in_background(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--background")
}

pub fn show_main_window(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// On Wayland, tao wraps the header bar in an event box placed above its children. After the
/// window is hidden and shown again, clicks land on that box and the close button stops
/// responding. Putting the box below its children lets the title buttons receive them
/// (docs/99, 2026-10-07). On X11 there is no such title bar and this does nothing.
#[cfg(target_os = "linux")]
fn fix_wayland_titlebar(app: &tauri::App) {
    use gtk::prelude::*;
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(gtk_window) = window.gtk_window() else {
        return;
    };
    if let Some(event_box) = gtk_window
        .titlebar()
        .and_then(|t| t.downcast::<gtk::EventBox>().ok())
    {
        event_box.set_above_child(false);
        tracing::info!("wayland title bar: event box moved below its buttons");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _log_guard = init_logging();
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "app started");

    let app = tauri::Builder::default()
        // Must be the first plugin (docs/06 section 3).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if starts_in_background(&args) {
                return;
            }
            tracing::info!("second instance launched; showing existing window");
            show_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(commands::handler())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            fix_wayland_titlebar(app);
            // The window starts hidden (tauri.conf.json), so a background start never flashes it.
            if !starts_in_background(&std::env::args().collect::<Vec<_>>()) {
                show_main_window(app.handle());
            }
            db::init(&config::db_path())?;
            match auth::oauth::init() {
                Ok(_) => tracing::info!("oauth configured"),
                Err(e) => {
                    tracing::warn!(error = %e, "Google sign-in unavailable until oauth.json exists")
                }
            }
            // Nothing below blocks window creation (docs/05 section 6, docs/02 section 3.1).
            let ticks = sync::start(app.handle().clone());
            let port = db::handle()
                .and_then(|h| {
                    h.call_blocking(|c| {
                        db::queries::settings::get_or(
                            c,
                            "webhook_port",
                            config::DEFAULT_WEBHOOK_PORT,
                        )
                    })
                })
                .unwrap_or(config::DEFAULT_WEBHOOK_PORT);
            if let Ok(h) = db::handle() {
                webhook::start(h, ticks, port);
            }
            reminders::start(app.handle().clone());
            clock::start(app.handle().clone());
            eds::start(app.handle().clone());
            match tray::build(app.handle()) {
                Ok(()) => tray::start(app.handle().clone()),
                Err(e) => tracing::warn!(error = %e, "tray unavailable"),
            }
            tracing::info!("setup complete");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                tracing::info!("close requested; hiding the window");
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!());
    let app = match app {
        Ok(app) => app,
        Err(e) => {
            tracing::error!(error = %e, "error while building the Tauri application");
            std::process::exit(1);
        }
    };
    app.run(|_app, event| {
        // Closing the last window must not exit; "Quit" from the tray calls `app.exit(0)`,
        // which arrives with `code: Some(0)` and must go through (docs/06 section 3).
        if let tauri::RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::starts_in_background;

    #[test]
    fn background_flag() {
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert!(starts_in_background(&args(&["app", "--background"])));
        assert!(!starts_in_background(&args(&["app"])));
    }
}
