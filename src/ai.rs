//! Alpha-bêta sur des tours complets. Rayon seulement à la racine.
use crate::model::*;
use rayon::prelude::*;
use std::cmp::Reverse;

pub trait Strategy: Send {
    fn analyze(&mut self, game: &Game) -> SearchReport;
    fn choose_action(&mut self, game: &Game) -> Option<Action> {
        self.analyze(game).action
    }
}
pub struct SequentialStrategy {
    pub depth: u8,
}
pub struct ParallelStrategy {
    pub depth: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchReport {
    pub action: Option<Action>,
    pub completed_depth: u8,
}

/// Score toujours exprimé du point de vue du camp racine.
pub fn evaluate(game: &Game, root: Team) -> i32 {
    // TODO Exercice 4 : concevoir VOTRE fonction d’évaluation de la grille,
    // score relatif à root, états terminaux prioritaires ; justifier et tester les critères.
    let _ = (game, root);
    0
}
/// Ordre de recherche : éliminations, attaques, rapprochement, garde, passage.
/// Aucun coup légal n'est supprimé : l'ordre ne modifie pas le résultat exact.
fn ordered_actions(game: &Game) -> Vec<Action> {
    // TODO Exercice 4 : optionnel, ordre tactique sans supprimer de coup.
    game.legal_actions()
}
pub fn alpha_beta(game: &Game, depth: u8, root: Team, mut alpha: i32, mut beta: i32) -> i32 {
    // TODO Exercice 4 : récursion Max/Min, bornes alpha/bêta, coupure.
    let _ = (game, depth, root, alpha, beta);
    0
}
pub fn score_action(game: &Game, action: Action, depth: u8) -> i32 {
    // TODO Exercice 4 : simuler puis appeler alpha_beta à profondeur - 1.
    let _ = (game, action, depth);
    0
}
fn select(actions: Vec<Action>, scores: Vec<i32>) -> Option<Action> {
    // TODO Exercice 4 : départage déterministe par dernier maximum.
    let _ = (actions, scores);
    None
}
/// TODO Exercice 4 : évaluer toutes les branches racine à depth, sans limite de nœuds.
/// Même résultat exact dans les deux modes, départage déterministe.
pub fn search_report(game: &Game, depth: u8, parallel: bool) -> SearchReport {
    let _ = (game, depth, parallel);
    SearchReport {
        action: None,
        completed_depth: 0,
    }
}
impl Strategy for SequentialStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        // TODO Exercice 4 : recherche séquentielle
        let _ = game;
        SearchReport {
            action: None,
            completed_depth: 0,
        }
    }
}
impl Strategy for ParallelStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        // TODO Exercice 4 : recherche parallèle à la racine
        let _ = game;
        SearchReport {
            action: None,
            completed_depth: 0,
        }
    }
}
pub fn decide<S: Strategy + ?Sized>(strategy: &mut S, game: &Game) -> Option<Action> {
    // TODO Exercice 4 : appel via borne de trait.
    let _ = (strategy, game);
    None
}
pub fn strategy(game: &Game) -> Option<Box<dyn Strategy>> {
    // TODO Exercice 4 : sélectionner le contrôleur du camp courant, son mode et sa profondeur.
    let _ = game;
    None
}
