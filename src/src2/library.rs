use crate::models::{Game, UserData};
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn print_library(data: &UserData) {
    println!("\nYou have {} game(s) in your library.", data.games.len());
    if data.games.is_empty() {
        println!("The library is empty.");
        return;
    }

    for (index, game) in data.games.iter().enumerate() {
        println!("{:>3}. {} [{}]", index + 1, game.name, game.id);
    }
}

pub fn add_game(data: &mut UserData, data_path: &Path) -> Result<(), String> {
    let name = read_line("Game name")?.trim().to_string();
    if name.is_empty() {
        return Err("Game name cannot be empty.".to_string());
    }

    let path = read_line("Executable path")?.trim().to_string();
    if path.is_empty() {
        return Err("Executable path cannot be empty.".to_string());
    }
    let args = read_line("Arguments (optional)")?.trim().to_string();
    let cover_path = read_line("Cover image path")?.trim().to_string();
    let id = generate_unique_id(data);
    let cover = if cover_path.is_empty() {
        String::new()
    } else {
        crate::cover::copy_cover_image(&cover_path, data_path, &id)?
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);

    data.games.push(Game {
        id,
        name,
        path,
        args,
        added: now,
        cover,
    });
    println!("Game added.");
    Ok(())
}

pub fn remove_game(data: &mut UserData, data_path: &Path) -> Result<(), String> {
    print_library(data);
    if data.games.is_empty() {
        return Ok(());
    }

    let selection = read_line("Enter game number or ID to remove")?;
    let index = match selection.parse::<usize>() {
        Ok(number) if number > 0 && number <= data.games.len() => Some(number - 1),
        Ok(_) => None,
        Err(_) => data
            .games
            .iter()
            .position(|game| game.id.eq_ignore_ascii_case(selection.trim())),
    };

    let Some(index) = index else {
        return Err("No game matched that selection.".to_string());
    };

    let removed = data.games.remove(index);
    data.sessions.retain(|session| session.game != removed.id);
    crate::cover::remove_cover_file(data_path, &removed.cover);
    println!("Removed {} and its session history.", removed.name);
    Ok(())
}

pub fn launch_selected_game(data: &mut UserData) -> Result<(), String> {
    print_library(data);
    if data.games.is_empty() {
        return Ok(());
    }

    let selection = read_line("Enter game number or ID to launch")?;
    let index = find_game_index(data, &selection)?;
    let game = data.games[index].clone();

    let mut command = Command::new(&game.path);
    for argument in split_arguments(&game.args) {
        command.arg(argument);
    }
    if let Some(parent) = Path::new(&game.path).parent() {
        command.current_dir(parent);
    }

    let start = unix_timestamp();
    println!("Launching {}...", game.name);
    let mut process = command
        .spawn()
        .map_err(|error| format!("Failed to launch {}: {error}", game.path))?;

    let status = process
        .wait()
        .map_err(|error| format!("Failed while tracking {}: {error}", game.name))?;
    let end = unix_timestamp();

    data.sessions.push(crate::models::Session {
        game: game.id,
        start,
        end,
    });

    println!("{} closed with status: {status}", game.name);
    Ok(())
}

pub fn find_game_index(data: &UserData, selection: &str) -> Result<usize, String> {
    match selection.parse::<usize>() {
        Ok(number) if number > 0 && number <= data.games.len() => Ok(number - 1),
        Ok(_) => Err("No game matched that selection.".to_string()),
        Err(_) => data
            .games
            .iter()
            .position(|game| game.id.eq_ignore_ascii_case(selection.trim()))
            .ok_or_else(|| "No game matched that selection.".to_string()),
    }
}

fn unix_timestamp() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0)
}

fn split_arguments(arguments: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut quote = None;

    for character in arguments.chars() {
        if matches!(character, '"' | '\'') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            } else {
                current.push(character);
            }
        } else if character.is_whitespace() && quote.is_none() {
            if !current.is_empty() {
                values.push(std::mem::take(&mut current));
            }
        } else {
            current.push(character);
        }
    }

    if !current.is_empty() {
        values.push(current);
    }
    values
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

pub fn read_line(prompt: &str) -> Result<String, String> {
    print!("{prompt}: ");
    io::stdout()
        .flush()
        .map_err(|error| format!("Failed to flush output: {error}"))?;

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| format!("Failed to read input: {error}"))?;
    Ok(input.trim().to_string())
}
