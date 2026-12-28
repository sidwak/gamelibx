use crate::models::UserData;
use std::collections::HashMap;

#[derive(Debug)]
pub struct GameSummary {
    pub game_name: String,
    pub total_playtime: f64,
    pub last_time_played: Option<f64>,
    pub total_sessions: u64,
}

pub fn print_session_summary(data: &UserData) {
    let summaries = compute_session_summaries(data);
    if summaries.is_empty() {
        println!("No play session data is available.");
        return;
    }

    let mut summaries: Vec<_> = summaries.into_iter().collect();
    summaries.sort_by(|(left_id, _), (right_id, _)| left_id.cmp(right_id));

    println!("\nGame playtime statistics:");
    for (_, summary) in summaries {
        let hours = summary.total_playtime / 3600.0;
        let last_played = summary
            .last_time_played
            .map(format_timestamp)
            .unwrap_or_else(|| "never".to_string());
        println!(
            "{} | {:.2} hours | {} sessions | last played: {}",
            summary.game_name, hours, summary.total_sessions, last_played
        );
    }
}

pub fn compute_session_summaries(data: &UserData) -> HashMap<String, GameSummary> {
    let game_names: HashMap<_, _> = data
        .games
        .iter()
        .map(|game| (game.id.as_str(), game.name.as_str()))
        .collect();
    let mut summaries: HashMap<String, GameSummary> = HashMap::new();

    for session in &data.sessions {
        let duration = session.end - session.start;
        if !duration.is_finite() || duration <= 0.0 {
            continue;
        }

        let summary = summaries
            .entry(session.game.clone())
            .or_insert_with(|| GameSummary {
                game_name: game_names
                    .get(session.game.as_str())
                    .map(|name| (*name).to_string())
                    .unwrap_or_else(|| format!("Unknown game ({})", session.game)),
                total_playtime: 0.0,
                last_time_played: None,
                total_sessions: 0,
            });

        summary.total_playtime += duration;
        summary.total_sessions += 1;
        summary.last_time_played = Some(
            summary
                .last_time_played
                .map_or(session.end, |latest| latest.max(session.end)),
        );
    }

    summaries
}

fn format_timestamp(timestamp: f64) -> String {
    if !timestamp.is_finite() || timestamp < 0.0 {
        return "unknown".to_string();
    }
    timestamp.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Game, Session};

    #[test]
    fn computes_valid_sessions_and_uses_latest_end_time() {
        let data = UserData {
            games: vec![Game {
                id: "game-1".to_string(),
                name: "Test Game".to_string(),
                path: "game.exe".to_string(),
                args: String::new(),
                added: 0.0,
                cover: String::new(),
            }],
            sessions: vec![
                Session {
                    game: "game-1".to_string(),
                    start: 100.0,
                    end: 460.0,
                },
                Session {
                    game: "game-1".to_string(),
                    start: 500.0,
                    end: 800.0,
                },
                Session {
                    game: "game-1".to_string(),
                    start: 900.0,
                    end: 800.0,
                },
            ],
        };

        let summaries = compute_session_summaries(&data);
        let summary = summaries.get("game-1").unwrap();
        assert_eq!(summary.total_playtime, 660.0);
        assert_eq!(summary.total_sessions, 2);
        assert_eq!(summary.last_time_played, Some(800.0));
    }

    #[test]
    fn unknown_games_get_a_fallback_name() {
        let data = UserData {
            games: Vec::new(),
            sessions: vec![Session {
                game: "missing".to_string(),
                start: 10.0,
                end: 20.0,
            }],
        };

        let summaries = compute_session_summaries(&data);
        let summary = summaries.get("missing").unwrap();
        assert_eq!(summary.game_name, "Unknown game (missing)");
    }
}
