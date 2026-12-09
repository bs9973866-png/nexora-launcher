use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use uuid::Uuid;
use crate::database::Database;
use rusqlite::params;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Account {
    pub id: String,
    pub account_type: String,
    pub username: String,
    pub uuid: String,
    pub is_active: bool,
    pub skin_url: Option<String>,
    pub cape_url: Option<String>,
    pub email: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResult {
    pub success: bool,
    pub account: Option<Account>,
    pub error: Option<String>,
    pub auth_url: Option<String>,
}

// Microsoft OAuth constants
/// Azure AD application (client) ID. Register your own app (see README) and set
/// NEXORA_MS_CLIENT_ID at build time. The app must be approved for the Minecraft API.
fn ms_client_id() -> &'static str {
    option_env!("NEXORA_MS_CLIENT_ID").unwrap_or("")
}
const MS_REDIRECT_URI: &str = "https://login.live.com/oauth20_desktop.srf";
const MS_SCOPE: &str = "XboxLive.signin offline_access";

#[tauri::command]
pub async fn microsoft_auth_start() -> Result<AuthResult, String> {
    if ms_client_id().is_empty() {
        return Ok(AuthResult { success: false, account: None, auth_url: None,
            error: Some("Microsoft login is not configured: set NEXORA_MS_CLIENT_ID at build time (see README).".into()) });
    }
    let auth_url = format!(
        "https://login.live.com/oauth20_authorize.srf?client_id={}&response_type=code&redirect_uri={}&scope={}&prompt=select_account",
        ms_client_id(),
        urlencoding::encode(MS_REDIRECT_URI),
        urlencoding::encode(MS_SCOPE)
    );
    
    Ok(AuthResult {
        success: true,
        account: None,
        error: None,
        auth_url: Some(auth_url),
    })
}

#[tauri::command]
pub async fn microsoft_auth_complete(
    app: AppHandle,
    code: String,
) -> Result<AuthResult, String> {
    let db = app.state::<Database>();
    
    match complete_microsoft_auth(&code, &db).await {
        Ok(account) => Ok(AuthResult {
            success: true,
            account: Some(account),
            error: None,
            auth_url: None,
        }),
        Err(e) => Ok(AuthResult {
            success: false,
            account: None,
            error: Some(e.to_string()),
            auth_url: None,
        }),
    }
}

