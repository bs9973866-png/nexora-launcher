use anyhow::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use crate::database::Database;
use rusqlite::params;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub animations: bool,
    pub close_launcher_on_launch: bool,
    pub auto_update: bool,
    pub concurrent_downloads: u32,
    pub game_resolution_width: u32,
    pub game_resolution_height: u32,
    pub fullscreen: bool,
    pub custom_java_path: Option<String>,
    pub default_min_ram: u32,
    pub default_max_ram: u32,
    pub custom_jvm_args: Option<String>,
    pub modrinth_api_key: Option<String>,
    pub curseforge_api_key: Option<String>,
    pub discord_rpc: bool,
    pub show_snapshots: bool,
    pub game_dir_override: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            theme: "dark".to_string(),
            animations: true,
            close_launcher_on_launch: false,
            auto_update: true,
            concurrent_downloads: 4,
            game_resolution_width: 1280,
            game_resolution_height: 720,
            fullscreen: false,
            custom_java_path: None,
            default_min_ram: 1024,
            default_max_ram: 4096,
            custom_jvm_args: None,
            modrinth_api_key: None,
            curseforge_api_key: None,
            discord_rpc: false,
            show_snapshots: false,
            game_dir_override: None,
        }
    }
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<Settings, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let mut settings = Settings::default();
    
    let mut stmt = db_conn.prepare("SELECT key, value FROM settings")
        .map_err(|e| e.to_string())?;
    
    let rows: Vec<(String, String)> = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect();
    
    for (key, value) in rows {
        match key.as_str() {
            "language" => settings.language = value,
            "theme" => settings.theme = value,
            "animations" => settings.animations = value == "true",
            "close_launcher_on_launch" => settings.close_launcher_on_launch = value == "true",
            "auto_update" => settings.auto_update = value == "true",
            "concurrent_downloads" => settings.concurrent_downloads = value.parse().unwrap_or(4),
            "game_resolution_width" => settings.game_resolution_width = value.parse().unwrap_or(1280),
            "game_resolution_height" => settings.game_resolution_height = value.parse().unwrap_or(720),
            "fullscreen" => settings.fullscreen = value == "true",
            "custom_java_path" => settings.custom_java_path = if value.is_empty() { None } else { Some(value) },
            "default_min_ram" => settings.default_min_ram = value.parse().unwrap_or(1024),
            "default_max_ram" => settings.default_max_ram = value.parse().unwrap_or(4096),
            "custom_jvm_args" => settings.custom_jvm_args = if value.is_empty() { None } else { Some(value) },
            "discord_rpc" => settings.discord_rpc = value == "true",
            "show_snapshots" => settings.show_snapshots = value == "true",
            "game_dir_override" => settings.game_dir_override = if value.is_empty() { None } else { Some(value) },
            _ => {}
        }
    }
    
    Ok(settings)
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let pairs = vec![
        ("language", settings.language),
        ("theme", settings.theme),
        ("animations", settings.animations.to_string()),
        ("close_launcher_on_launch", settings.close_launcher_on_launch.to_string()),
        ("auto_update", settings.auto_update.to_string()),
        ("concurrent_downloads", settings.concurrent_downloads.to_string()),
        ("game_resolution_width", settings.game_resolution_width.to_string()),
        ("game_resolution_height", settings.game_resolution_height.to_string()),
        ("fullscreen", settings.fullscreen.to_string()),
        ("custom_java_path", settings.custom_java_path.unwrap_or_default()),
        ("default_min_ram", settings.default_min_ram.to_string()),
        ("default_max_ram", settings.default_max_ram.to_string()),
        ("custom_jvm_args", settings.custom_jvm_args.unwrap_or_default()),
        ("discord_rpc", settings.discord_rpc.to_string()),
        ("show_snapshots", settings.show_snapshots.to_string()),
        ("game_dir_override", settings.game_dir_override.unwrap_or_default()),
    ];
    
    for (key, value) in pairs {
        db_conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(true)
}

#[tauri::command]
pub async fn get_java_path(app: AppHandle) -> Result<Option<String>, String> {
    let settings = get_settings(app).await?;
    Ok(settings.custom_java_path)
}

#[tauri::command]
pub async fn detect_java(app: AppHandle) -> Result<Vec<String>, String> {
    let mut paths = vec![];
    
    if let Ok(java) = which::which("java") {
        paths.push(java.to_string_lossy().to_string());
    }
    if let Ok(java) = which::which("javaw") {
        paths.push(java.to_string_lossy().to_string());
    }
    
    // Check JAVA_HOME
    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        let java_exe = if cfg!(windows) {
            PathBuf::from(&java_home).join("bin").join("java.exe")
        } else {
            PathBuf::from(&java_home).join("bin").join("java")
        };
        if java_exe.exists() {
            paths.push(java_exe.to_string_lossy().to_string());
        }
    }
    
    Ok(paths)
}

use std::path::PathBuf;
