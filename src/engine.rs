//! Moteur du jeu : génération de la carte, recherche des coups et application des règles.
use crate::model::*;
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use std::collections::{HashSet, VecDeque};

const ROCK_COUNT: usize = 4;
const FOREST_COUNT: usize = 4;
/// Portée maximale de l'assaut du cavalier (distance de Chebyshev).
const CHARGE_RANGE: u16 = 2;

/// Vrai si le segment entre les centres de `from` et `target` touche la case `cell`,
/// bords et coins compris.
fn rock_touches_segment(from: Pos, target: Pos, cell: Pos) -> bool {
    // Coordonnées doublées : le centre de la case (x, y) devient (2x+1, 2y+1), un entier,
    // et la case devient le carré [2x, 2x+2] × [2y, 2y+2]. Ainsi, aucun float.
    let center = |p: Pos| (2 * i32::from(p.x) + 1, 2 * i32::from(p.y) + 1);
    let (ax, ay) = center(from);
    let (bx, by) = center(target);
    let (cx, cy) = (2 * i32::from(cell.x), 2 * i32::from(cell.y));
    // Signe du produit vectoriel : positif d'un côté de la droite, négatif de l'autre,
    // nul si le point est sur la droite.
    let side = |px: i32, py: i32| ((bx - ax) * (py - ay) - (by - ay) * (px - ax)).signum();
    let corners = [
        side(cx, cy),
        side(cx + 2, cy),
        side(cx, cy + 2),
        side(cx + 2, cy + 2),
    ];
    // Les quatre coins strictement du même côté : la case n'est pas touchée.
    !(corners.iter().all(|&s| s > 0) || corners.iter().all(|&s| s < 0))
}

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
    /// Vrai si l'unité peut être activée : vivante, du camp qui joue, pas au repos.
    pub fn eligible(&self, unit: &Unit) -> bool {
        unit.alive() && unit.team == self.turn && self.last[self.turn.index()] != Some(unit.id)
    }
    /// Cases atteignables en au plus `movement` pas (BFS borné), sans la case de départ.
    /// Les obstacles et toutes les unités vivantes bloquent le chemin.
    pub fn reachable(&self, unit: &Unit) -> Vec<Pos> {
        let mut visited = HashSet::from([unit.pos]);
        let mut queue = VecDeque::from([(unit.pos, 0)]);
        // Un Vec et non le HashSet : l'ordre du BFS reste le même d'une exécution à l'autre.
        let mut destinations = Vec::new();
        while let Some((p, steps)) = queue.pop_front() {
            if steps >= unit.stats.movement {
                continue;
            }
            for n in p.neighbors() {
                let diagonal = n.x != p.x && n.y != p.y;
                // En diagonale, on ne se glisse pas entre deux obstacles par un coin.
                let corner_open =
                    !diagonal || (self.free(Pos::new(n.x, p.y)) && self.free(Pos::new(p.x, n.y)));
                if self.free(n) && corner_open && visited.insert(n) {
                    destinations.push(n);
                    queue.push_back((n, steps + 1));
                }
            }
        }
        destinations
    }
    /// Assaut : portée Chebyshev 2, bloqué par les rochers sur le segment.
    pub fn charge_clear(&self, from: Pos, target: Pos) -> bool {
        // Le segment reste entre les deux centres : seules les cases du rectangle
        // englobant peuvent le toucher.
        let (min_x, max_x) = (from.x.min(target.x), from.x.max(target.x));
        let (min_y, max_y) = (from.y.min(target.y), from.y.max(target.y));
        !(min_y..=max_y)
            .flat_map(|y| (min_x..=max_x).map(move |x| Pos::new(x, y)))
            .filter(|&cell| cell != from && cell != target)
            .any(|cell| {
                self.tiles[cell.y as usize][cell.x as usize] == Tile::Rock
                    && rock_touches_segment(from, target, cell)
            })
    }
    /// Effets possibles si l'unité se trouvait en `pos`, sans modifier le jeu.
    pub fn effects_at(&self, u: &Unit, pos: Pos) -> Vec<Effect> {
        let mut effects = Vec::new();
        let special_ready = !u.special_used;
        // La garde n'a pas de cible : on l'ajoute une seule fois, hors de la boucle.
        if special_ready && u.kind == Kind::Soldier {
            effects.push(Effect::Guard);
        }
        for enemy in self.units.iter().filter(|e| e.alive() && e.team != u.team) {
            let distance = pos.distance(enemy.pos);
            let in_range = distance <= u16::from(u.stats.range);
            let target = enemy.id;
            if in_range {
                effects.push(Effect::Attack { target });
            }
            if !special_ready {
                continue;
            }
            match u.kind {
                Kind::Soldier => {}
                Kind::Archer => {
                    if in_range {
                        effects.push(Effect::Volley { target });
                    }
                }
                Kind::Cavalry => {
                    if distance <= CHARGE_RANGE && self.charge_clear(pos, enemy.pos) {
                        effects.push(Effect::Charge { target });
                    }
                }
            }
        }
        effects
    }
    /// Toutes les actions légales du camp qui joue, sans doublon, puis Pass.
    /// Seule source des coups, partagée par l'interface et l'IA.
    pub fn legal_actions(&self) -> Vec<Action> {
        if self.outcome != Outcome::Playing {
            return Vec::new();
        }
        let mut actions = Vec::new();
        for u in self.units.iter().filter(|u| self.eligible(u)) {
            for effect in self.effects_at(u, u.pos) {
                actions.push(Action::Activate {
                    unit: u.id,
                    to: None,
                    effect,
                });
            }
            // reachable exclut la case de départ : rester sur place s'écrit seulement to = None.
            for dest in self.reachable(u) {
                // Wait seulement après un déplacement : sans lui, ce serait un faux Pass.
                actions.push(Action::Activate {
                    unit: u.id,
                    to: Some(dest),
                    effect: Effect::Wait,
                });
                for effect in self.effects_at(u, dest) {
                    actions.push(Action::Activate {
                        unit: u.id,
                        to: Some(dest),
                        effect,
                    });
                }
            }
        }
        actions.push(Action::Pass);
        actions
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
