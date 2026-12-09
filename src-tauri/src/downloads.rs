use tauri::Manager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DownloadProgress {
    pub id: String,
    pub name: String,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub speed_bps: f64,
    pub is_complete: bool,
    pub is_cancelled: bool,
    pub error: Option<String>,
}

pub struct DownloadManager {
    pub downloads: Mutex<HashMap<String, DownloadProgress>>,
    pub cancelled: Mutex<std::collections::HashSet<String>>,
}

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            downloads: Mutex::new(HashMap::new()),
            cancelled: Mutex::new(std::collections::HashSet::new()),
        }
    }
}

#[tauri::command]
pub async fn get_download_progress(
    app: tauri::AppHandle,
) -> Result<Vec<DownloadProgress>, String> {
    if let Some(manager) = app.try_state::<DownloadManager>() {
        let downloads = manager.downloads.lock().unwrap();
        Ok(downloads.values().cloned().collect())
    } else {
        Ok(vec![])
    }
}

#[tauri::command]
pub async fn cancel_download(
    app: tauri::AppHandle,
    download_id: String,
) -> Result<bool, String> {
    if let Some(manager) = app.try_state::<DownloadManager>() {
        let mut cancelled = manager.cancelled.lock().unwrap();
        cancelled.insert(download_id);
        Ok(true)
    } else {
        Ok(false)
    }
}
