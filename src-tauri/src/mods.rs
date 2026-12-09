use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use crate::database::Database;
use rusqlite::params;
use std::path::PathBuf;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModInfo {
    pub id: String,
    pub project_id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub source: String,
    pub categories: Vec<String>,
    pub loaders: Vec<String>,
    pub versions: Vec<String>,
    pub latest_version: Option<String>,
    pub license: Option<String>,
    pub is_installed: bool,
    pub installed_version: Option<String>,
    pub is_enabled: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstalledMod {
    pub id: String,
    pub profile_id: String,
    pub mod_id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub version: String,
    pub source: String,
    pub file_name: String,
    pub file_path: String,
    pub is_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModSearchResult {
    pub mods: Vec<ModInfo>,
    pub total: u32,
    pub page: u32,
}

#[tauri::command]
pub async fn search_mods(
    app: AppHandle,
    query: String,
    loader: Option<String>,
    mc_version: Option<String>,
    category: Option<String>,
    source: Option<String>,
    project_type: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
) -> Result<ModSearchResult, String> {
    let client = reqwest::Client::new();
    let page = page.unwrap_or(0);
    let limit = limit.unwrap_or(20).min(100);
    let offset = page * limit;
    
    let source = source.unwrap_or_else(|| "modrinth".to_string());
    
    if source == "modrinth" {
        search_modrinth(&client, &query, project_type.as_deref().unwrap_or("mod"), loader.as_deref(), mc_version.as_deref(), category.as_deref(), offset, limit).await
            .map_err(|e| e.to_string())
    } else {
        // CurseForge requires API key - return empty with note
        Ok(ModSearchResult {
            mods: vec![],
            total: 0,
            page,
        })
    }
}

async fn search_modrinth(
    client: &reqwest::Client,
    query: &str,
    project_type: &str,
    loader: Option<&str>,
    mc_version: Option<&str>,
    category: Option<&str>,
    offset: u32,
    limit: u32,
) -> Result<ModSearchResult> {
    let mut facets = vec![format!("[\"project_type:{}\"]", project_type)];
    
    if let Some(v) = mc_version {
        facets.push(format!("[\"versions:{}\"]", v));
    }
    if let (Some(l), true) = (loader, project_type == "mod") {
        facets.push(format!("[\"categories:{}\"]", l));
    }
    if let Some(c) = category {
        facets.push(format!("[\"categories:{}\"]", c));
    }
    
    let facets_str = format!("[{}]", facets.join(","));
    
    let url = format!(
        "{}/search?query={}&facets={}&offset={}&limit={}",
        MODRINTH_API,
        urlencoding::encode(query),
        urlencoding::encode(&facets_str),
        offset,
        limit
    );
    
    let resp = client.get(&url)
        .header("User-Agent", "NEXORA-Launcher/1.0.0")
        .send().await?
        .json::<serde_json::Value>().await?;
    
    let total = resp["total_hits"].as_u64().unwrap_or(0) as u32;
    let hits = resp["hits"].as_array().cloned().unwrap_or_default();
    
    let mods = hits.iter().map(|h| {
        ModInfo {
            id: h["project_id"].as_str().unwrap_or("").to_string(),
            project_id: h["project_id"].as_str().unwrap_or("").to_string(),
            slug: h["slug"].as_str().unwrap_or("").to_string(),
            name: h["title"].as_str().unwrap_or("").to_string(),
            description: h["description"].as_str().unwrap_or("").to_string(),
            author: h["author"].as_str().unwrap_or("").to_string(),
            icon_url: h["icon_url"].as_str().map(String::from),
            downloads: h["downloads"].as_u64().unwrap_or(0),
            source: "modrinth".to_string(),
            categories: h["categories"].as_array()
                .map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect())
                .unwrap_or_default(),
            loaders: h["display_categories"].as_array()
                .map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect())
                .unwrap_or_default(),
            versions: h["versions"].as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default(),
            latest_version: h["latest_version"].as_str().map(String::from),
            license: h["license"].as_str().map(String::from),
            is_installed: false,
            installed_version: None,
            is_enabled: None,
        }
    }).collect();
    
    Ok(ModSearchResult { mods, total, page: offset / limit })
}

