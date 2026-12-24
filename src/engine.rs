use crate::model::*;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use std::collections::{HashSet, VecDeque};

// Exercice 1 : la carte est reproductible et le terrain praticable est connExercice e.
pub fn connected(tiles: &[[Tile; SIZE]; SIZE]) -> bool {
    // TODO Exercice 1 : BFS orthogonal (voisins de même ligne ou colonne) et nombre de cases praticables.
    let _ = tiles;
    false
}
pub fn generate_map(seed: u32) -> [[Tile; SIZE]; SIZE] {
    // TODO Exercice 1 : générer 4 rochers et 4 forêts sur toute la carte, préserver la connExercice ité.
    let _ = seed;
    [[Tile::Grass; SIZE]; SIZE]
}
impl Game {
    pub fn new(seed: u32, peoples: [People; 2], controllers: [Controller; 2]) -> Self {
        let tiles = generate_map(seed);
        let mut units = Vec::new();
        let mut spawn_rng = StdRng::seed_from_u64(u64::from(seed) ^ 0xA7E9_513C_6B82_D40F);
        // TODO Exercice 1 : remplacer cette disposition provisoire par un tirage
        // global sans remise sur toutes les cases praticables, avec spawn_rng.
        let positions: Vec<_> = (0..SIZE as u8)
            .flat_map(|y| (0..SIZE as u8).map(move |x| Pos::new(x, y)))
            .filter(|p| tiles[p.y as usize][p.x as usize].passable())
            .collect();
        let _ = &mut spawn_rng;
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
