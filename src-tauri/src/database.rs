use anyhow::Result;
use rusqlite::{Connection, params};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct Database(pub Mutex<Connection>);

pub async fn init_database(app: &AppHandle) -> Result<()> {
    let app_dir = app.path().app_data_dir()
        .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?;
    
    std::fs::create_dir_all(&app_dir)?;
    let db_path = app_dir.join("nexora.db");
    
    let conn = Connection::open(&db_path)?;
    
    conn.execute_batch("
        PRAGMA journal_mode=WAL;
        PRAGMA synchronous=NORMAL;
        
        CREATE TABLE IF NOT EXISTS accounts (
            id TEXT PRIMARY KEY,
            account_type TEXT NOT NULL,
            username TEXT NOT NULL,
            uuid TEXT NOT NULL,
            access_token TEXT,
            refresh_token TEXT,
            client_token TEXT,
            email TEXT,
            is_active INTEGER DEFAULT 0,
            skin_url TEXT,
            cape_url TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        
        CREATE TABLE IF NOT EXISTS profiles (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            version TEXT NOT NULL,
            loader TEXT DEFAULT 'vanilla',
            loader_version TEXT,
            java_path TEXT,
            java_args TEXT DEFAULT '-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200',
            min_ram INTEGER DEFAULT 1024,
            max_ram INTEGER DEFAULT 4096,
            game_dir TEXT,
            is_active INTEGER DEFAULT 0,
            icon TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        
        CREATE TABLE IF NOT EXISTS skins (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            model TEXT DEFAULT 'classic',
            file_path TEXT NOT NULL,
            is_active INTEGER DEFAULT 0,
            created_at TEXT NOT NULL
        );
        
        CREATE TABLE IF NOT EXISTS capes (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            file_path TEXT NOT NULL,
            is_active INTEGER DEFAULT 0,
            created_at TEXT NOT NULL
        );
        
        CREATE TABLE IF NOT EXISTS installed_mods (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            mod_id TEXT NOT NULL,
            project_id TEXT,
            name TEXT NOT NULL,
            version TEXT NOT NULL,
            source TEXT NOT NULL,
            file_name TEXT NOT NULL,
            file_path TEXT NOT NULL,
            is_enabled INTEGER DEFAULT 1,
            dependencies TEXT,
            installed_at TEXT NOT NULL,
            FOREIGN KEY(profile_id) REFERENCES profiles(id)
        );
        
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        
        CREATE TABLE IF NOT EXISTS launch_history (
            id TEXT PRIMARY KEY,
            profile_id TEXT NOT NULL,
            version TEXT NOT NULL,
            launched_at TEXT NOT NULL,
            duration_seconds INTEGER,
            exit_code INTEGER
        );
    ")?;
    
    // Insert default settings if not exist
    let defaults = vec![
        ("language", "en"),
        ("theme", "dark"),
        ("animations", "true"),
        ("close_launcher_on_launch", "false"),
        ("auto_update", "true"),
        ("concurrent_downloads", "4"),
        ("game_resolution_width", "1280"),
        ("game_resolution_height", "720"),
        ("fullscreen", "false"),
        ("launcher_min_ram", "256"),
        ("launcher_max_ram", "512"),
    ];
    
    for (key, value) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
    }
    
    app.manage(Database(Mutex::new(conn)));
    
    Ok(())
}
