//! Duel entre les deux évaluations : matériel seul contre matériel et position.
//! Usage : cargo run --release --example duel -- [profondeur=2] [graines=16]
use std::time::Instant;
use tactical_arena::{
    ai::{search_report_with, Evaluation},
    model::*,
};

/// Les deux camps ont le même peuple ; il change avec la graine pour couvrir les huit.
const PEOPLES: [People; 8] = [
    People::Romans,
    People::Carthaginians,
    People::Persians,
    People::Numidians,
    People::Greeks,
    People::Egyptians,
    People::Sumerians,
    People::Germans,
];
const DEFAULT_DEPTH: u8 = 2;
const DEFAULT_SEEDS: u32 = 16;
const MAX_DEPTH: u8 = 6;

/// Lit l'argument n° `index`, ou la valeur par défaut s'il est absent.
fn arg<T: std::str::FromStr>(index: usize, default: T) -> Option<T> {
    match std::env::args().nth(index) {
        None => Some(default),
        Some(text) => text.parse().ok(),
    }
}

/// Joue une partie complète. `material_team` utilise evaluate_material, l'autre evaluate.
fn play(seed: u32, depth: u8, material_team: Team) -> Game {
    let people = PEOPLES[seed as usize % PEOPLES.len()];
    let mut game = Game::new(seed, [people; 2], [Controller::Human; 2]);
    while game.outcome == Outcome::Playing {
        let eval = if game.turn == material_team {
            Evaluation::Material
        } else {
            Evaluation::Positional
        };
        let report = search_report_with(&game, depth, true, eval);
        // Invariant : tant que la partie continue, Pass au moins est légal.
        let action = report.action.expect("partie en cours sans coup légal");
        game.apply_action(action)
            .expect("l'IA ne choisit que des coups légaux");
    }
    game
}

fn main() {
    let (Some(depth), Some(seeds)) = (arg(1, DEFAULT_DEPTH), arg(2, DEFAULT_SEEDS)) else {
        eprintln!("Usage : duel [profondeur 1..={MAX_DEPTH}] [nombre de graines]");
        return;
    };
    if !(1..=MAX_DEPTH).contains(&depth) {
        eprintln!("La profondeur doit être entre 1 et {MAX_DEPTH}.");
        return;
    }
    println!("Duel à profondeur {depth}, graines 0..{seeds}, camps échangés à chaque graine.");
    let (mut positional_wins, mut material_wins, mut draws) = (0, 0, 0);
    let start = Instant::now();
    for seed in 0..seeds {
        // Échanger les camps annule l'avantage du premier joueur et celui de la carte.
        for material_team in [Team::Blue, Team::Red] {
            let game = play(seed, depth, material_team);
            let result = match game.outcome {
                Outcome::Won(team) if team == material_team => {
                    material_wins += 1;
                    "victoire matériel"
                }
                Outcome::Won(_) => {
                    positional_wins += 1;
                    "victoire position"
                }
                Outcome::Draw => {
                    draws += 1;
                    "nul"
                }
                Outcome::Playing => unreachable!("la boucle de play s'arrête en fin de partie"),
            };
            println!(
                "graine {seed:3} {:?} · matériel en {:6} : {result} en {} tours",
                game.peoples[0],
                material_team.label(),
                game.ply
            );
        }
    }
    println!(
        "Total : position {positional_wins}, matériel {material_wins}, nuls {draws} ({:.1?})",
        start.elapsed()
    );
}
