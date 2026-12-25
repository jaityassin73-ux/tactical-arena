//! Alpha-bêta sur des tours complets. Rayon seulement à la racine.
use crate::model::*;
use rayon::prelude::*;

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

/// Score d'une victoire. Un score non terminal ne dépasse jamais 720 × 100 + 84 = 72 084.
const WIN_SCORE: i32 = 1_000_000;
/// Poids du matériel : la distance totale vaut au plus 12 × 7 = 84 < 100,
/// elle ne peut donc jamais inverser un avantage matériel.
const MATERIAL_WEIGHT: i32 = 100;

/// Fonction d'évaluation des feuilles. Le jeu utilise Positional ; Material sert de comparaison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evaluation {
    Material,
    Positional,
}
impl Evaluation {
    pub fn score(self, game: &Game, root: Team) -> i32 {
        match self {
            Self::Material => evaluate_material(game, root),
            Self::Positional => evaluate(game, root),
        }
    }
}

/// Valeur d'un type d'unité : le cavalier frappe fort et loin, l'archer touche à distance.
fn kind_value(kind: Kind) -> i32 {
    match kind {
        Kind::Soldier => 100,
        Kind::Archer => 110,
        Kind::Cavalry => 150,
    }
}

/// Score d'un état terminal, None si la partie continue.
fn terminal_score(game: &Game, root: Team) -> Option<i32> {
    match game.outcome {
        Outcome::Won(team) if team == root => Some(WIN_SCORE),
        Outcome::Won(_) => Some(-WIN_SCORE),
        Outcome::Draw => Some(0),
        Outcome::Playing => None,
    }
}

/// +1 pour une unité du camp racine, -1 pour une unité adverse.
fn side(unit: &Unit, root: Team) -> i32 {
    if unit.team == root {
        1
    } else {
        -1
    }
}

/// Évaluation de comparaison : valeur entière des unités vivantes, PV ignorés.
pub fn evaluate_material(game: &Game, root: Team) -> i32 {
    if let Some(score) = terminal_score(game, root) {
        return score;
    }
    game.units
        .iter()
        .filter(|u| u.alive())
        .map(|u| side(u, root) * kind_value(u.kind))
        .sum()
}

/// Valeur d'une unité vivante : perd au plus la moitié de sa valeur avec ses PV.
fn unit_value(unit: &Unit) -> i32 {
    let value = kind_value(unit.kind);
    let max_hp = i32::from(unit.stats.hp);
    let lost = max_hp - i32::from(unit.hp);
    value - value * lost / (2 * max_hp)
}

/// Distance de Chebyshev de l'unité à l'ennemi vivant le plus proche.
fn nearest_enemy(game: &Game, unit: &Unit) -> i32 {
    game.units
        .iter()
        .filter(|e| e.alive() && e.team != unit.team)
        .map(|e| i32::from(unit.pos.distance(e.pos)))
        .min()
        // Sans ennemi vivant, la partie est gagnée et déjà traitée par terminal_score.
        .unwrap_or(0)
}

/// Score toujours exprimé du point de vue du camp racine.
pub fn evaluate(game: &Game, root: Team) -> i32 {
    if let Some(score) = terminal_score(game, root) {
        return score;
    }
    let alive = || game.units.iter().filter(|u| u.alive());
    let material: i32 = alive().map(|u| side(u, root) * unit_value(u)).sum();
    // Même valeur pour les deux camps : le score reste antisymétrique.
    let distance: i32 = alive().map(|u| nearest_enemy(game, u)).sum();
    // En tête on cherche le contact, mené on s'éloigne, à égalité la distance ne compte pas.
    material * MATERIAL_WEIGHT - material.signum() * distance
}

/// Catégorie de tri : les coups les plus prometteurs d'abord, pour couper plus tôt.
fn action_priority(game: &Game, action: Action) -> u8 {
    let Action::Activate { unit, effect, .. } = action else {
        return 4;
    };
    // Même calcul des dégâts que le moteur (garde comprise) : aucune règle en double.
    if let Some((target, damage)) = game.hit(unit, effect) {
        let kills = game.unit(target).is_some_and(|t| damage >= t.hp);
        return if kills { 0 } else { 1 };
    }
    // Restent Wait (déplacement seul) et Guard.
    if effect == Effect::Guard {
        3
    } else {
        2
    }
}
/// Ordre de recherche : éliminations, attaques, déplacements, garde, passage.
/// Aucun coup légal n'est supprimé : l'ordre ne modifie pas le résultat exact.
fn ordered_actions(game: &Game) -> Vec<Action> {
    let mut actions = game.legal_actions();
    // Tri stable : à catégorie égale, l'ordre de legal_actions est conservé.
    actions.sort_by_cached_key(|&action| action_priority(game, action));
    actions
}

