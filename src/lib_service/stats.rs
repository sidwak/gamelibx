use crate::models::{ComputedSessions, UserData};
use std::collections::HashMap;

pub fn compute_stats(all_data: &UserData) -> Result<HashMap<String, ComputedSessions>, String> {
    let mut precompute_sessions: HashMap<String, ComputedSessions> = HashMap::new();

    let game_id_to_name_map: HashMap<&str, &str> = all_data
        .games
        .iter()
        .map(|game| (game.id.as_str(), game.name.as_str()))
        .collect();

    /* for n_game in &all_data.games {
        game_name_id_map
            .entry(n_game.id.clone())
            .or_insert(n_game.name.clone());
    } */

    for n_session in &all_data.sessions {
        let game_id = &n_session.game;
        let start_time = &n_session.start;
        let end_time = &n_session.end;
        let time_played = end_time - start_time;
        let n_precomputed_session =
            precompute_sessions
                .entry(game_id.clone())
                .or_insert(ComputedSessions {
                    game_name: game_id_to_name_map
                        .get(game_id.as_str())
                        .unwrap()
                        .to_string()
                        .clone(),
                    total_playtime: 0.0,
                    last_time_played: end_time.clone(),
                    total_sessions: 0,
                });
        n_precomputed_session.total_playtime += time_played;
        n_precomputed_session.total_sessions += 1;
    }

    Ok(precompute_sessions)
}

pub fn print_stats(precompute_sessions: &HashMap<String, ComputedSessions>) {
    println!("\n----------STATISTICS----------:");
    for (key, value) in precompute_sessions {
        let game_id = key;
        let game_name = &value.game_name;
        let total_playtime = value.total_playtime / 60.0 / 60.0;
        let total_sessions = value.total_sessions;
        let last_time_played = value.last_time_played;
        println!(
            "{game_id} | {game_name} | {total_playtime} hrs | {last_time_played} | {total_sessions} sessions"
        );
    }
}
