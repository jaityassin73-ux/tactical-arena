//! Compare les coups choisis par les deux évaluations sur des positions construites à la main.
//! Usage : cargo run --release --example tactique
use std::{hint::black_box, time::Instant};
use tactical_arena::{
    ai::{score_action, search_report_with, Evaluation},
    model::*,
};

const MAX_DEPTH: u8 = 4;
const EVALUATIONS: u32 = 1_000_000;

/// Plateau sans obstacle et sans unité vivante, Romains contre Romains, aux Bleus de jouer.
fn plateau_vide() -> Game {
    let mut partie = Game::new(1, [People::Romans; 2], [Controller::Human; 2]);
    partie.tiles = [[Tile::Grass; SIZE]; SIZE];
    for unite in &mut partie.units {
        unite.hp = 0;
    }
    partie
}

/// Place une unité vivante dont la capacité spéciale est déjà utilisée.
fn placer(partie: &mut Game, id: usize, x: u8, y: u8, pv: u8) {
    let unite = &mut partie.units[id];
    unite.pos = Pos::new(x, y);
    unite.hp = pv;
    unite.special_used = true;
}

/// Un cavalier bleu peut éliminer un archer ou blesser un soldat.
fn elimination_possible() -> Game {
    let mut partie = plateau_vide();
    placer(&mut partie, 4, 3, 3, 2);
    placer(&mut partie, 0, 0, 7, 4);
    placer(&mut partie, 8, 4, 4, 1);
    placer(&mut partie, 6, 3, 2, 4);
    partie
}

/// Deux soldats intacts sont voisins : une attaque blesse sans éliminer.
fn cible_a_blesser() -> Game {
    let mut partie = plateau_vide();
    placer(&mut partie, 0, 3, 3, 4);
    placer(&mut partie, 2, 0, 0, 1);
    placer(&mut partie, 6, 4, 3, 4);
    placer(&mut partie, 8, 7, 7, 1);
    partie
}

/// Un soldat bleu à 1 PV est à portée d'un cavalier rouge.
fn unite_menacee() -> Game {
    let mut partie = plateau_vide();
    placer(&mut partie, 0, 2, 2, 1);
    placer(&mut partie, 1, 0, 7, 4);
    placer(&mut partie, 10, 5, 2, 2);
    partie
}

/// L'archer bleu est menacé par un cavalier, mais peut éliminer l'archer rouge.
fn archer_a_proteger() -> Game {
    let mut partie = plateau_vide();
    placer(&mut partie, 2, 3, 3, 1);
    placer(&mut partie, 0, 2, 3, 4);
    placer(&mut partie, 10, 6, 3, 2);
    placer(&mut partie, 8, 7, 7, 1);
    partie
}

/// Le cavalier bleu, assaut disponible, est enfermé dans le coin par deux rochers.
fn cavalier_bloque() -> Game {
    let mut partie = plateau_vide();
    partie.tiles[0][1] = Tile::Rock;
    partie.tiles[1][0] = Tile::Rock;
    placer(&mut partie, 4, 0, 0, 2);
    partie.units[4].special_used = false;
    placer(&mut partie, 0, 7, 7, 4);
    placer(&mut partie, 8, 2, 2, 1);
    placer(&mut partie, 6, 7, 5, 4);
    partie
}

/// Unité au format du journal : « Soldat #1 ».
fn nom(partie: &Game, id: u8) -> String {
    format!("{} #{}", partie.units[usize::from(id)].kind.label(), id + 1)
}

/// Coup en français, avec les cases au format de l'interface (D5).
fn decrire(partie: &Game, action: Action) -> String {
    let Action::Activate { unit, to, effect } = action else {
        return "Passer".into();
    };
    let deplacement = to.map_or("reste sur place".to_string(), |p| {
        format!("va en {}{}", char::from(b'A' + p.x), p.y + 1)
    });
    let suite = match effect {
        Effect::Wait => String::new(),
        Effect::Guard => ", se met en garde".into(),
        Effect::Attack { target } => format!(", attaque {}", nom(partie, target)),
        Effect::Volley { target } => format!(", volée sur {}", nom(partie, target)),
        Effect::Charge { target } => format!(", charge {}", nom(partie, target)),
    };
    format!("{} {deplacement}{suite}", nom(partie, unit))
}

/// Une ligne par profondeur : coup de chaque évaluation, noté par l'évaluation du jeu.
fn comparer(titre: &str, partie: &Game) {
    println!("\n### {titre}\n");
    println!("| Prof. | Matériel seul | Score | Matériel et position | Score |");
    println!("|---|---|---|---|---|");
    for depth in 1..=MAX_DEPTH {
        print!("| {depth} |");
        for eval in [Evaluation::Material, Evaluation::Positional] {
            let action = search_report_with(partie, depth, true, eval)
                .action
                .expect("une partie en cours a toujours un coup légal");
            let score = score_action(partie, action, depth);
            print!(" {} | {score} |", decrire(partie, action));
        }
        println!();
    }
}

/// Coût moyen d'un appel, sur une ouverture complète (12 unités).
fn cout_par_feuille(eval: Evaluation) {
    let partie = Game::new(0, [People::Romans; 2], [Controller::Human; 2]);
    let debut = Instant::now();
    for _ in 0..EVALUATIONS {
        black_box(eval.score(black_box(&partie), Team::Blue));
    }
    println!("| {eval:?} | {:.0?} |", debut.elapsed() / EVALUATIONS);
}

fn main() {
    println!("Scores : évaluation du jeu, à la même profondeur, vus des Bleus.");
    comparer("Élimination possible", &elimination_possible());
    comparer("Cible à blesser", &cible_a_blesser());
    comparer("Unité menacée", &unite_menacee());
    comparer("Archer à protéger", &archer_a_proteger());
    comparer("Cavalier bloqué", &cavalier_bloque());

    println!("\n### Coût d'une évaluation\n\n| Évaluation | Temps par appel |\n|---|---|");
    cout_par_feuille(Evaluation::Material);
    cout_par_feuille(Evaluation::Positional);
}
