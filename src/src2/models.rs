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

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct UserData {
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default)]
    pub sessions: Vec<Session>,
}