#[tauri::command]
pub async fn install_mod(
    app: AppHandle,
    profile_id: String,
    project_id: String,
    version_id: Option<String>,
    mc_version: String,
    loader: String,
    project_type: Option<String>,
) -> Result<InstalledMod, String> {
    let project_type = project_type.unwrap_or_else(|| "mod".to_string());
    let client = reqwest::Client::new();
    
    // Get project info
    let project = client.get(format!("{}/project/{}", MODRINTH_API, project_id))
        .header("User-Agent", "NEXORA-Launcher/1.0.0")
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let mod_name = project["title"].as_str().unwrap_or("Unknown").to_string();
    
    // Get versions compatible with our loader and MC version
    let versions_resp = client.get(format!("{}/project/{}/version", MODRINTH_API, project_id))
        .query(&version_query(&project_type, &loader, &mc_version))
        .header("User-Agent", "NEXORA-Launcher/1.0.0")
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let versions = versions_resp.as_array()
        .ok_or("No versions found")?;
    
    if versions.is_empty() {
        return Err(format!("No compatible version found for {} with {} on Minecraft {}", mod_name, loader, mc_version));
    }
    
    // Pick the latest compatible version
    let version = if let Some(vid) = &version_id {
        versions.iter().find(|v| v["id"].as_str() == Some(vid))
            .unwrap_or(&versions[0])
    } else {
        &versions[0]
    };
    
    let version_number = version["version_number"].as_str().unwrap_or("0.0.0").to_string();
    let version_id_str = version["id"].as_str().unwrap_or("").to_string();
    
    // Find primary file
    let files = version["files"].as_array().ok_or("No files in version")?;
    let primary_file = files.iter()
        .find(|f| f["primary"].as_bool().unwrap_or(false))
        .or_else(|| files.first())
        .ok_or("No files available")?;
    
    let file_url = primary_file["url"].as_str().ok_or("No file URL")?;
    let file_name = primary_file["filename"].as_str().ok_or("No filename")?;
    let file_sha1 = primary_file["hashes"]["sha1"].as_str().unwrap_or("");
    
    // Determine mods directory
    let db = app.state::<Database>();
    let game_dir = crate::minecraft::get_game_dir(&app);
    
    let (profile_game_dir, profile_version) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT game_dir, version FROM profiles WHERE id = ?1",
            params![profile_id],
            |row| Ok((row.get::<_, Option<String>>(0)?, row.get::<_, String>(1)?))
        ).map_err(|e| e.to_string())?
    };
    
    let base_dir = profile_game_dir.map(PathBuf::from).unwrap_or(game_dir);
    let mods_dir = base_dir.join(match project_type.as_str() {
        "shader" => "shaderpacks",
        "resourcepack" => "resourcepacks",
        _ => "mods",
    });
    std::fs::create_dir_all(&mods_dir).map_err(|e| e.to_string())?;
    
    let file_name = std::path::Path::new(file_name).file_name()
        .and_then(|f| f.to_str()).ok_or("Invalid file name")?;
    let file_path = mods_dir.join(file_name);
    
    // Download mod file
    let bytes = client.get(file_url)
        .header("User-Agent", "NEXORA-Launcher/1.0.0")
        .send().await.map_err(|e| e.to_string())?
        .bytes().await.map_err(|e| e.to_string())?;
    
    // Verify SHA1
    if !file_sha1.is_empty() {
        use sha1::{Sha1, Digest};
        let mut hasher = Sha1::new();
        hasher.update(&bytes);
        let hash = hex::encode(hasher.finalize());
        if hash != file_sha1 {
            return Err("File integrity check failed (SHA1 mismatch)".to_string());
        }
    }
    
    std::fs::write(&file_path, &bytes).map_err(|e| e.to_string())?;
    
    // Record in database
    let now = Utc::now().to_rfc3339();
    let mod_db_id = uuid::Uuid::new_v4().to_string();
    
    {
        let db_conn = db.0.lock().unwrap();
        db_conn.execute(
            "INSERT OR REPLACE INTO installed_mods (id, profile_id, mod_id, project_id, name, version, source, file_name, file_path, is_enabled, installed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'modrinth', ?7, ?8, 1, ?9)",
            params![
                mod_db_id, profile_id, version_id_str, project_id, mod_name,
                version_number, file_name, file_path.to_string_lossy().to_string(), now
            ],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(InstalledMod {
        id: mod_db_id,
        profile_id,
        mod_id: version_id_str,
        project_id: Some(project_id),
        name: mod_name,
        version: version_number,
        source: "modrinth".to_string(),
        file_name: file_name.to_string(),
        file_path: file_path.to_string_lossy().to_string(),
        is_enabled: true,
    })
}

#[tauri::command]
pub async fn get_installed_mods(app: AppHandle, profile_id: String) -> Result<Vec<InstalledMod>, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let mut stmt = db_conn.prepare(
        "SELECT id, profile_id, mod_id, project_id, name, version, source, file_name, file_path, is_enabled
         FROM installed_mods WHERE profile_id = ?1 ORDER BY name"
    ).map_err(|e| e.to_string())?;
    
    let mods = stmt.query_map(params![profile_id], |row| {
        Ok(InstalledMod {
            id: row.get(0)?,
            profile_id: row.get(1)?,
            mod_id: row.get(2)?,
            project_id: row.get(3)?,
            name: row.get(4)?,
            version: row.get(5)?,
            source: row.get(6)?,
            file_name: row.get(7)?,
            file_path: row.get(8)?,
            is_enabled: row.get::<_, i32>(9)? == 1,
        })
    })
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(mods)
}

