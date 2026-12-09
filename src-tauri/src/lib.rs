mod database;
mod authentication;
mod minecraft;
mod launcher;
mod skins;
mod mods;
mod settings;
mod downloads;
mod optimization;

pub use database::Database;

#[tauri::command]
async fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
async fn open_url(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(|app| {
            let app_handle = app.handle().clone();
            tauri::async_runtime::block_on(database::init_database(&app_handle))
                .map_err(|e| format!("Database init error: {e}"))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            open_url,
            // Authentication
            authentication::microsoft_auth_start,
            authentication::microsoft_auth_complete,
            authentication::elyby_login,
            authentication::offline_login,
            authentication::logout_account,
            authentication::get_accounts,
            authentication::set_active_account,
            authentication::refresh_account,
            // Minecraft
            minecraft::get_versions,
            minecraft::install_version,
            minecraft::launch_minecraft,
            minecraft::get_installed_versions,
            minecraft::delete_version,
            minecraft::verify_files,
            minecraft::get_java_installations,
            minecraft::install_java,
            // Launcher
            launcher::get_profiles,
            launcher::create_profile,
            launcher::update_profile,
            launcher::delete_profile,
            launcher::get_active_profile,
            launcher::set_active_profile,
            // Mods
            mods::search_mods,
            mods::install_mod,
            mods::delete_mod,
            mods::get_installed_mods,
            mods::toggle_mod,
            mods::check_mod_updates,
            mods::update_mod,
            mods::get_mod_dependencies,
            // Skins
            skins::get_skins,
            skins::add_skin,
            skins::delete_skin,
            skins::set_active_skin,
            skins::import_skin_file,
            skins::export_skin,
            skins::get_skin_data,
            // Settings
            settings::get_settings,
            settings::save_settings,
            settings::get_java_path,
            settings::detect_java,
            // Downloads
            downloads::get_download_progress,
            downloads::cancel_download,
            // Optimization
            optimization::get_optimization_mods,
            optimization::install_optimization_pack,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXORA");
}
