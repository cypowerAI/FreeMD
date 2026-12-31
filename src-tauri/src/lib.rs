//! FreeMD Tauri backend — entry point, state and window event wiring.

mod commands;
mod log;

use commands::{SettingsState};
use log::LogState;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

const MD_EXTENSIONS: [&str; 6] = ["md", "markdown", "mdown", "mkd", "mdx", "txt"];

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(SettingsState::default())
        .setup(|app| {
            let log_dir = app
                .path()
                .app_log_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            app.manage(LogState::new(log_dir));

            // 启动命令行里带的文档，由渲染进程就绪后通过 take_open_path 领取。
            let pending = std::env::args().skip(1).find(|arg| {
                PathBuf::from(arg)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| MD_EXTENSIONS.contains(&e.to_lowercase().as_str()))
                    .unwrap_or(false)
            });
            if let (Some(pending), Some(state)) = (pending, app.try_state::<SettingsState>()) {
                if let Ok(mut guard) = state.pending_open_path.lock() {
                    *guard = Some(pending);
                }
            }

            if let Some(main) = app.get_webview_window("main") {
                let main_clone = main.clone();
                let app_handle = app.handle().clone();
                // Tauri v2 不提供 Maximized/Unmaximized 事件，Resize 时轮询窗口状态并去重转发。
                let was_max = Arc::new(Mutex::new(None::<bool>));
                let was_max_clone = was_max.clone();
                main.on_window_event(move |event| {
                    match event {
                        tauri::WindowEvent::CloseRequested { api, .. } => {
                            // 前端确认退出后置 force_close，本次放行；否则拦截并交渲染进程确认。
                            let forced = app_handle
                                .try_state::<SettingsState>()
                                .map(|s| s.force_close.lock().map(|g| *g).unwrap_or(false))
                                .unwrap_or(false);
                            commands::log_backend(&app_handle, &format!("close-requested forced={forced}"));
                            if forced {
                                return;
                            }
                            api.prevent_close();
                            let _ = main_clone.emit("request-close", ());
                        }
                        tauri::WindowEvent::Resized(_) => {
                            if let Ok(max) = main_clone.is_maximized() {
                                if let Ok(mut prev) = was_max_clone.lock() {
                                    if *prev != Some(max) {
                                        *prev = Some(max);
                                        let _ = main_clone
                                            .emit("window:maximized-changed", max);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::welcome,
            commands::take_open_path,
            commands::write_log,
            commands::settings_get,
            commands::settings_set,
            commands::recent_add,
            commands::recent_clear,
            commands::file_open_dialog,
            commands::read_file,
            commands::write_file,
            commands::save_dialog,
            commands::folder_open_dialog,
            commands::read_tree,
            commands::save_pasted_image,
            commands::save_svg,
            commands::confirm_unsaved,
            commands::export_pdf,
            commands::set_title,
            commands::request_close,
            commands::close_confirmed,
            commands::open_external,
            commands::show_item_in_folder,
            commands::open_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running FreeMD");
}