#[tauri::command]
pub async fn toggle_mod(app: AppHandle, mod_id: String, enabled: bool) -> Result<bool, String> {
    let db = app.state::<Database>();
    
    // Get current file info
    let (file_path, file_name) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT file_path, file_name FROM installed_mods WHERE id = ?1",
            params![mod_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        ).map_err(|e| e.to_string())?
    };
    
    let path = PathBuf::from(&file_path);
    
    if enabled && file_path.ends_with(".disabled") {
        let new_path = PathBuf::from(file_path.trim_end_matches(".disabled"));
        std::fs::rename(&path, &new_path).map_err(|e| e.to_string())?;
        
        let db_conn = db.0.lock().unwrap();
        db_conn.execute(
            "UPDATE installed_mods SET is_enabled = 1, file_path = ?2 WHERE id = ?1",
            params![mod_id, new_path.to_string_lossy().to_string()]
        ).map_err(|e| e.to_string())?;
    } else if !enabled && !file_path.ends_with(".disabled") {
        let new_path = PathBuf::from(format!("{}.disabled", file_path));
        std::fs::rename(&path, &new_path).map_err(|e| e.to_string())?;
        
        let db_conn = db.0.lock().unwrap();
        db_conn.execute(
            "UPDATE installed_mods SET is_enabled = 0, file_path = ?2 WHERE id = ?1",
            params![mod_id, new_path.to_string_lossy().to_string()]
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(true)
}

#[tauri::command]
pub async fn delete_mod(app: AppHandle, mod_id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    
    let file_path = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT file_path FROM installed_mods WHERE id = ?1",
            params![mod_id],
            |row| row.get::<_, String>(0)
        ).map_err(|e| e.to_string())?
    };
    
    // Try to delete file
    let path = PathBuf::from(&file_path);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    // Also check disabled version
    let disabled_path = PathBuf::from(format!("{}.disabled", file_path));
    if disabled_path.exists() {
        std::fs::remove_file(&disabled_path).ok();
    }
    
    let db_conn = db.0.lock().unwrap();
    db_conn.execute("DELETE FROM installed_mods WHERE id = ?1", params![mod_id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn check_mod_updates(app: AppHandle, profile_id: String) -> Result<Vec<serde_json::Value>, String> {
    let installed = get_installed_mods(app.clone(), profile_id).await?;
    let client = reqwest::Client::new();
    let mut updates = vec![];
    
    for mod_info in &installed {
        if let Some(project_id) = &mod_info.project_id {
            if mod_info.source == "modrinth" {
                // Check for newer version
                if let Ok(resp) = client.get(format!("{}/project/{}/version", MODRINTH_API, project_id))
                    .header("User-Agent", "NEXORA-Launcher/1.0.0")
                    .send().await {
                    if let Ok(versions) = resp.json::<serde_json::Value>().await {
                        if let Some(latest) = versions.as_array().and_then(|a| a.first()) {
                            let latest_ver = latest["version_number"].as_str().unwrap_or("");
                            if latest_ver != mod_info.version {
                                updates.push(serde_json::json!({
                                    "mod_id": mod_info.id,
                                    "name": mod_info.name,
                                    "current_version": mod_info.version,
                                    "latest_version": latest_ver,
                                    "version_id": latest["id"].as_str().unwrap_or("")
                                }));
                            }
                        }
                    }
                }
            }
        }
    }
    
    Ok(updates)
}

#[tauri::command]
pub async fn update_mod(
    app: AppHandle,
    mod_id: String,
    new_version_id: String,
) -> Result<bool, String> {
    let db = app.state::<Database>();
    
    let (profile_id, project_id, old_file_path) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT profile_id, project_id, file_path FROM installed_mods WHERE id = ?1",
            params![mod_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, String>(2)?))
        ).map_err(|e| e.to_string())?
    };
    
    if let Some(pid) = project_id {
        let (profile_version, profile_loader) = {
            let db_conn = db.0.lock().unwrap();
            db_conn.query_row(
                "SELECT version, loader FROM profiles WHERE id = ?1",
                params![profile_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            ).map_err(|e| e.to_string())?
        };
        
        // Delete old file
        let old_path = PathBuf::from(&old_file_path);
        if old_path.exists() {
            std::fs::remove_file(&old_path).ok();
        }
        
        // Remove from DB
        {
            let db_conn = db.0.lock().unwrap();
            db_conn.execute("DELETE FROM installed_mods WHERE id = ?1", params![mod_id]).ok();
        }
        
        // Install new version
        install_mod(app, profile_id, pid, Some(new_version_id), profile_version, profile_loader, None).await?;
    }
    
    Ok(true)
}

