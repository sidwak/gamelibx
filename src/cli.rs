use std::io;

use crate::lib_service;

pub fn run_app() -> Result<(), String> {
    let mut db = lib_service::initialize_library()?;
    let stats_db =
        lib_service::calculate_stats(&db).expect("stats data should be initialized here");

    loop {
        print_commands();
        let userin = take_input()?;

        println!("\nYour input: {userin}");

        match userin.as_str() {
            "games" => lib_service::print_library(&db),
            "add" => lib_service::add_game(&mut db)?,
            "remove" => lib_service::remove_game(),
            "launch" => lib_service::launch_game(),
            "stats" => lib_service::print_statistics(&stats_db),
            "quit" => break,
            _ => {
                println!("\nInvalid input, try again...");
            }
        }
    }
    Ok(())
}

fn take_input() -> Result<String, String> {
    let mut userin = String::new();

    io::stdin()
        .read_line(&mut userin)
        .map_err(|error| format!("Failed taking input because of error: {error}"))?;

    Ok(userin.trim().to_string())
}

fn print_commands() {
    println!("\nWelcome to GameLibX");
    println!("Commands:");
    println!("  games  - Show the game library");
    println!("  stats  - Show playtime statistics");
    println!("  add    - Add a game");
    println!("  remove - Remove a game");
    println!("  quit   - Exit");
}
