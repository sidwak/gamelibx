use crate::models::{ComputedSessions, Session, UserData};
use std::{
    collections::HashMap,
    io::{self, Write},
};

mod database;
mod stats;

pub fn initialize_library() {
    let mut db = database::get_database().expect("Userdata DB variable initialization failed");
    //println!("library {:#?}", db);
    print_library(&db);

    let stats_data = stats::compute_stats(&db).expect("the stats var should be initialized here");

    stats::print_stats(&stats_data);

    /* let dummmy_session = Session {
        game: "120a8501a3".to_string(),
        start: 0.2,
        end: 0.4,
    };

    db.sessions.push(dummmy_session);

    if let Ok(()) = database::set_database(&db) {
        println!("Successful database write");
    } */
}

fn print_library(all_data: &UserData) {
    let number_of_games = all_data.games.len();
    println!("\nYou have {number_of_games} games in your library");
    for (i, val) in all_data.games.iter().enumerate() {
        let game_indx = i + 1;
        let game_name = &val.name;
        println!("{game_indx}. {game_name}");
    }
}

fn add_game() {}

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
