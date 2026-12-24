//! Moteur du jeu : génération de la carte, recherche des coups et application des règles.
use crate::model::*;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use std::collections::{HashSet, VecDeque};

const ROCK_COUNT: usize = 4;
const FOREST_COUNT: usize = 4;

/// Toutes les cases de la grille, ligne par ligne.
fn all_positions() -> impl Iterator<Item = Pos> {
    (0..SIZE as u8).flat_map(|y| (0..SIZE as u8).map(move |x| Pos::new(x, y)))
}

/// Vrai si toutes les cases praticables forment un seul bloc (voisins orthogonaux).
pub fn connected(tiles: &[[Tile; SIZE]; SIZE]) -> bool {
    let passable = |p: Pos| tiles[p.y as usize][p.x as usize].passable();
    let passable_count = all_positions().filter(|&p| passable(p)).count();
    let Some(start) = all_positions().find(|&p| passable(p)) else {
        return false;
    };
    // BFS : la file donne l'ordre de visite, l'ensemble empêche de revisiter une case.
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        // Pos::neighbors donne 8 voisins : on garde la même ligne ou la même colonne.
        for n in p.neighbors().filter(|n| n.x == p.x || n.y == p.y) {
            if passable(n) && visited.insert(n) {
                queue.push_back(n);
            }
        }
    }
    visited.len() == passable_count
}

/// Carte reproductible : même graine, même carte, toujours connexe.
pub fn generate_map(seed: u32) -> [[Tile; SIZE]; SIZE] {
    let mut rng = StdRng::seed_from_u64(u64::from(seed));
    let mut positions: Vec<Pos> = all_positions().collect();
    // Placer les obstacles peut couper la carte en deux : on refait alors un tirage
    // complet. Le générateur continue sa suite, donc le résultat reste fixé par la graine.
    loop {
        positions.shuffle(&mut rng);
        let mut tiles = [[Tile::Grass; SIZE]; SIZE];
        for (i, p) in positions.iter().take(ROCK_COUNT + FOREST_COUNT).enumerate() {
            tiles[p.y as usize][p.x as usize] = if i < ROCK_COUNT {
                Tile::Rock
            } else {
                Tile::Forest
            };
        }
        if connected(&tiles) {
            return tiles;
        }
    }
}
impl Game {
    pub fn new(seed: u32, peoples: [People; 2], controllers: [Controller; 2]) -> Self {
        let tiles = generate_map(seed);
        let mut units = Vec::new();
        let mut spawn_rng = StdRng::seed_from_u64(u64::from(seed) ^ 0xA7E9_513C_6B82_D40F);
        // Tirage sans remise sur toute la carte, sans zone par camp : on mélange les
        // cases libres et chaque unité prend la suivante, donc jamais deux sur la même.
        let mut positions: Vec<_> = all_positions()
            .filter(|p| tiles[p.y as usize][p.x as usize].passable())
            .collect();
        positions.shuffle(&mut spawn_rng);
        for team in [Team::Blue, Team::Red] {
            for (i, &kind) in Kind::ALL.iter().enumerate() {
                let stats = peoples[team.index()].stats(kind);
                for copy in 0..2 {
                    let id = (team.index() * 6 + 2 * i + copy) as u8;
                    units.push(Unit {
                        id,
                        team,
                        kind,
                        pos: positions[units.len()],
                        stats,
                        hp: stats.hp,
                        special_used: false,
                        shield: false,
                    });
                }
            }
        }
        Self {
            seed,
            peoples,
            controllers,
            tiles,
            units,
            turn: Team::Blue,
            last: [None; 2],
            ply: 0,
            outcome: Outcome::Playing,
            log: vec!["La bataille commence. Aux Bleus de jouer.".into()],
        }
    }
    pub fn unit(&self, id: u8) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id && u.alive())
    }
    pub fn occupant(&self, p: Pos) -> Option<&Unit> {
        self.units.iter().find(|u| u.alive() && u.pos == p)
    }
    pub fn free(&self, p: Pos) -> bool {
        p.valid() && self.tiles[p.y as usize][p.x as usize].passable() && self.occupant(p).is_none()
    }
    pub fn eligible(&self, unit: &Unit) -> bool {
        // TODO Exercice 2 : appartenance, vie et repos.
        let _ = unit;
        false
    }
    // Exercice 2 : BFS borné ; les unités vivantes et obstacles bloquent le chemin.
    pub fn reachable(&self, unit: &Unit) -> Vec<Pos> {
        // TODO Exercice 2 : BFS borné à 8 voisins ; contrôler les deux cases latérales en diagonale.
        let _ = unit;
        Vec::new()
    }
    /// Assaut : portée Chebyshev 2, bloqué par les rochers sur le segment.
    pub fn charge_clear(&self, from: Pos, target: Pos) -> bool {
        // TODO Exercice 2 : contrôler les cases intermédiaires, y compris les coins.
        let _ = (from, target);
        false
    }
    // Exercice 2 : les effets sont vérifiés depuis la destination éventuelle, sans muter le jeu.
    pub fn effects_at(&self, u: &Unit, pos: Pos) -> Vec<Effect> {
        // TODO Exercice 2 : attaques et capacités depuis pos, sans mutation ; utiliser charge_clear.
        let _ = (u, pos);
        Vec::new()
    }
    pub fn legal_actions(&self) -> Vec<Action> {
        // TODO Exercice 2 : combiner destination et effet, plus Pass.
        Vec::new()
    }
    pub fn winner(&self) -> Option<Team> {
        // TODO Exercice 3 : convertir Outcome en Option.
        None
    }
    pub fn apply_action(&mut self, action: Action) -> Result<(), GameError> {
        // TODO Exercice 3 : validation atomique avant mutation.
        let _ = action;
        Err(GameError::Incomplete)
    }
    // Exercice 3 : une seule transition de tour. record=false évite le coût du journal dans l'IA.
    pub(crate) fn apply_legal(&mut self, action: Action, record: bool) {
        // TODO Exercice 3 : mouvement puis effet, repos, victoire/nul, tour.
        // Ne pas produire de journal quand record=false (simulation IA).
        let _ = (action, record);
    }
    /// Simulation sans historique : l'action doit provenir de legal_actions.
    pub(crate) fn simulated(&self, action: Action) -> Self {
        let mut next = Self {
            log: Vec::new(),
            ..self.clone()
        };
        next.apply_legal(action, false);
        next
    }
}
