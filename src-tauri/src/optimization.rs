use serde::{Deserialize, Serialize};
use tauri::AppHandle;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OptimizationMod {
    pub project_id: String,
    pub name: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub is_available: bool,
    pub available_version: Option<String>,
    pub category: String,
    pub loaders: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OptimizationProfile {
    pub name: String,
    pub description: String,
    pub mods: Vec<String>,
}

// Known optimization mods by Modrinth slug
const OPTIMIZATION_MODS: &[(&str, &str, &str)] = &[
    // (slug, display_name, category)
    ("sodium", "Sodium", "rendering"),
    ("lithium", "Lithium", "general"),
    ("ferrite-core", "FerriteCore", "memory"),
    ("immediatelyfast", "ImmediatelyFast", "rendering"),
    ("entity-culling-fabric-forge", "Entity Culling", "rendering"),
    ("modernfix", "ModernFix", "general"),
    ("more-culling", "More Culling", "rendering"),
    ("enhanced-block-entities", "Enhanced Block Entities", "rendering"),
    ("indium", "Indium", "rendering"),
    ("starlight", "Starlight", "lighting"),
    ("c2me-fabric", "C2ME", "world"),
    ("lazydfu", "LazyDFU", "startup"),
    ("dynamic-fps", "Dynamic FPS", "performance"),
    ("fastload", "FastLoad", "startup"),
    ("noxesium", "Noxesium", "rendering"),
    ("nvidium", "Nvidium", "rendering"),
    ("chunks-fade-in", "Chunks Fade In", "visual"),
    ("clumps", "Clumps", "entity"),
    ("bad-packets", "Bad Packets", "network"),
    ("fabric-api", "Fabric API", "api"),
];

#[derive(Debug, Serialize, Deserialize)]
pub struct OptimizationResult {
    pub mods: Vec<OptimizationMod>,
    pub profile_name: String,
    pub profile_description: String,
}

#[tauri::command]
pub async fn get_optimization_mods(
    mc_version: String,
    loader: String,
    profile: Option<String>,
) -> Result<OptimizationResult, String> {
    let client = reqwest::Client::new();
    let profile_name = profile.clone().unwrap_or_else(|| "BALANCED".to_string());
    
    let selected_slugs = match profile_name.as_str() {
        "MAX_FPS" => vec![
            "sodium", "lithium", "ferrite-core", "immediatelyfast",
            "entity-culling-fabric-forge", "modernfix", "more-culling",
            "enhanced-block-entities", "starlight", "c2me-fabric",
            "lazydfu", "dynamic-fps", "nvidium",
        ],
        "BALANCED" => vec![
            "sodium", "lithium", "ferrite-core", "immediatelyfast",
            "entity-culling-fabric-forge", "modernfix", "more-culling",
            "lazydfu", "dynamic-fps",
        ],
        "QUALITY" => vec![
            "sodium", "lithium", "ferrite-core", "immediatelyfast",
            "entity-culling-fabric-forge", "lazydfu",
        ],
        "LOW_END" => vec![
            "sodium", "lithium", "ferrite-core", "lazydfu",
            "dynamic-fps", "fastload",
        ],
        _ => vec![
            "sodium", "lithium", "ferrite-core", "immediatelyfast",
            "entity-culling-fabric-forge", "modernfix",
        ],
    };
    
    // Add Fabric API if using Fabric
    let mut slugs = selected_slugs.clone();
    if loader == "fabric" && !slugs.contains(&"fabric-api") {
        slugs.push("fabric-api");
    }
    
    let mut mods = vec![];
    
    for slug in &slugs {
        // Find matching display info
        let (_, display_name, category) = OPTIMIZATION_MODS.iter()
            .find(|(s, _, _)| s == slug)
            .copied()
            .unwrap_or((slug, slug, "general"));
        
        // Check availability on Modrinth
        let url = format!(
            "{}/project/{}/version?loaders=[\"{}\"]&game_versions=[\"{}\"]",
            MODRINTH_API, slug, loader, mc_version
        );
        
        let (is_available, available_version, icon_url, downloads) = match client.get(&url)
            .header("User-Agent", "NEXORA-Launcher/1.0.0")
            .send().await
        {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(versions) => {
                        if let Some(first) = versions.as_array().and_then(|a| a.first()) {
                            let ver = first["version_number"].as_str().map(String::from);
                            (true, ver, None::<String>, 0u64)
                        } else {
                            (false, None, None::<String>, 0u64)
                        }
                    },
                    Err(_) => (false, None, None::<String>, 0u64),
                }
            },
            Err(_) => (false, None, None::<String>, 0u64),
        };
        
        // Get project info for icon
        let (final_icon, final_downloads) = if is_available {
            match client.get(format!("{}/project/{}", MODRINTH_API, slug))
                .header("User-Agent", "NEXORA-Launcher/1.0.0")
                .send().await
            {
                Ok(resp) => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(proj) => (
                            proj["icon_url"].as_str().map(String::from),
                            proj["downloads"].as_u64().unwrap_or(0),
                        ),
                        Err(_) => (None, 0),
                    }
                },
                Err(_) => (None, 0),
            }
        } else {
            (None, 0)
        };
        
        let description = match *slug {
            "sodium" => "Modern rendering engine that dramatically improves frame rates.",
            "lithium" => "General-purpose optimization mod that makes the game run faster.",
            "ferrite-core" => "Memory usage optimizations to reduce RAM consumption.",
            "immediatelyfast" => "Speed up immediate mode rendering in Minecraft.",
            "entity-culling-fabric-forge" => "Async backport of frustum culling for entities.",
            "modernfix" => "Modernizes performance-critical parts of the game.",
            "more-culling" => "Uses culling logic to skip rendering blocks that aren't visible.",
            "enhanced-block-entities" => "Render block entities much faster using baked block models.",
            "starlight" => "Rewrites the light engine to fix lighting performance and lag spikes.",
            "c2me-fabric" => "Improve the performance of chunk generation and loading.",
            "lazydfu" => "Makes the DFU (DataFixerUpper) initialization lazy.",
            "dynamic-fps" => "Reduces FPS when the game is unfocused to save resources.",
            "fastload" => "Modifies the Minecraft loading sequences to be faster.",
            "fabric-api" => "Essential hooks and APIs for Fabric mods.",
            "nvidium" => "NVIDIA-exclusive rendering optimizations using meshlets.",
            _ => "Performance optimization mod.",
        };
        
        mods.push(OptimizationMod {
            project_id: slug.to_string(),
            name: display_name.to_string(),
            description: description.to_string(),
            icon_url: final_icon,
            downloads: final_downloads,
            is_available,
            available_version,
            category: category.to_string(),
            loaders: if *slug == "nvidium" {
                vec!["fabric".to_string()]
            } else {
                vec!["fabric".to_string(), "quilt".to_string()]
            },
        });
    }
    
    let profile_description = match profile_name.as_str() {
        "MAX_FPS" => "Maximum performance profile. Best for competitive gameplay and high-spec machines.",
        "BALANCED" => "Balanced performance and stability. Good for most players.",
        "QUALITY" => "Quality-focused optimizations. Minimal impact on game behavior.",
        "LOW_END" => "Optimized for low-end hardware. Prioritizes stability over features.",
        _ => "Custom optimization profile.",
    };
    
    Ok(OptimizationResult {
        mods,
        profile_name,
        profile_description: profile_description.to_string(),
    })
}

#[tauri::command]
pub async fn install_optimization_pack(
    app: AppHandle,
    profile_id: String,
    mc_version: String,
    loader: String,
    mod_slugs: Vec<String>,
) -> Result<serde_json::Value, String> {
    let mut installed = vec![];
    let mut failed = vec![];
    
    for slug in &mod_slugs {
        match crate::mods::install_mod(
            app.clone(),
            profile_id.clone(),
            slug.clone(),
            None,
            mc_version.clone(),
            loader.clone(),
            None,
        ).await {
            Ok(m) => installed.push(m.name),
            Err(e) => failed.push(serde_json::json!({
                "slug": slug,
                "error": e
            })),
        }
    }
    
    Ok(serde_json::json!({
        "installed": installed,
        "failed": failed,
        "total_installed": installed.len(),
        "total_failed": failed.len()
    }))
}
