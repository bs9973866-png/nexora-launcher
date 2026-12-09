use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use crate::database::Database;

const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const FABRIC_META_URL: &str = "https://meta.fabricmc.net/v2";
const FORGE_META_URL: &str = "https://files.minecraftforge.net/net/minecraftforge/forge";
const NEOFORGE_META_URL: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MinecraftVersion {
    pub id: String,
    pub version_type: String, // release, snapshot, old_alpha, old_beta
    pub url: String,
    pub release_time: String,
    pub is_installed: bool,
    pub loaders: Vec<LoaderInfo>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoaderInfo {
    pub loader_type: String,
    pub versions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstallProgress {
    pub stage: String,
    pub progress: f32,
    pub current_file: Option<String>,
    pub total_files: Option<u32>,
    pub downloaded_files: Option<u32>,
    pub speed_mbps: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JavaInstallation {
    pub path: String,
    pub version: String,
    pub is_valid: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LaunchResult {
    pub success: bool,
    pub pid: Option<u32>,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn get_versions(
    app: AppHandle,
    include_snapshots: bool,
    loader_filter: Option<String>,
) -> Result<Vec<MinecraftVersion>, String> {
    let client = reqwest::Client::new();
    
    let manifest = client.get(VERSION_MANIFEST_URL)
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let versions = manifest["versions"].as_array()
        .ok_or("Invalid manifest")?;
    
    let game_dir = get_game_dir(&app);
    
    let result: Vec<MinecraftVersion> = versions.iter()
        .filter(|v| {
            let vtype = v["type"].as_str().unwrap_or("");
            if !include_snapshots && vtype != "release" {
                return false;
            }
            true
        })
        .take(50) // limit for performance
        .map(|v| {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let is_installed = game_dir.join("versions").join(&id).join(format!("{}.jar", id)).exists();
            
            MinecraftVersion {
                id: id.clone(),
                version_type: v["type"].as_str().unwrap_or("release").to_string(),
                url: v["url"].as_str().unwrap_or("").to_string(),
                release_time: v["releaseTime"].as_str().unwrap_or("").to_string(),
                is_installed,
                loaders: vec![],
            }
        })
        .collect();
    
    Ok(result)
}

#[tauri::command]
pub async fn get_installed_versions(app: AppHandle) -> Result<Vec<MinecraftVersion>, String> {
    let game_dir = get_game_dir(&app);
    let versions_dir = game_dir.join("versions");
    
    if !versions_dir.exists() {
        return Ok(vec![]);
    }
    
    let mut versions = vec![];
    
    if let Ok(entries) = std::fs::read_dir(&versions_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let jar = entry.path().join(format!("{}.jar", name));
            let json = entry.path().join(format!("{}.json", name));
            
            if jar.exists() && json.exists() {
                let vtype = if name.contains("fabric") { "fabric" }
                    else if name.contains("forge") { "forge" }
                    else if name.contains("neoforge") { "neoforge" }
                    else { "release" };
                
                versions.push(MinecraftVersion {
                    id: name,
                    version_type: vtype.to_string(),
                    url: String::new(),
                    release_time: String::new(),
                    is_installed: true,
                    loaders: vec![],
                });
            }
        }
    }
    
    Ok(versions)
}

#[tauri::command]
pub async fn install_version(
    app: AppHandle,
    version_id: String,
    loader: Option<String>,
    loader_version: Option<String>,
) -> Result<bool, String> {
    let game_dir = get_game_dir(&app);
    
    // Emit initial progress
    app.emit("install_progress", InstallProgress {
        stage: "Fetching version info".to_string(),
        progress: 0.0,
        current_file: None,
        total_files: None,
        downloaded_files: None,
        speed_mbps: None,
    }).ok();
    
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;
    
    // Get version manifest
    let manifest = client.get(VERSION_MANIFEST_URL)
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let version_info_url = manifest["versions"].as_array()
        .and_then(|vs| vs.iter().find(|v| v["id"].as_str() == Some(&version_id)))
        .and_then(|v| v["url"].as_str())
        .ok_or_else(|| format!("Version {} not found", version_id))?
        .to_string();
    
    // Get version JSON
    let version_json = client.get(&version_info_url)
        .send().await.map_err(|e| e.to_string())?
        .json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    
    let version_dir = game_dir.join("versions").join(&version_id);
    std::fs::create_dir_all(&version_dir).map_err(|e| e.to_string())?;
    
    // Save version JSON
    std::fs::write(
        version_dir.join(format!("{}.json", version_id)),
        serde_json::to_string_pretty(&version_json).map_err(|e| e.to_string())?
    ).map_err(|e| e.to_string())?;
    
    app.emit("install_progress", InstallProgress {
        stage: "Downloading client".to_string(),
        progress: 10.0,
        current_file: Some(format!("{}.jar", version_id)),
        total_files: None,
        downloaded_files: None,
        speed_mbps: None,
    }).ok();
    
    // Download client JAR
    let client_url = version_json["downloads"]["client"]["url"]
        .as_str()
        .ok_or("No client download URL")?;
    let client_sha1 = version_json["downloads"]["client"]["sha1"]
        .as_str()
        .unwrap_or("");
    
    download_file_verified(
        &client,
        client_url,
        &version_dir.join(format!("{}.jar", version_id)),
        client_sha1,
    ).await.map_err(|e| e.to_string())?;
    
    app.emit("install_progress", InstallProgress {
        stage: "Downloading libraries".to_string(),
        progress: 30.0,
        current_file: None,
        total_files: None,
        downloaded_files: None,
        speed_mbps: None,
    }).ok();
    
    // Download libraries
    let libraries = version_json["libraries"].as_array().cloned().unwrap_or_default();
    let total_libs = libraries.len() as u32;
    let libraries_dir = game_dir.join("libraries");
    
    for (idx, lib) in libraries.iter().enumerate() {
        let progress = 30.0 + (idx as f32 / total_libs as f32) * 40.0;
        
        if let Some(downloads) = lib.get("downloads") {
            if let Some(artifact) = downloads.get("artifact") {
                let path = artifact["path"].as_str().unwrap_or("");
                let url = artifact["url"].as_str().unwrap_or("");
                let sha1 = artifact["sha1"].as_str().unwrap_or("");
                
                if !path.is_empty() && !url.is_empty() {
                    let lib_path = libraries_dir.join(path);
                    if !lib_path.exists() {
                        if let Some(parent) = lib_path.parent() {
                            std::fs::create_dir_all(parent).ok();
                        }
                        download_file_verified(&client, url, &lib_path, sha1).await.ok();
                    }
                }
            }
        }
        
        if idx % 10 == 0 {
            app.emit("install_progress", InstallProgress {
                stage: "Downloading libraries".to_string(),
                progress,
                current_file: lib["name"].as_str().map(String::from),
                total_files: Some(total_libs),
                downloaded_files: Some(idx as u32),
                speed_mbps: None,
            }).ok();
        }
    }
    
    app.emit("install_progress", InstallProgress {
        stage: "Downloading assets".to_string(),
        progress: 70.0,
        current_file: None,
        total_files: None,
        downloaded_files: None,
        speed_mbps: None,
    }).ok();
    
    // Download assets
    if let Some(asset_index) = version_json.get("assetIndex") {
        let asset_index_url = asset_index["url"].as_str().unwrap_or("");
        let asset_index_id = asset_index["id"].as_str().unwrap_or(&version_id);
        
        let indexes_dir = game_dir.join("assets").join("indexes");
        std::fs::create_dir_all(&indexes_dir).ok();
        
        let asset_index_path = indexes_dir.join(format!("{}.json", asset_index_id));
        
        let asset_manifest: serde_json::Value = client.get(asset_index_url)
            .send().await.map_err(|e| e.to_string())?
            .json().await.map_err(|e| e.to_string())?;
        
        std::fs::write(&asset_index_path, serde_json::to_string(&asset_manifest).unwrap_or_default()).ok();
        
        // Download assets concurrently in batches
        if let Some(objects) = asset_manifest["objects"].as_object() {
            let objects_dir = game_dir.join("assets").join("objects");
            let total_assets = objects.len() as u32;
            let mut downloaded = 0u32;
            
            for (name, obj) in objects.iter().take(500) { // limit for large packs
                let hash = obj["hash"].as_str().unwrap_or("");
                if hash.len() >= 2 {
                    let prefix = &hash[..2];
                    let obj_dir = objects_dir.join(prefix);
                    let obj_path = obj_dir.join(hash);
                    
                    if !obj_path.exists() {
                        std::fs::create_dir_all(&obj_dir).ok();
                        let url = format!("https://resources.download.minecraft.net/{}/{}", prefix, hash);
                        download_file_verified(&client, &url, &obj_path, hash).await.ok();
                    }
                    downloaded += 1;
                    
                    if downloaded % 50 == 0 {
                        app.emit("install_progress", InstallProgress {
                            stage: "Downloading assets".to_string(),
                            progress: 70.0 + (downloaded as f32 / total_assets as f32) * 25.0,
                            current_file: Some(name.clone()),
                            total_files: Some(total_assets),
                            downloaded_files: Some(downloaded),
                            speed_mbps: None,
                        }).ok();
                    }
                }
            }
        }
    }
    
    app.emit("install_progress", InstallProgress {
        stage: "Installation complete".to_string(),
        progress: 100.0,
        current_file: None,
        total_files: None,
        downloaded_files: None,
        speed_mbps: None,
    }).ok();
    
    Ok(true)
}

async fn download_file_verified(
    client: &reqwest::Client,
    url: &str,
    path: &PathBuf,
    expected_sha1: &str,
) -> Result<()> {
    if path.exists() && !expected_sha1.is_empty() {
        let content = std::fs::read(path)?;
        let hash = sha1_hash(&content);
        if hash == expected_sha1 {
            return Ok(());
        }
    }
    
    let bytes = client.get(url).send().await?.bytes().await?;
    
    if !expected_sha1.is_empty() {
        let hash = sha1_hash(&bytes);
        if hash != expected_sha1 {
            return Err(anyhow::anyhow!("SHA1 mismatch for {}", url));
        }
    }
    
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, &bytes)?;
    
    Ok(())
}

fn sha1_hash(data: &[u8]) -> String {
    use sha1::{Sha1, Digest};
    let mut hasher = Sha1::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

#[tauri::command]
pub async fn launch_minecraft(
    app: AppHandle,
    profile_id: String,
    account_id: String,
) -> Result<LaunchResult, String> {
    let db = app.state::<Database>();
    
    // Get profile
    let (version, loader, java_path, min_ram, max_ram, java_args, game_dir_opt) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT version, loader, java_path, min_ram, max_ram, java_args, game_dir FROM profiles WHERE id = ?1",
            rusqlite::params![profile_id],
            |row| Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, i32>(3)?,
                row.get::<_, i32>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        ).map_err(|e| e.to_string())?
    };
    
    // Get account
    let (username, uuid, access_token, account_type) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT username, uuid, access_token, account_type FROM accounts WHERE id = ?1",
            rusqlite::params![account_id],
            |row| Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        ).map_err(|e| e.to_string())?
    };
    
    let game_dir = match game_dir_opt {
        Some(d) => PathBuf::from(d),
        None => get_game_dir(&app),
    };
    
    let version_dir = game_dir.join("versions").join(&version);
    let version_json_path = version_dir.join(format!("{}.json", version));
    
    if !version_json_path.exists() {
        return Ok(LaunchResult {
            success: false,
            pid: None,
            error: Some(format!("Version {} is not installed", version)),
        });
    }
    
    let version_json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&version_json_path).map_err(|e| e.to_string())?
    ).map_err(|e| e.to_string())?;
    
    // Find Java
    let java_exe = find_java_executable(&java_path, &version);
    
    // Build classpath
    let classpath = build_classpath(&game_dir, &version_json, &version);
    
    // Build arguments
    let natives_dir = game_dir.join("natives").join(&version);
    std::fs::create_dir_all(&natives_dir).ok();
    
    let assets_dir = game_dir.join("assets");
    let asset_index = version_json["assetIndex"]["id"].as_str().unwrap_or(&version);
    
    let (mc_access_token, mc_uuid) = match account_type.as_str() {
        "offline" => ("0".to_string(), uuid.clone()),
        _ => (access_token.unwrap_or_else(|| "0".to_string()), uuid.clone()),
    };
    
    let main_class = version_json["mainClass"].as_str().unwrap_or("net.minecraft.client.main.Main");
    
    let mut cmd = std::process::Command::new(&java_exe);
    
    // JVM arguments
    cmd.arg(format!("-Xms{}m", min_ram));
    cmd.arg(format!("-Xmx{}m", max_ram));
    cmd.arg("-XX:+UseG1GC");
    cmd.arg("-XX:+ParallelRefProcEnabled");
    cmd.arg("-XX:MaxGCPauseMillis=200");
    cmd.arg("-XX:+UnlockExperimentalVMOptions");
    cmd.arg("-XX:+DisableExplicitGC");
    cmd.arg("-XX:+AlwaysPreTouch");
    cmd.arg("-XX:G1NewSizePercent=30");
    cmd.arg("-XX:G1MaxNewSizePercent=40");
    cmd.arg("-XX:G1HeapRegionSize=8M");
    cmd.arg("-XX:G1ReservePercent=20");
    cmd.arg("-XX:G1HeapWastePercent=5");
    cmd.arg("-XX:G1MixedGCCountTarget=4");
    cmd.arg("-XX:InitiatingHeapOccupancyPercent=15");
    cmd.arg("-XX:G1MixedGCLiveThresholdPercent=90");
    cmd.arg("-XX:G1RSetUpdatingPauseTimePercent=5");
    cmd.arg("-XX:SurvivorRatio=32");
    cmd.arg("-XX:+PerfDisableSharedMem");
    cmd.arg("-XX:MaxTenuringThreshold=1");
    cmd.arg(format!("-Djava.library.path={}", natives_dir.display()));
    cmd.arg(format!("-Dminecraft.launcher.brand=NEXORA"));
    cmd.arg(format!("-Dminecraft.launcher.version=1.0.0"));
    cmd.arg("-cp").arg(&classpath);
    cmd.arg(main_class);
    
    // Game arguments
    let game_args: Vec<String> = vec![
        "--username".into(), username.clone(),
        "--version".into(), version.clone(),
        "--gameDir".into(), game_dir.to_string_lossy().to_string(),
        "--assetsDir".into(), assets_dir.to_string_lossy().to_string(),
        "--assetIndex".into(), asset_index.to_string(),
        "--uuid".into(), mc_uuid.clone(),
        "--accessToken".into(), mc_access_token.clone(),
        "--userType".into(), if account_type == "offline" { "legacy".into() } else { "msa".into() },
        "--versionType".into(), "release".into(),
    ];
    cmd.args(&game_args);
    
    cmd.current_dir(&game_dir);
    
    match cmd.spawn() {
        Ok(child) => {
            let pid = child.id();
            
            // Record launch
            {
                let db_conn = db.0.lock().unwrap();
                db_conn.execute(
                    "INSERT INTO launch_history (id, profile_id, version, launched_at) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![
                        uuid::Uuid::new_v4().to_string(),
                        profile_id,
                        version,
                        Utc::now().to_rfc3339()
                    ],
                ).ok();
            }
            
            Ok(LaunchResult { success: true, pid: Some(pid), error: None })
        },
        Err(e) => Ok(LaunchResult {
            success: false,
            pid: None,
            error: Some(format!("Failed to launch Minecraft: {}", e)),
        }),
    }
}

