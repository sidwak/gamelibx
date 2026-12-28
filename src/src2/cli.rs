use crate::{cover, data, library, stats};

pub fn run() -> Result<(), String> {
    let data_path = data::find_data_file()?;
    let mut user_data = data::read_user_data(&data_path)?;

    loop {
        print_menu();
        let input = library::read_line("Input")?;

        match input.trim().to_ascii_lowercase().as_str() {
            "games" | "list" => library::print_library(&user_data),
            "stats" => stats::print_session_summary(&user_data),
            "add" => {
                library::add_game(&mut user_data, &data_path)?;
                data::save_user_data(&data_path, &user_data)?;
            }
            "cover" => cover::display_selected_cover(&user_data, &data_path)?,
            "launch" => {
                library::launch_selected_game(&mut user_data)?;
                data::save_user_data(&data_path, &user_data)?;
            }
            "remove" => {
                library::remove_game(&mut user_data, &data_path)?;
                data::save_user_data(&data_path, &user_data)?;
            }
            "save" => data::save_user_data(&data_path, &user_data)?,
            "help" => print_menu(),
            "quit" | "exit" | "q" => break,
            "" => {}
            command => println!("Unknown command: {command}. Type 'help' for commands."),
        }
    }

    Ok(())
}

fn print_menu() {
    println!("\nWelcome to GameLibX");
    println!("Commands:");
    println!("  games  - Show the game library");
    println!("  stats  - Show playtime statistics");
    println!("  add    - Add a game");
    println!("  cover  - Display a selected game's cover");
    println!("  launch - Launch a game and track playtime");
    println!("  remove - Remove a game");
    println!("  save   - Save changes");
    println!("  quit   - Exit");
}
