//! The PhDRacket application. `run` is the entry point on every platform:
//! src/main.rs calls it on desktop, and the iOS app calls it through
//! `tauri::mobile_entry_point`.

mod browser;
mod commands;
mod local_files;
#[cfg(target_os = "macos")]
mod menu;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(menu::build).on_menu_event(menu::on_event);
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build()).plugin(tauri_plugin_process::init());
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // Local files in browser tabs (local_files.rs).
        .register_asynchronous_uri_scheme_protocol(local_files::SCHEME, local_files::serve)
        .manage(commands::AppState::default())
        .setup(|app| {
            commands::start_runtime(app.handle().clone(), None);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::runtime_status,
            commands::runtime_discover,
            commands::runtime_select,
            commands::runtime_install_plan,
            commands::runtime_install,
            commands::source_open,
            commands::source_save,
            commands::source_save_as,
            commands::source_close,
            commands::run_program,
            commands::eval_interaction,
            commands::stop_program,
            commands::step_program,
            commands::stop_stepper,
            commands::announcements_fetch,
            commands::workspace_list,
            commands::workspace_files,
            commands::workspace_search,
            commands::workspace_set_folder,
            commands::workspace_watch,
            commands::git_version,
            commands::git_status,
            commands::git_show,
            commands::git_stage,
            commands::git_unstage,
            commands::git_discard,
            commands::git_commit,
            commands::git_log,
            commands::git_commit_files,
            commands::git_branches,
            commands::git_switch,
            commands::git_create_branch,
            commands::git_init,
            commands::git_sync,
            commands::debug_program,
            commands::debug_control,
            commands::check_program,
            browser::browser_open,
            browser::browser_place,
            browser::browser_navigate,
            browser::browser_history,
            browser::browser_focus,
            browser::browser_edit,
            browser::browser_close,
            local_files::browser_local_url,
            commands::fs_list,
            commands::fs_create_file,
            commands::fs_create_dir,
            commands::fs_rename,
            commands::fs_duplicate,
            commands::fs_copy,
            commands::fs_move,
            commands::fs_trash,
            commands::fs_properties,
            commands::fs_folder_stats,
            commands::fs_reveal,
            commands::exam_default_folder,
            commands::exam_create_file,
            commands::exam_list,
            commands::exam_reveal_folder,
            commands::settings_get,
            commands::settings_set_ui,
            commands::app_info,
            commands::remote_probe,
            commands::remote_run,
            commands::remote_cancel,
        ])
        .build(tauri::generate_context!())
        .expect("error while building PhDRacket")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                commands::shutdown(app);
            }
        });
}
