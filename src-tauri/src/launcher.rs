use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;
use crate::database::Database;
use rusqlite::params;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub version: String,
    pub loader: String,
    pub loader_version: Option<String>,
    pub java_path: Option<String>,
    pub java_args: String,
    pub min_ram: i32,
    pub max_ram: i32,
    pub game_dir: Option<String>,
    pub is_active: bool,
    pub icon: Option<String>,
    pub mod_count: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProfileInput {
    pub name: String,
    pub version: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub min_ram: Option<i32>,
    pub max_ram: Option<i32>,
    pub game_dir: Option<String>,
    pub icon: Option<String>,
}

#[tauri::command]
pub async fn get_profiles(app: AppHandle) -> Result<Vec<Profile>, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let mut stmt = db_conn.prepare(
        "SELECT p.id, p.name, p.version, p.loader, p.loader_version, p.java_path, p.java_args,
                p.min_ram, p.max_ram, p.game_dir, p.is_active, p.icon, p.created_at, p.updated_at,
                COUNT(m.id) as mod_count
         FROM profiles p
         LEFT JOIN installed_mods m ON m.profile_id = p.id AND m.is_enabled = 1
         GROUP BY p.id
         ORDER BY p.is_active DESC, p.created_at DESC"
    ).map_err(|e| e.to_string())?;
    
    let profiles = stmt.query_map([], |row| {
        Ok(Profile {
            id: row.get(0)?,
            name: row.get(1)?,
            version: row.get(2)?,
            loader: row.get(3)?,
            loader_version: row.get(4)?,
            java_path: row.get(5)?,
            java_args: row.get::<_, Option<String>>(6)?.unwrap_or_else(|| "-XX:+UseG1GC".to_string()),
            min_ram: row.get(7)?,
            max_ram: row.get(8)?,
            game_dir: row.get(9)?,
            is_active: row.get::<_, i32>(10)? == 1,
            icon: row.get(11)?,
            created_at: row.get(12)?,
            updated_at: row.get(13)?,
            mod_count: row.get(14).ok(),
        })
    })
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(profiles)
}

#[tauri::command]
pub async fn get_active_profile(app: AppHandle) -> Result<Option<Profile>, String> {
    let profiles = get_profiles(app).await?;
    Ok(profiles.into_iter().find(|p| p.is_active))
}

#[tauri::command]
pub async fn create_profile(
    app: AppHandle,
    input: CreateProfileInput,
) -> Result<Profile, String> {
    let db = app.state::<Database>();
    let now = Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    
    let loader = input.loader.unwrap_or_else(|| "vanilla".to_string());
    let min_ram = input.min_ram.unwrap_or(1024);
    let max_ram = input.max_ram.unwrap_or(4096);
    
    {
        let db_conn = db.0.lock().unwrap();
        
        // Check if first profile - make it active
        let count: i32 = db_conn.query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0))
            .unwrap_or(0);
        let is_active = if count == 0 { 1 } else { 0 };
        
        db_conn.execute(
            "INSERT INTO profiles (id, name, version, loader, loader_version, min_ram, max_ram, game_dir, icon, is_active, java_args, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
            params![
                id, input.name, input.version, loader, input.loader_version,
                min_ram, max_ram, input.game_dir, input.icon, is_active,
                "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200",
                now
            ],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(Profile {
        id,
        name: input.name,
        version: input.version,
        loader,
        loader_version: input.loader_version,
        java_path: None,
        java_args: "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200".to_string(),
        min_ram,
        max_ram,
        game_dir: input.game_dir,
        is_active: false,
        icon: input.icon,
        mod_count: Some(0),
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub async fn update_profile(
    app: AppHandle,
    id: String,
    input: CreateProfileInput,
) -> Result<bool, String> {
    let db = app.state::<Database>();
    let now = Utc::now().to_rfc3339();
    let loader = input.loader.unwrap_or_else(|| "vanilla".to_string());
    
    let db_conn = db.0.lock().unwrap();
    db_conn.execute(
        "UPDATE profiles SET name=?2, version=?3, loader=?4, loader_version=?5, min_ram=?6, max_ram=?7, game_dir=?8, icon=?9, updated_at=?10 WHERE id=?1",
        params![
            id, input.name, input.version, loader, input.loader_version,
            input.min_ram.unwrap_or(1024), input.max_ram.unwrap_or(4096),
            input.game_dir, input.icon, now
        ],
    ).map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn delete_profile(app: AppHandle, id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    db_conn.execute("DELETE FROM installed_mods WHERE profile_id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    db_conn.execute("DELETE FROM profiles WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn set_active_profile(app: AppHandle, id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    db_conn.execute("UPDATE profiles SET is_active = 0", []).map_err(|e| e.to_string())?;
    db_conn.execute("UPDATE profiles SET is_active = 1 WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}