fn alpha_beta_with(
    game: &Game,
    depth: u8,
    root: Team,
    mut alpha: i32,
    mut beta: i32,
    eval: Evaluation,
) -> i32 {
    if depth == 0 || game.outcome != Outcome::Playing {
        return eval.score(game, root);
    }
    let maximizing = game.turn == root;
    let mut best = if maximizing { i32::MIN } else { i32::MAX };
    for action in ordered_actions(game) {
        let child = game.simulated(action);
        let score = alpha_beta_with(&child, depth - 1, root, alpha, beta, eval);
        if maximizing {
            best = best.max(score);
            alpha = alpha.max(best);
        } else {
            best = best.min(score);
            beta = beta.min(best);
        }
        // L'adversaire n'entrera jamais dans cette branche : inutile de continuer.
        if alpha >= beta {
            break;
        }
    }
    best
}
/// Alpha-bêta avec l'évaluation du jeu. Max quand root joue, Min sinon (pas de negamax :
/// -i32::MIN déborderait).
pub fn alpha_beta(game: &Game, depth: u8, root: Team, alpha: i32, beta: i32) -> i32 {
    alpha_beta_with(game, depth, root, alpha, beta, Evaluation::Positional)
}

fn score_action_with(game: &Game, action: Action, depth: u8, eval: Evaluation) -> i32 {
    // Fenêtre complète pour chaque coup racine : son score est exact et indépendant des autres.
    alpha_beta_with(
        &game.simulated(action),
        depth.saturating_sub(1),
        game.turn,
        i32::MIN,
        i32::MAX,
        eval,
    )
}
pub fn score_action(game: &Game, action: Action, depth: u8) -> i32 {
    score_action_with(game, action, depth, Evaluation::Positional)
}

fn select(actions: Vec<Action>, scores: Vec<i32>) -> Option<Action> {
    // max_by_key renvoie le dernier maximum : à égalité, la dernière action l'emporte.
    actions
        .into_iter()
        .zip(scores)
        .max_by_key(|&(_, score)| score)
        .map(|(action, _)| action)
}

/// Évalue toutes les branches racine à `depth`, sans limite de nœuds ni de temps.
/// Même résultat exact dans les deux modes, départage déterministe.
pub fn search_report_with(
    game: &Game,
    depth: u8,
    parallel: bool,
    eval: Evaluation,
) -> SearchReport {
    // Racine dans l'ordre de legal_actions, non trié : le départage en dépend.
    let actions = game.legal_actions();
    let score = |&action: &Action| score_action_with(game, action, depth, eval);
    // Rayon seulement ici : chaque branche a sa propre fenêtre, rien n'est partagé.
    let scores: Vec<i32> = if parallel {
        actions.par_iter().map(score).collect()
    } else {
        actions.iter().map(score).collect()
    };
    let action = select(actions, scores);
    SearchReport {
        action,
        completed_depth: if action.is_some() { depth } else { 0 },
    }
}
pub fn search_report(game: &Game, depth: u8, parallel: bool) -> SearchReport {
    search_report_with(game, depth, parallel, Evaluation::Positional)
}
impl Strategy for SequentialStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        search_report(game, self.depth, false)
    }
}
impl Strategy for ParallelStrategy {
    fn analyze(&mut self, game: &Game) -> SearchReport {
        search_report(game, self.depth, true)
    }
}
/// Appel par borne de trait ; ?Sized accepte aussi un Box<dyn Strategy>.
pub fn decide<S: Strategy + ?Sized>(strategy: &mut S, game: &Game) -> Option<Action> {
    strategy.choose_action(game)
}
/// Stratégie du camp qui joue, selon son contrôleur. Aucune pour un humain.
pub fn strategy(game: &Game) -> Option<Box<dyn Strategy>> {
    match game.controllers[game.turn.index()] {
        Controller::Human => None,
        Controller::Ai {
            difficulty,
            parallel,
        } => {
            let depth = difficulty.depth();
            Some(if parallel {
                Box::new(ParallelStrategy { depth })
            } else {
                Box::new(SequentialStrategy { depth })
            })
        }
    }
}
