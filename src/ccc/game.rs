use crate::engine_filter::EngineFilter;
use crate::pgn::{parse_pgn, Pgn};
use anyhow::Result;
use regex::Regex;
use std::hash::{Hash, Hasher};

pub struct Game(Pgn);

impl Game {
    pub fn white(&self) -> String {
        self.0.expect_header("White")
    }

    pub fn black(&self) -> String {
        self.0.expect_header("Black")
    }

    pub fn date(&self) -> String {
        self.0.expect_header("Date")
    }

    pub fn event(&self) -> String {
        self.0.expect_header("Event")
    }

    pub fn round(&self) -> String {
        self.0.expect_header("Round")
    }

    pub fn has_player(&self, engine: &EngineFilter) -> bool {
        [&self.white(), &self.black()]
            .into_iter()
            .any(|player| engine.matches(player, |name| normalize(player) == normalize(name)))
    }

    pub fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.event().hash(&mut hasher);
        self.round().hash(&mut hasher);
        self.date().hash(&mut hasher);
        normalize(&self.white()).hash(&mut hasher);
        normalize(&self.black()).hash(&mut hasher);
        hasher.finish()
    }
}

fn normalize(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    Regex::new(r" v?\d+(\.\d+)?(\.\d+)?$")
        .unwrap()
        .replace(&name, "")
        .trim()
        .to_owned()
}

pub fn parse(pgn: &str) -> Result<Game> {
    Ok(Game(parse_pgn(pgn)?))
}
