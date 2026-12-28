use crate::models::UserData;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn find_data_file() -> Result<PathBuf, String> {
    if let Ok(path) = env::var("GAMELIBX_DATA") {
        if !path.trim().is_empty() {
            return Ok(PathBuf::from(path));
        }
    }

    let current = env::current_dir()
        .map_err(|error| format!("Failed to determine current directory: {error}"))?
        .join("data.json");
    if current.is_file() {
        return Ok(current);
    }

    if let Ok(executable) = env::current_exe() {
        if let Some(executable_dir) = executable.parent() {
            let nearby = executable_dir.join("data.json");
            if nearby.is_file() {
                return Ok(nearby);
            }
            if let Some(project_dir) = executable_dir.parent() {
                let project_data = project_dir.join("data.json");
                if project_data.is_file() {
                    return Ok(project_data);
                }
            }
        }
    }

    Ok(current)
}

pub fn read_user_data(path: &Path) -> Result<UserData, String> {
    let raw = fs::read_to_string(path)
        .map_err(|error| format!("Failed to read {}: {error}", path.display()))?;
    serde_json::from_str(raw.trim())
        .map_err(|error| format!("Failed to parse {} as JSON: {error}", path.display()))
}

pub fn save_user_data(path: &Path, data: &UserData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data)
        .map_err(|error| format!("Failed to serialize data: {error}"))?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create {}: {error}", parent.display()))?;
    }

    fs::write(path, format!("{json}\n"))
        .map_err(|error| format!("Failed to write {}: {error}", path.display()))?;
    println!("Saved to {}", path.display());
    Ok(())
}
