use crate::models::{ComputedSessions, Game, UserData};
use std::{
    collections::HashMap,
    io::{self, Write},
};

mod database;
mod stats;

pub fn initialize_library() -> Result<UserData, String> {
    let db = database::get_database()?;
    //println!("library {:#?}", db);
    print_library(&db);
    calculate_stats(&db)?;

    /* let dummmy_session = Session {
        game: "120a8501a3".to_string(),
        start: 0.2,
        end: 0.4,
    };

    db.sessions.push(dummmy_session);

    if let Ok(()) = database::set_database(&db) {
        println!("Successful database write");
    } */
    Ok(db)
}

pub fn calculate_stats(db: &UserData) -> Result<HashMap<String, ComputedSessions>, String> {
    Ok(stats::compute_stats(db).expect("the stats var should be initialized here"))
}

pub fn print_library(all_data: &UserData) {
    let number_of_games = all_data.games.len();
    println!("\n----------GAME LIBRARY----------:");
    println!("\nYou have {number_of_games} games in your library");
    for (i, val) in all_data.games.iter().enumerate() {
        let game_indx = i + 1;
        let game_name = &val.name;
        println!("{game_indx}. {game_name}");
    }
}

pub fn print_statistics(stats_db: &HashMap<String, ComputedSessions>) {
    stats::print_stats(stats_db);
}

pub fn add_game(all_data: &mut UserData) -> Result<(), String> {
    println!("\n----------ADD GAME----------:");
    let game_name = read_input("Game name")?;
    if game_name.is_empty() {
        return Err("Game name cannot be empty".to_string());
    }
    let exe_path = read_input("Executable path")?;
    if exe_path.is_empty() {
        return Err("Executable path cannotb empty".to_string());
    }
    let args = read_input("Arguments (optional)")?;
    let cover_path = read_input("Cover image path")?;
    let id = generate_unique_id(all_data);
    let cover = if cover_path.is_empty() {
        String::from("NA")
    } else {
        //crate::cover::copy_cover_image(&cover_path, data_path, &id)?
        String::new()
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);

    all_data.games.push(Game {
        id,
        name: game_name,
        path: exe_path,
        args,
        added: now,
        cover,
    });
    println!("Game added.");
    Ok(())
}

pub fn remove_game() {
    println!("\n----------REMOVE GAME----------:");
}

pub fn launch_game() {
    println!("\n----------LAUNCH GAME----------:");
}

fn read_input(prompt: &str) -> Result<String, String> {
    let mut user_input: String = String::new();
    print!("{prompt}: ");
    io::stdout()
        .flush()
        .map_err(|error| format!("Failed to flush stdout error: {error}"))?;
    io::stdin()
        .read_line(&mut user_input)
        .map_err(|error| format!("Failed taking user input for {prompt} error {error}"))?;
    Ok(user_input.trim().to_string())
}

fn generate_unique_id(data: &UserData) -> String {
    loop {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let id = format!("{nanos:x}");
        let id = &id[..id.len().min(10)];
        if data.games.iter().all(|game| game.id != id) {
            return id.to_string();
        }
    }
}