fn find_java_executable(custom_path: &Option<String>, mc_version: &str) -> String {
    if let Some(path) = custom_path {
        if !path.is_empty() {
            return path.clone();
        }
    }
    
    // Try to find Java in common locations
    let java_names = if cfg!(windows) {
        vec!["java.exe", "javaw.exe"]
    } else {
        vec!["java"]
    };
    
    for name in &java_names {
        if let Ok(path) = which::which(name) {
            return path.to_string_lossy().to_string();
        }
    }
    
    if cfg!(windows) {
        "java.exe".to_string()
    } else {
        "java".to_string()
    }
}

fn build_classpath(game_dir: &PathBuf, version_json: &serde_json::Value, version_id: &str) -> String {
    let mut paths = vec![];
    let libraries_dir = game_dir.join("libraries");
    
    if let Some(libs) = version_json["libraries"].as_array() {
        for lib in libs {
            if let Some(artifact) = lib["downloads"]["artifact"].as_object() {
                if let Some(path) = artifact["path"].as_str() {
                    let lib_path = libraries_dir.join(path);
                    if lib_path.exists() {
                        paths.push(lib_path.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    
    // Add client JAR
    let client_jar = game_dir.join("versions").join(version_id).join(format!("{}.jar", version_id));
    paths.push(client_jar.to_string_lossy().to_string());
    
    if cfg!(windows) {
        paths.join(";")
    } else {
        paths.join(":")
    }
}

pub fn get_game_dir(app: &AppHandle) -> PathBuf {
    // Check for custom game dir in settings first
    if let Ok(app_data) = app.path().app_data_dir() {
        let default = if cfg!(windows) {
            dirs::data_dir()
                .unwrap_or_else(|| PathBuf::from("C:/Users/User/AppData/Roaming"))
                .join(".minecraft")
        } else if cfg!(target_os = "macos") {
            dirs::home_dir()
                .unwrap_or_default()
                .join("Library/Application Support/minecraft")
        } else {
            dirs::home_dir()
                .unwrap_or_default()
                .join(".minecraft")
        };
        default
    } else {
        PathBuf::from(".minecraft")
    }
}

#[tauri::command]
pub async fn delete_version(app: AppHandle, version_id: String) -> Result<bool, String> {
    let game_dir = get_game_dir(&app);
    let version_dir = game_dir.join("versions").join(&version_id);
    
    if version_dir.exists() {
        std::fs::remove_dir_all(&version_dir).map_err(|e| e.to_string())?;
    }
    
    Ok(true)
}

#[tauri::command]
pub async fn verify_files(app: AppHandle, version_id: String) -> Result<Vec<String>, String> {
    let game_dir = get_game_dir(&app);
    let version_dir = game_dir.join("versions").join(&version_id);
    let version_json_path = version_dir.join(format!("{}.json", version_id));
    
    if !version_json_path.exists() {
        return Err(format!("Version {} not found", version_id));
    }
    
    let version_json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&version_json_path).map_err(|e| e.to_string())?
    ).map_err(|e| e.to_string())?;
    
    let mut missing = vec![];
    
    // Check client JAR
    let client_jar = version_dir.join(format!("{}.jar", version_id));
    if !client_jar.exists() {
        missing.push(format!("Client JAR: {}.jar", version_id));
    } else if let Some(sha1) = version_json["downloads"]["client"]["sha1"].as_str() {
        let content = std::fs::read(&client_jar).unwrap_or_default();
        if sha1_hash(&content) != sha1 {
            missing.push(format!("Client JAR (corrupted): {}.jar", version_id));
        }
    }
    
    Ok(missing)
}

#[tauri::command]
pub async fn get_java_installations(app: AppHandle) -> Result<Vec<JavaInstallation>, String> {
    let mut installations = vec![];
    
    // Check common Java locations on Windows
    if cfg!(windows) {
        let program_files = vec![
            "C:/Program Files/Java",
            "C:/Program Files (x86)/Java", 
            "C:/Program Files/Eclipse Adoptium",
            "C:/Program Files/Microsoft",
            "C:/Program Files/Zulu",
        ];
        
        for base in program_files {
            if let Ok(entries) = std::fs::read_dir(base) {
                for entry in entries.flatten() {
                    let java_exe = entry.path().join("bin").join("java.exe");
                    if java_exe.exists() {
                        let version = get_java_version(&java_exe.to_string_lossy());
                        installations.push(JavaInstallation {
                            path: java_exe.to_string_lossy().to_string(),
                            version: version.unwrap_or_else(|_| "Unknown".to_string()),
                            is_valid: true,
                        });
                    }
                }
            }
        }
    }
    
    // Add system Java
    if let Ok(java) = which::which("java") {
        let version = get_java_version(&java.to_string_lossy()).unwrap_or_else(|_| "Unknown".to_string());
        installations.push(JavaInstallation {
            path: java.to_string_lossy().to_string(),
            version,
            is_valid: true,
        });
    }
    
    Ok(installations)
}

fn get_java_version(java_path: &str) -> Result<String> {
    let output = std::process::Command::new(java_path)
        .arg("-version")
        .output()?;
    
    let stderr = String::from_utf8_lossy(&output.stderr);
    let first_line = stderr.lines().next().unwrap_or("").to_string();
    Ok(first_line)
}

#[tauri::command]
pub async fn install_java(app: AppHandle, java_version: u32) -> Result<bool, String> {
    // For now, direct users to download Java
    let url = match java_version {
        8 => "https://adoptium.net/temurin/releases/?version=8",
        17 => "https://adoptium.net/temurin/releases/?version=17",
        21 => "https://adoptium.net/temurin/releases/?version=21",
        _ => "https://adoptium.net/temurin/releases/",
    };
    
    open::that(url).map_err(|e| e.to_string())?;
    Ok(true)
}
