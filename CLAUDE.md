# Tactical Arena : projet Rust ENSISA IR 3A (réalisé seul, noté)

Rendu : dimanche 3 janvier 2027, 18h00. Le sujet complet est dans `docs/sujet.pdf`.

**Ordre de priorité : le sujet, puis ce fichier, puis la skill `rust-best-practices`.**
Si deux règles se contredisent, signale-le et demande.

## Comment travailler avec moi

- Un seul exercice à la fois, dans l'ordre du sujet. Ne commence jamais le suivant sans mon accord.
- Avant de coder : relis la partie du sujet et les tests concernés, puis propose un plan court (idée, structures de données, fonctions). Attends ma validation.
- Après avoir codé : explique chaque fonction en français simple. Je dois pouvoir la défendre à l'oral et l'expliquer dans le rapport.
- Si le sujet est ambigu, pose la question. N'invente pas de règle de jeu.
- N'invente jamais une mesure, un résultat de test ou une source.
- Pas de commit ni de push sans mon accord.

## Style attendu par le prof

- « Simple is beautiful » : la solution la plus simple qui respecte le sujet. Pas d'abstraction, de module ou de générique « au cas où ».
- Noms de types, variables et fonctions en anglais, clairs. Commentaires en français, courts, qui expliquent le **pourquoi**, pas la ligne de code.
- `//!` en tête de fichier, `///` sur les fonctions publiques importantes.
- Des enums et un `match` exhaustif, pas des entiers ou des chaînes. Pas de `_ =>` sur nos propres enums si cela cache un oubli.
- `Option` pour une absence normale, `Result` pour un échec. Retour anticipé plutôt que des `if` imbriqués.
- `unwrap()` interdit hors des tests. `expect("message en français")` autorisé seulement pour un invariant interne, comme dans les corrigés. Jamais pour une donnée venant de l'utilisateur ou du réseau.
- Pas de nombres magiques : utiliser `SIZE`, `MAX_TURNS` ou une constante nommée.
- Notions du cours : enums, traits, `Box<dyn Trait>`, itérateurs, threads, `Arc`, `Mutex`, Rayon, Tokio. Pour toute autre notion (macros, `unsafe`, type state, lifetimes complexes), demande d'abord.
- Aucune nouvelle crate. Pas de `thiserror` ni d'`anyhow` : `GameError` est déjà fourni.

## Références du cours (`docs/cours/`, lecture seule)

| Fichier | À quoi il sert |
|---|---|
| `TP5/correction/src/tp5.rs` | **Corrigé du prof.** Minimax, `score_move`, départage, `par_iter` à la racine : modèle pour l'exercice 4 |
| `TP5/correction/src/main.rs` | **Corrigé du prof.** Enums, `match`, `Option`, `Result`, trait `Strategy` : modèle de style |
| `TP6/correction/src/service.rs` | **Corrigé du prof.** `spawn_blocking`, erreurs de tâche : modèle pour l'exercice 5 |
| `TP2` à `TP4`, fichiers `.rs` | Mes fichiers de TP et les squelettes. Pas des corrigés officiels |
| Les PDF de `TP2` à `TP6` | Énoncés : ils montrent les notions vues en cours |

- Au début de chaque exercice, lis seulement les références utiles à cet exercice.
- Inspire-toi de la méthode et du style, sans recopier : le morpion et Tactical Arena ont des règles différentes. Le TP5 choisit par exemple le **plus petit** coup à égalité, alors qu'ici il faut la **dernière** action.
- Ne modifie rien dans `docs/cours/`. Ce dossier est ignoré par git, car il ne fait pas partie du rendu.

## À ne pas toucher

- `web/`, `src/main.rs`, les signatures publiques et les noms JSON de `src/model.rs`.
- `tests/rules.rs` : les 29 tests fournis ne sont ni modifiés ni affaiblis (seul `cargo fmt` peut les reformater). Les tests ajoutés vont dans un autre fichier, `tests/extra.rs`.
- La logique du jeu reste en Rust, jamais en JavaScript.

