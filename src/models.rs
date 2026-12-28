use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub args: String,
    pub added: f64,
    #[serde(default)]
    pub cover: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Session {
    pub game: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ComputedSessions {
    pub game_name: String,
    #[serde(default)]
    pub total_playtime: f64,
    #[serde(default)]
    pub last_time_played: f64,
    #[serde(default)]
    pub total_sessions: u16,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct UserData {
    pub games: Vec<Game>,
    pub sessions: Vec<Session>,
}
