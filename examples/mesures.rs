//! Mesures de l'exercice 6, affichées en tableaux Markdown.
//! Usage : cargo run --release --example mesures [-- --longue]
use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use tactical_arena::{
    ai::{search_report_with, Evaluation, SearchReport},
    model::*,
};

const SEEDS: u32 = 4;
const REPETITIONS: usize = 5;
/// Mode --longue : une seule profondeur, moins de répétitions.
const LONG_DEPTH: u8 = 5;
const LONG_REPETITIONS: usize = 3;

/// Les mêmes parties pour toutes les mesures : Romains contre Romains, graines 0 à 3.
fn openings() -> Vec<Game> {
    (0..SEEDS)
        .map(|seed| Game::new(seed, [People::Romans; 2], [Controller::Human; 2]))
        .collect()
}

/// Fin de partie 3 contre 3 sur la carte normale : une unité de chaque type par camp.
fn three_vs_three() -> Vec<Game> {
    let mut games = openings();
    for unit in games.iter_mut().flat_map(|g| &mut g.units) {
        // Les unités vont par paires du même type : on garde la première, d'identifiant pair.
        if unit.id % 2 == 1 {
            unit.hp = 0;
        }
    }
    games
}

/// Même fin de partie que examples/benchmark.rs : deux archers dans un couloir.
/// Recopiée, car un exemple ne peut pas appeler le code d'un autre.
fn benchmark_endgame() -> Vec<Game> {
    let mut games = openings();
    for g in &mut games {
        for u in &mut g.units {
            if u.id != 2 && u.id != 8 {
                u.hp = 0;
            }
        }
        for row in &mut g.tiles {
            row.fill(Tile::Rock);
        }
        let end = 3 + g.seed as u8;
        g.units[2].pos = Pos::new(1, 1);
        g.units[8].pos = Pos::new(end, 1);
        for x in 1..=usize::from(end) {
            g.tiles[1][x] = Tile::Grass;
        }
    }
    games
}

/// Répète la recherche sur toutes les parties. Renvoie le temps médian et les décisions.
fn measure(
    games: &[Game],
    depth: u8,
    parallel: bool,
    eval: Evaluation,
    repetitions: usize,
) -> (Duration, Vec<SearchReport>) {
    let mut times = Vec::new();
    let mut decisions = Vec::new();
    for _ in 0..repetitions {
        let start = Instant::now();
        // black_box empêche le compilateur de supprimer ou de simplifier le calcul mesuré.
        decisions = games
            .iter()
            .map(|g| black_box(search_report_with(black_box(g), depth, parallel, eval)))
            .collect();
        times.push(start.elapsed());
    }
    // Médiane et non moyenne : une répétition perturbée par le système ne la déplace pas.
    times.sort();
    (times[times.len() / 2], decisions)
}

/// Tableau séquentiel contre Rayon, avec l'évaluation du jeu.
fn speedup_table(
    title: &str,
    games: &[Game],
    depths: std::ops::RangeInclusive<u8>,
    repetitions: usize,
) {
    println!("\n### {title} (médiane de {repetitions} répétitions)\n");
    println!("| Profondeur | Ts (séquentiel) | Tp (Rayon) | S = Ts / Tp |");
    println!("|---|---|---|---|");
    for depth in depths {
        let eval = Evaluation::Positional;
        let (ts, sequential) = measure(games, depth, false, eval, repetitions);
        let (tp, parallel) = measure(games, depth, true, eval, repetitions);
        assert_eq!(sequential, parallel, "décisions différentes selon le mode");
        let speedup = ts.as_secs_f64() / tp.as_secs_f64();
        println!("| {depth} | {ts:.2?} | {tp:.2?} | {speedup:.2} |");
    }
}

/// Temps de toute la recherche : il dépend du coût de chaque feuille, mais aussi des coupures,
/// car les deux évaluations ne donnent pas les mêmes scores.
fn evaluation_table(games: &[Game]) {
    println!("\n### Coût des évaluations, ouverture, séquentiel (médiane de {REPETITIONS} répétitions)\n");
    println!("| Profondeur | Material | Positional | Positional / Material |");
    println!("|---|---|---|---|");
    for depth in 1..=4 {
        let (material, _) = measure(games, depth, false, Evaluation::Material, REPETITIONS);
        let (positional, _) = measure(games, depth, false, Evaluation::Positional, REPETITIONS);
        let ratio = positional.as_secs_f64() / material.as_secs_f64();
        println!("| {depth} | {material:.2?} | {positional:.2?} | {ratio:.2} |");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let long = match args.as_slice() {
        [] => false,
        [arg] if arg == "--longue" => true,
        _ => {
            eprintln!("Usage : mesures [--longue]");
            return;
        }
    };
    let games = openings();
    // Rayon crée ses threads au premier appel : on le fait avant de chronométrer.
    let _ = search_report_with(&games[0], 1, true, Evaluation::Positional);

    let cores = std::thread::available_parallelism()
        .map_or_else(|_| "inconnu".to_string(), |n| n.to_string());
    println!("| Cœurs disponibles | Threads Rayon |");
    println!("|---|---|");
    println!("| {cores} | {} |", rayon::current_num_threads());
    println!("\nChaque temps couvre {SEEDS} décisions, une par partie (graines 0 à 3).");

    if long {
        let depths = LONG_DEPTH..=LONG_DEPTH;
        speedup_table("Ouverture", &games, depths, LONG_REPETITIONS);
        return;
    }
    speedup_table("Ouverture", &games, 1..=4, REPETITIONS);
    speedup_table(
        "Fin de partie 3 contre 3",
        &three_vs_three(),
        1..=6,
        REPETITIONS,
    );
    speedup_table(
        "Fin de partie du benchmark",
        &benchmark_endgame(),
        1..=6,
        REPETITIONS,
    );
    evaluation_table(&games);
}
