# Tactical Arena — Chroniques antiques

Jeu de tactique au tour par tour sur une grille 8×8, écrit en Rust (projet de synthèse, ENSISA IR 3A).
Deux camps de six unités s'affrontent. Chaque camp est joué par un humain ou par une IA à six
niveaux. Le moteur et l'IA sont en Rust ; l'interface s'ouvre dans le navigateur.

## Installation

Il faut Rust stable récent avec Cargo (<https://rustup.rs>). Le projet a été testé avec Rust 1.99
sur macOS. Les dépendances sont téléchargées à la première compilation.

## Lancer le jeu

```sh
cargo run --release
```

Ouvrir ensuite <http://127.0.0.1:8080>. `Ctrl+C` dans le terminal arrête le serveur.

- **Réglages :** pour chaque camp, choisir le peuple, Humain ou IA, le niveau et le mode de calcul
  (séquentiel ou Rayon), puis cliquer sur « Nouvelle bataille ». La graine, facultative, permet de
  retrouver la même carte et le même placement.
- **Jouer :** les Bleus commencent. Sélectionner une unité, choisir son déplacement, puis attaquer,
  utiliser sa capacité ou confirmer le déplacement. On peut aussi passer.
- **IA :** elle joue seule. « Pause IA » arrête l'enchaînement des tours, pas un calcul en cours.

## Tests

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
```

34 tests : les 29 fournis (`tests/rules.rs`) et 5 ajoutés (`tests/extra.rs`).

## Duels et mesures

```sh
# Évaluation du jeu contre le matériel seul : profondeur, puis nombre de graines
cargo run --release --example duel -- 1 100
cargo run --release --example duel -- 2 100

# Coups choisis par les deux évaluations sur cinq positions construites à la main
cargo run --release --example tactique

# Séquentiel contre Rayon, et coût des deux évaluations (tableaux Markdown)
cargo run --release --example mesures
cargo run --release --example mesures -- --longue   # ouverture à la profondeur 5, plus long

# Benchmark fourni : profondeur, puis fin de partie à deux unités
cargo run --release --example benchmark -- 2
cargo run --release --example benchmark -- 6 --endgame
```

## Organisation des fichiers

| Fichier | Rôle |
|---|---|
| `src/model.rs` | Types du jeu : peuples, unités, actions, contrôleurs, format JSON |
| `src/engine.rs` | Carte, placement, actions légales, application des règles |
| `src/ai.rs` | Évaluation, alpha-bêta exact, stratégies séquentielle et Rayon |
| `src/service.rs` | Partie partagée, tours humains et tours de l'IA (Tokio) |
| `src/main.rs`, `web/` | Serveur HTTP et interface, fournis |
| `tests/`, `examples/` | Tests, duels et mesures |
| `docs/` | Sujet et notes de travail |

## Aides

Le code, les tests ajoutés et les programmes d'exemple (sauf `benchmark.rs`, fourni) ont été écrits
avec l'IA Claude. Les détails sont dans le rapport.

## Limites connues

- **Niveaux V et VI lents à l'ouverture :** la recherche va toujours jusqu'à la profondeur demandée
  (5 ou 6), sans limite de temps. Pour interrompre un calcul, il faut arrêter le serveur.
- **Un seul calcul d'IA à la fois :** une seconde demande est refusée. Si la page est rechargée
  pendant un calcul, l'IA ne peut rejouer qu'une fois ce calcul terminé.
- **Une seule partie, en local :** elle est commune à tous les onglets, sans sauvegarde ni jeu en
  réseau. Deux humains jouent sur le même écran.
