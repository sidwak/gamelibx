use crate::models::UserData;

mod file_service;

pub fn get_database() -> Result<UserData, String> {
    let raw_json_db = file_service::read_file_to_string()
        .map_err(|error| format!("failed to read main database file error: {error}"))?;
    serde_json::from_str(raw_json_db.trim())
        .map_err(|error| format!("failed to deserialize error: {error}"))
}

pub fn set_database(db: &UserData) -> Result<(), String> {
    let raw_json_db = serde_json::to_string_pretty(db)
        .map_err(|error| format!("failed to serialize error: {error}"))?;
    file_service::write_string_to_file(&raw_json_db.trim())
        .map_err(|error| format!("failed to write main database file error: {error}"))
}
