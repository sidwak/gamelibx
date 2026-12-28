use std::fs;

//const MAIN_DB_PATH: &str = r#"F:\dev\rust_projects\gamelibx\data.json"#;
const MAIN_DB_PATH: &str = r#"F:\dev\rust_projects\gamelibx\data2.json"#;

pub fn read_file_to_string() -> Result<String, std::io::Error> {
    fs::read_to_string(MAIN_DB_PATH)
}

pub fn write_string_to_file(raw_db: &str) -> Result<(), std::io::Error> {
    fs::write(MAIN_DB_PATH, raw_db)
}