## Pièges vérifiés dans le squelette et le sujet

- **rand est en 0.9.2 ici**, pas en 0.10 comme aux TP4 et TP6. Le trait est `rand::Rng`, pas `RngExt`. Ne change pas la version.
- `connected` : 4 voisins orthogonaux. `reachable` : 8 voisins, et en diagonale les **deux** cases latérales doivent être libres (terrain et unités).
- Une forêt bloque le déplacement comme un rocher, mais seuls les **rochers** bloquent l'assaut, même touchés à un coin.
- `Wait` n'est légal qu'avec un déplacement. La portée se calcule depuis la destination.
- `Pass` efface la restriction de repos du camp.
- Valider l'action complète **avant** toute mutation : une erreur laisse l'état strictement identique, journal compris.
- Le camp change et `ply` augmente aussi quand le coup termine la partie (vérifié par `ai_can_play_blue_and_red`). La victoire prime sur la limite de 80 tours.
- La garde absorbe 1 dégât de la **prochaine** attaque, puis disparaît.
- Alpha-bêta : fenêtre `i32::MIN` à `i32::MAX`. Pas de negamax, car `-i32::MIN` déborde. Coupure si `alpha >= beta`.
- À égalité à la racine : garder la **dernière** action dans l'ordre initial (`max_by_key` garde déjà le dernier maximum).
- Trier les coups ne doit en supprimer aucun. À la racine, garder l'ordre de `legal_actions`.
- Rayon seulement à la racine, jamais dans la récursion, sans alpha/bêta partagés.
- Profondeur exacte : ni limite de temps, ni limite de nœuds, ni approfondissement itératif.
- `evaluate(g, Blue) == -evaluate(g, Red)`, nul à 0, une victoire domine tout le reste.
- `ai_turn` : refuser tout de suite une seconde demande (`try_acquire`, pas `acquire`). Ne jamais garder le verrou pendant le calcul. Revérifier la révision avant d'appliquer le coup.

## Étapes et tests attendus

| Étape | Fichier | Tests qui doivent passer au total |
|---|---|---|
| Départ | squelette | 1 / 29 |
| Exercice 1 : enums, stats, carte, placement | `model.rs`, `engine.rs` | 6 / 29 |
| Exercice 2 : actions légales | `engine.rs` | 11 / 29 |
| Exercice 3 : application des règles | `engine.rs` | 21 / 29 |
| Exercice 4 : évaluation, alpha-bêta, Rayon | `ai.rs` | 25 / 29 |
| Exercice 5 : tour IA asynchrone | `service.rs` | 29 / 29 |
| Exercice 6 : tests ajoutés (5 minimum) et mesures | `tests/extra.rs` | tous |

Les tests ajoutés doivent inclure un tour composé invalide, un cas limite d'IA et un cas de concurrence.
Si le nombre de tests qui passent est différent, dis-le et explique pourquoi.

## À la fin de chaque étape

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test
```

- Donne le résultat réel des trois commandes. Aucun avertissement clippy dans le code écrit pour le projet ; ceux des fonctions pas encore faites sont normaux.
- Ne masque pas un avertissement avec `#[allow(...)]` sans me demander.
- Sur mon Mac, si l'édition de liens échoue avec « tapi error », préfixe la commande par `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk`.

## Notes pour le rapport

Après chaque exercice, ajoute quelques lignes dans `docs/notes-rapport.md` :

- choix faits et raison (structures, algorithme, alternatives écartées) ;
- faits utiles pour répondre aux « Questions pour le rapport » de l'exercice ;
- difficultés rencontrées ;
- ressources et aides utilisées, **IA comprise** : le sujet demande de citer toute aide externe.

Ce sont des notes brutes. Je rédige le rapport moi-même.
