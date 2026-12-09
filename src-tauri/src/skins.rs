use anyhow::Result;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use uuid::Uuid;
use crate::database::Database;
use rusqlite::params;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Skin {
    pub id: String,
    pub name: String,
    pub model: String,
    pub file_path: String,
    pub is_active: bool,
    pub thumbnail_url: Option<String>,
    pub created_at: String,
}

#[tauri::command]
pub async fn get_skins(app: AppHandle) -> Result<Vec<Skin>, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let mut stmt = db_conn.prepare(
        "SELECT id, name, model, file_path, is_active, created_at FROM skins ORDER BY is_active DESC, created_at DESC"
    ).map_err(|e| e.to_string())?;
    
    let skins = stmt.query_map([], |row| {
        Ok(Skin {
            id: row.get(0)?,
            name: row.get(1)?,
            model: row.get(2)?,
            file_path: row.get(3)?,
            is_active: row.get::<_, i32>(4)? == 1,
            thumbnail_url: None,
            created_at: row.get(5)?,
        })
    })
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(skins)
}

#[tauri::command]
pub async fn get_skin_data(app: AppHandle, skin_id: String) -> Result<String, String> {
    let db = app.state::<Database>();
    let file_path = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT file_path FROM skins WHERE id = ?1",
            params![skin_id],
            |row| row.get::<_, String>(0)
        ).map_err(|e| e.to_string())?
    };
    
    let bytes = std::fs::read(&file_path).map_err(|e| e.to_string())?;
    Ok(B64.encode(&bytes))
}

#[tauri::command]
pub async fn import_skin_file(
    app: AppHandle,
    name: String,
    model: String,
    file_data: String, // base64
) -> Result<Skin, String> {
    let db = app.state::<Database>();
    let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let skins_dir = app_data.join("skins");
    std::fs::create_dir_all(&skins_dir).map_err(|e| e.to_string())?;
    
    let bytes = B64.decode(&file_data).map_err(|e| e.to_string())?;
    
    // Validate PNG
    if bytes.len() < 8 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("File must be a valid PNG image".to_string());
    }
    
    // Validate dimensions (should be 64x32 or 64x64)
    // PNG IHDR is at offset 16 (after signature + IHDR length + IHDR type)
    if bytes.len() > 24 {
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        
        if width != 64 || (height != 32 && height != 64) {
            return Err(format!("Invalid skin dimensions {}x{}. Must be 64x32 or 64x64", width, height));
        }
    }
    
    let id = Uuid::new_v4().to_string();
    let file_name = format!("{}.png", id);
    let file_path = skins_dir.join(&file_name);
    
    std::fs::write(&file_path, &bytes).map_err(|e| e.to_string())?;
    
    let now = Utc::now().to_rfc3339();
    
    {
        let db_conn = db.0.lock().unwrap();
        db_conn.execute(
            "INSERT INTO skins (id, name, model, file_path, is_active, created_at) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![id, name, model, file_path.to_string_lossy().to_string(), now],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(Skin {
        id,
        name,
        model,
        file_path: file_path.to_string_lossy().to_string(),
        is_active: false,
        thumbnail_url: None,
        created_at: now,
    })
}

#[tauri::command]
pub async fn add_skin(
    app: AppHandle,
    name: String,
    model: String,
    source_path: String,
) -> Result<Skin, String> {
    let bytes = std::fs::read(&source_path).map_err(|e| e.to_string())?;
    let encoded = B64.encode(&bytes);
    import_skin_file(app, name, model, encoded).await
}

#[tauri::command]
pub async fn set_active_skin(app: AppHandle, skin_id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    db_conn.execute("UPDATE skins SET is_active = 0", []).map_err(|e| e.to_string())?;
    db_conn.execute("UPDATE skins SET is_active = 1 WHERE id = ?1", params![skin_id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn delete_skin(app: AppHandle, skin_id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    
    let (file_path, is_active) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT file_path, is_active FROM skins WHERE id = ?1",
            params![skin_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i32>(1)?))
        ).map_err(|e| e.to_string())?
    };
    
    let path = PathBuf::from(&file_path);
    if path.exists() {
        std::fs::remove_file(&path).ok();
    }
    
    let db_conn = db.0.lock().unwrap();
    db_conn.execute("DELETE FROM skins WHERE id = ?1", params![skin_id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn export_skin(app: AppHandle, skin_id: String, dest_path: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let file_path = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT file_path FROM skins WHERE id = ?1",
            params![skin_id],
            |row| row.get::<_, String>(0)
        ).map_err(|e| e.to_string())?
    };
    
    std::fs::copy(&file_path, &dest_path).map_err(|e| e.to_string())?;
    Ok(true)
}

