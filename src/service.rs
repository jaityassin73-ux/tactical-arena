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
    /// Joue un tour de l'IA du camp courant. Toute erreur laisse la partie inchangée.
    pub async fn ai_turn(&self, expected: u64) -> Result<View, String> {
        // try et non acquire : une seconde demande est refusée tout de suite, sans attendre.
        let permit = Arc::clone(&self.ai_slot)
            .try_acquire_owned()
            .map_err(|_| "Un calcul de l'IA est déjà en cours")?;
        let (game, mut strategy) = {
            let s = self.session.lock().await;
            if s.revision != expected {
                return Err("Tour IA obsolète".into());
            }
            if s.game.outcome != Outcome::Playing {
                return Err(GameError::Finished.to_string());
            }
            let strategy = ai::strategy(&s.game).ok_or("Ce n'est pas à l'IA de jouer")?;
            (s.game.clone(), strategy)
            // Le verrou est relâché ici : la partie reste consultable pendant le calcul.
        };
        // Le permis part dans la tâche : si la requête est abandonnée, le calcul continue,
        // et le créneau doit rester occupé jusqu'à sa fin. La tâche le rend avec le rapport.
        let (_permit, report) =
            tokio::task::spawn_blocking(move || (permit, strategy.analyze(&game)))
                .await
                .map_err(|e| format!("Échec du calcul de l'IA : {e}"))?;
        let action = report.action.ok_or("L'IA n'a trouvé aucun coup")?;

        let mut s = self.session.lock().await;
        // Le verrou était libre pendant le calcul : la partie a pu être remplacée.
        // Un coup calculé sur l'ancienne ne doit jamais toucher la nouvelle.
        if s.revision != expected {
            return Err("La partie a changé pendant le calcul de l'IA".into());
        }
        // Notés avant le coup, car apply_action change le camp et allonge le journal.
        let team = s.game.turn;
        let log_start = s.game.log.len();
        s.game.apply_action(action).map_err(|e| e.to_string())?;
        // Ajoutée une fois le coup accepté, mais placée avant ses lignes : un refus ne laisse
        // aucune trace.
        let line = format!(
            "IA des {} : recherche exacte à la profondeur {}.",
            team.label(),
            report.completed_depth
        );
        s.game.log.insert(log_start, line);
        s.revision += 1;
        Ok(s.view())
    }
}
