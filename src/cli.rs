use std::io;

use crate::lib_service;

pub fn run_app() -> Result<(), String> {
    lib_service::initialize_library();

    loop {
        print_commands();
        let userin = take_input()?;

        println!("\nYour input: {userin}");

        match userin.as_str() {
            //USERIN_GAMES => print_library(&all_data),
            "add" => println!("\nAdd a new game"),
            _ => {
                println!("\nInvalid input, exiting...");
                break;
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
