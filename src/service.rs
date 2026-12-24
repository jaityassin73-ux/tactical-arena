//! Exercice 5 : pont asynchrone entre le moteur et l'interface HTTP.
use crate::{ai, model::*};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::{Mutex, Semaphore};
#[derive(Clone)]
pub struct Shared {
    pub session: Arc<Mutex<Session>>,
    pub ai_slot: Arc<Semaphore>,
}
pub struct Session {
    pub game: Game,
    pub revision: u64,
}
#[derive(Serialize)]
pub struct View {
    pub game: Game,
    pub legal: Vec<Action>,
    pub revision: u64,
}
impl Session {
    pub fn view(&self) -> View {
        View {
            game: self.game.clone(),
            legal: self.game.legal_actions(),
            revision: self.revision,
        }
    }
    pub fn replace(&mut self, game: Game) {
        self.game = game;
        self.revision += 1;
    }
}
impl Shared {
    pub fn new(game: Game) -> Self {
        Self {
            session: Arc::new(Mutex::new(Session { game, revision: 0 })),
            ai_slot: Arc::new(Semaphore::new(1)),
        }
    }
    /// Validation serveur commune aux deux camps humains.
    pub async fn human_turn(&self, expected: u64, action: Action) -> Result<View, String> {
        let mut s = self.session.lock().await;
        if s.revision != expected
            || s.game.controllers[s.game.turn.index()].is_ai()
            || s.game.outcome != Outcome::Playing
        {
            return Err("Tour humain obsolète ou non autorisé".into());
        }
        s.game.apply_action(action).map_err(|e| e.to_string())?;
        s.revision += 1;
        Ok(s.view())
    }
    pub async fn ai_turn(&self, expected: u64) -> Result<View, String> {
        // TODO Exercice 5 : sémaphore, copie sous verrou, spawn_blocking,
        // await, rapport de recherche exacte, contrôle du contrôleur et de la révision, validation et mise à jour.
        let _ = expected;
        Err("IA à implémenter".into())
    }
}
