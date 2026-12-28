use crate::models::{ComputedSessions, UserData};
use std::collections::HashMap;

fn compute_sessions(all_data: &UserData) {
    let mut precompute_sessions: HashMap<String, ComputedSessions> = HashMap::new();

    let mut game_name_id_map: HashMap<String, String> = HashMap::new();

    for n_game in &all_data.games {
        game_name_id_map
            .entry(n_game.id.clone())
            .or_insert(n_game.name.clone());
    }

    for n_session in &all_data.sessions {
        let game_id = &n_session.game;
        let start_time = &n_session.start;
        let end_time = &n_session.end;
        let time_played = end_time - start_time;
        let n_precomputed_session =
            precompute_sessions
                .entry(game_id.clone())
                .or_insert(ComputedSessions {
                    game_name: game_name_id_map.get(game_id).unwrap().clone(),
                    total_playtime: 0.0,
                    last_time_played: end_time.clone(),
                    total_sessions: 0,
                });
        n_precomputed_session.total_playtime += time_played;
        n_precomputed_session.total_sessions += 1;
    }

    for (key, value) in precompute_sessions {
        let game_id = key;
        let game_name = value.game_name;
        let total_playtime = value.total_playtime / 60.0 / 60.0;
        let total_sessions = value.total_sessions;
        let last_time_played = value.last_time_played;
        println!(
            "{game_id} | {game_name} | {total_playtime} hrs | {last_time_played} | {total_sessions} sessions"
        );
    }
}