#[tauri::command]
pub async fn get_mod_dependencies(
    project_id: String,
    mc_version: String,
    loader: String,
) -> Result<Vec<ModInfo>, String> {
    let client = reqwest::Client::new();
    
    // Get versions to find deps
    let versions = client.get(format!("{}/project/{}/version", MODRINTH_API, project_id))
        .query(&[("loaders", format!("[\"{}\"]", loader)), ("game_versions", format!("[\"{}\"]", mc_version))])
        .header("User-Agent", "NEXORA-Launcher/1.0.0")
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let mut deps = vec![];
    
    if let Some(first_version) = versions.as_array().and_then(|a| a.first()) {
        if let Some(dependencies) = first_version["dependencies"].as_array() {
            for dep in dependencies {
                let dep_type = dep["dependency_type"].as_str().unwrap_or("");
                if dep_type == "required" {
                    if let Some(dep_project_id) = dep["project_id"].as_str() {
                        let proj_resp = client.get(format!("{}/project/{}", MODRINTH_API, dep_project_id))
                            .header("User-Agent", "NEXORA-Launcher/1.0.0")
                            .send().await;
                        if let Ok(r) = proj_resp {
                            if let Ok(proj) = r.json::<serde_json::Value>().await {
                                deps.push(ModInfo {
                                    id: dep_project_id.to_string(),
                                    project_id: dep_project_id.to_string(),
                                    slug: proj["slug"].as_str().unwrap_or("").to_string(),
                                    name: proj["title"].as_str().unwrap_or("").to_string(),
                                    description: proj["description"].as_str().unwrap_or("").to_string(),
                                    author: String::new(),
                                    icon_url: proj["icon_url"].as_str().map(String::from),
                                    downloads: proj["downloads"].as_u64().unwrap_or(0),
                                    source: "modrinth".to_string(),
                                    categories: vec![], loaders: vec![], versions: vec![],
                                    latest_version: None, license: None,
                                    is_installed: false, installed_version: None, is_enabled: None,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    
    Ok(deps)
}

fn version_query(project_type: &str, loader: &str, mc_version: &str) -> Vec<(&'static str, String)> {
    let mut q = vec![("game_versions", format!("[\"{}\"]", mc_version))];
    if project_type == "mod" {
        q.push(("loaders", format!("[\"{}\"]", loader)));
    }
    q
}