async fn complete_microsoft_auth(code: &str, db: &State<'_, Database>) -> Result<Account> {
    let client = reqwest::Client::new();
    
    // Step 1: Exchange code for MS token
    let ms_token_resp = client.post("https://login.live.com/oauth20_token.srf")
        .form(&[
            ("client_id", ms_client_id()),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", MS_REDIRECT_URI),
        ])
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let ms_access_token = ms_token_resp["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No access token in MS response"))?;
    let ms_refresh_token = ms_token_resp["refresh_token"]
        .as_str()
        .unwrap_or("")
        .to_string();
    
    // Step 2: Authenticate with Xbox Live
    let xbl_resp = client.post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&serde_json::json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={}", ms_access_token)
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }))
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let xbl_token = xbl_resp["Token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No XBL token"))?;
    let userhash = xbl_resp["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No userhash"))?;
    
    // Step 3: Get XSTS token
    let xsts_resp = client.post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&serde_json::json!({
            "Properties": {
                "SandboxId": "RETAIL",
                "UserTokens": [xbl_token]
            },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }))
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let xsts_token = xsts_resp["Token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No XSTS token - account may not have Xbox Live"))?;
    
    // Step 4: Authenticate with Minecraft
    let mc_auth_resp = client.post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&serde_json::json!({
            "identityToken": format!("XBL3.0 x={};{}", userhash, xsts_token)
        }))
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let mc_access_token = mc_auth_resp["access_token"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No Minecraft access token"))?;
    
    // Step 5: Check ownership
    let entitlements = client.get("https://api.minecraftservices.com/entitlements/mcstore")
        .bearer_auth(mc_access_token)
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let items = entitlements["items"].as_array()
        .ok_or_else(|| anyhow::anyhow!("Cannot verify Minecraft ownership"))?;
    
    if items.is_empty() {
        return Err(anyhow::anyhow!("This Microsoft account does not own Minecraft Java Edition"));
    }
    
    // Step 6: Get profile
    let profile_resp = client.get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(mc_access_token)
        .send()
        .await?
        .json::<serde_json::Value>()
        .await?;
    
    let mc_uuid = profile_resp["id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No UUID in profile"))?;
    let mc_username = profile_resp["name"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No username in profile"))?;
    
    let skin_url = profile_resp["skins"]
        .as_array()
        .and_then(|s| s.iter().find(|s| s["state"] == "ACTIVE"))
        .and_then(|s| s["url"].as_str())
        .map(String::from);
    
    let cape_url = profile_resp["capes"]
        .as_array()
        .and_then(|c| c.iter().find(|c| c["state"] == "ACTIVE"))
        .and_then(|c| c["url"].as_str())
        .map(String::from);
    
    let now = Utc::now().to_rfc3339();
    let account_id = Uuid::new_v4().to_string();
    
    // Store securely
    let stored_uuid = format!("{}-{}-{}-{}-{}", &mc_uuid[0..8], &mc_uuid[8..12], &mc_uuid[12..16], &mc_uuid[16..20], &mc_uuid[20..]);
    
    {
        let db_conn = db.0.lock().unwrap();
        db_conn.execute(
            "INSERT OR REPLACE INTO accounts (id, account_type, username, uuid, access_token, refresh_token, is_active, skin_url, cape_url, created_at, updated_at)
             VALUES (?1, 'microsoft', ?2, ?3, ?4, ?5, 0, ?6, ?7, ?8, ?8)",
            params![
                account_id,
                mc_username,
                stored_uuid,
                mc_access_token,
                ms_refresh_token,
                skin_url,
                cape_url,
                now,
            ],
        )?;
        
        // Set as active
        db_conn.execute("UPDATE accounts SET is_active = 0", [])?;
        db_conn.execute("UPDATE accounts SET is_active = 1 WHERE id = ?1", params![account_id])?;
    }
    
    Ok(Account {
        id: account_id,
        account_type: "microsoft".to_string(),
        username: mc_username.to_string(),
        uuid: stored_uuid,
        is_active: true,
        skin_url,
        cape_url,
        email: None,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub async fn elyby_login(
    app: AppHandle,
    username: String,
    password: String,
) -> Result<AuthResult, String> {
    let db = app.state::<Database>();
    let client = reqwest::Client::new();
    
    // Ely.by uses Authlib-compatible API
    let auth_resp = client.post("https://authserver.ely.by/auth/authenticate")
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "clientToken": Uuid::new_v4().to_string(),
            "requestUser": true,
            "agent": {
                "name": "Minecraft",
                "version": 1
            }
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<serde_json::Value>()
        .await
        .map_err(|e| e.to_string())?;
    
    if auth_resp.get("error").is_some() {
        return Ok(AuthResult {
            success: false,
            account: None,
            error: Some(auth_resp["errorMessage"].as_str().unwrap_or("Authentication failed").to_string()),
            auth_url: None,
        });
    }
    
    let access_token = auth_resp["accessToken"].as_str().unwrap_or("").to_string();
    let client_token = auth_resp["clientToken"].as_str().unwrap_or("").to_string();
    let mc_uuid = auth_resp["selectedProfile"]["id"].as_str().unwrap_or("").to_string();
    let mc_username = auth_resp["selectedProfile"]["name"].as_str().unwrap_or(&username).to_string();
    
    // Format UUID
    let formatted_uuid = if mc_uuid.len() == 32 {
        format!("{}-{}-{}-{}-{}", &mc_uuid[0..8], &mc_uuid[8..12], &mc_uuid[12..16], &mc_uuid[16..20], &mc_uuid[20..])
    } else {
        mc_uuid.clone()
    };
    
    let skin_url = if !mc_username.is_empty() {
        Some(format!("http://skinsystem.ely.by/skins/{}.png", mc_username))
    } else { None };
    
    let now = Utc::now().to_rfc3339();
    let account_id = Uuid::new_v4().to_string();
    
    {
        let db_conn = db.0.lock().unwrap();
        db_conn.execute("UPDATE accounts SET is_active = 0", []).map_err(|e| e.to_string())?;
        db_conn.execute(
            "INSERT OR REPLACE INTO accounts (id, account_type, username, uuid, access_token, client_token, is_active, skin_url, created_at, updated_at)
             VALUES (?1, 'elyby', ?2, ?3, ?4, ?5, 1, ?6, ?7, ?7)",
            params![account_id, mc_username, formatted_uuid, access_token, client_token, skin_url, now],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(AuthResult {
        success: true,
        account: Some(Account {
            id: account_id,
            account_type: "elyby".to_string(),
            username: mc_username,
            uuid: formatted_uuid,
            is_active: true,
            skin_url,
            cape_url: None,
            email: Some(username),
            created_at: now.clone(),
            updated_at: now,
        }),
        error: None,
        auth_url: None,
    })
}

#[tauri::command]
pub async fn offline_login(
    app: AppHandle,
    username: String,
    skin_path: Option<String>,
) -> Result<AuthResult, String> {
    if username.len() < 3 || username.len() > 16 {
        return Ok(AuthResult {
            success: false,
            account: None,
            error: Some("Username must be 3-16 characters".to_string()),
            auth_url: None,
        });
    }
    
    if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Ok(AuthResult {
            success: false,
            account: None,
            error: Some("Username can only contain letters, numbers, and underscores".to_string()),
            auth_url: None,
        });
    }
    
    let db = app.state::<Database>();
    
    // Generate offline UUID (same algorithm as Minecraft)
    let offline_uuid = generate_offline_uuid(&username);
    let now = Utc::now().to_rfc3339();
    let account_id = Uuid::new_v4().to_string();
    
    {
        let db_conn = db.0.lock().unwrap();
        db_conn.execute("UPDATE accounts SET is_active = 0", []).map_err(|e| e.to_string())?;
        db_conn.execute(
            "INSERT OR REPLACE INTO accounts (id, account_type, username, uuid, is_active, skin_url, created_at, updated_at)
             VALUES (?1, 'offline', ?2, ?3, 1, ?4, ?5, ?5)",
            params![account_id, username, offline_uuid, skin_path, now],
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(AuthResult {
        success: true,
        account: Some(Account {
            id: account_id,
            account_type: "offline".to_string(),
            username,
            uuid: offline_uuid,
            is_active: true,
            skin_url: skin_path,
            cape_url: None,
            email: None,
            created_at: now.clone(),
            updated_at: now,
        }),
        error: None,
        auth_url: None,
    })
}

fn generate_offline_uuid(username: &str) -> String {
    // Minecraft offline UUID algorithm: UUID v3 with DNS namespace
    let name = format!("OfflinePlayer:{}", username);
    let hash = md5::compute(name.as_bytes());
    let mut bytes = hash.0;
    
    // Set version 3
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    // Set variant
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5],
        bytes[6], bytes[7],
        bytes[8], bytes[9],
        bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    )
}

#[tauri::command]
pub async fn get_accounts(app: AppHandle) -> Result<Vec<Account>, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    let mut stmt = db_conn.prepare(
        "SELECT id, account_type, username, uuid, is_active, skin_url, cape_url, email, created_at, updated_at FROM accounts ORDER BY is_active DESC, created_at DESC"
    ).map_err(|e| e.to_string())?;
    
    let accounts = stmt.query_map([], |row| {
        Ok(Account {
            id: row.get(0)?,
            account_type: row.get(1)?,
            username: row.get(2)?,
            uuid: row.get(3)?,
            is_active: row.get::<_, i32>(4)? == 1,
            skin_url: row.get(5)?,
            cape_url: row.get(6)?,
            email: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    })
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect();
    
    Ok(accounts)
}

#[tauri::command]
pub async fn set_active_account(app: AppHandle, account_id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    db_conn.execute("UPDATE accounts SET is_active = 0", []).map_err(|e| e.to_string())?;
    db_conn.execute("UPDATE accounts SET is_active = 1 WHERE id = ?1", params![account_id])
        .map_err(|e| e.to_string())?;
    
    Ok(true)
}

#[tauri::command]
pub async fn logout_account(app: AppHandle, account_id: String) -> Result<bool, String> {
    let db = app.state::<Database>();
    let db_conn = db.0.lock().unwrap();
    
    db_conn.execute("DELETE FROM accounts WHERE id = ?1", params![account_id])
        .map_err(|e| e.to_string())?;
    
    // Set another account as active if available
    let count: i32 = db_conn.query_row("SELECT COUNT(*) FROM accounts WHERE is_active = 0", [], |r| r.get(0))
        .unwrap_or(0);
    
    if count > 0 {
        db_conn.execute(
            "UPDATE accounts SET is_active = 1 WHERE id = (SELECT id FROM accounts LIMIT 1)",
            []
        ).ok();
    }
    
    Ok(true)
}

#[tauri::command]
pub async fn refresh_account(app: AppHandle, account_id: String) -> Result<AuthResult, String> {
    let db = app.state::<Database>();
    
    let (account_type, refresh_token, client_token) = {
        let db_conn = db.0.lock().unwrap();
        db_conn.query_row(
            "SELECT account_type, refresh_token, client_token FROM accounts WHERE id = ?1",
            params![account_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?, row.get::<_, Option<String>>(2)?))
        ).map_err(|e| e.to_string())?
    };
    
    match account_type.as_str() {
        "microsoft" => {
            if let Some(refresh) = refresh_token {
                let client = reqwest::Client::new();
                let resp = client.post("https://login.live.com/oauth20_token.srf")
                    .form(&[
                        ("client_id", ms_client_id()),
                        ("refresh_token", &refresh),
                        ("grant_type", "refresh_token"),
                    ])
                    .send()
                    .await.map_err(|e| e.to_string())?
                    .json::<serde_json::Value>()
                    .await.map_err(|e| e.to_string())?;
                
                if resp["access_token"].is_string() {
                    let db_conn = db.0.lock().unwrap();
                    db_conn.execute(
                        "UPDATE accounts SET refresh_token = ?1, updated_at = ?2 WHERE id = ?3",
                        params![resp["refresh_token"].as_str(), Utc::now().to_rfc3339(), account_id]
                    ).ok();
                    
                    return Ok(AuthResult { success: true, account: None, error: None, auth_url: None });
                }
            }
            Ok(AuthResult { success: false, account: None, error: Some("Token refresh failed".to_string()), auth_url: None })
        },
        _ => Ok(AuthResult { success: true, account: None, error: None, auth_url: None }),
    }
}
