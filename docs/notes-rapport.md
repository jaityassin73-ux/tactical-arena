# Notes brutes pour le rapport

## Exercice 1 : enums, stats, carte, placement

### Choix faits
- `People` (8 variantes) et `Kind` (Soldier, Archer, Cavalry) : noms exacts du contrat JSON,
  car serde sérialise le nom de la variante tel quel.
- `Kind::ALL` dans l'ordre soldat, archer, cavalier : `Game::new` le parcourt pour attribuer
  les identifiants (Bleus 0–5, Rouges 6–11).
- `Kind::label` et `Kind::base` : `match` exhaustif, sans bras `_`.
- `People::stats` : on part de `kind.base()`, puis un `match (self, kind)` ajoute
  `PEOPLE_BONUS` (= 1) à une seule statistique. Le dernier bras `_ => {}` veut dire « pas de
  bonus » pour les 16 autres paires ; l'écrire en entier (24 bras) aurait alourdi le code.
  À confirmer avec le binôme.
- `connected` : BFS sur les 4 voisins orthogonaux (`Pos::neighbors` filtré sur même ligne ou
  même colonne), puis comparaison du nombre de cases visitées au nombre de cases praticables.
- `generate_map` : `StdRng::seed_from_u64(seed)`, on mélange les 64 cases, les 4 premières
  deviennent des rochers (`ROCK_COUNT`) et les 4 suivantes des forêts (`FOREST_COUNT`).
  Si la carte n'est pas connexe, nouveau tirage complet avec le même générateur (la suite
  continue, donc le résultat reste reproductible).
  Alternative écartée : poser les obstacles un par un en vérifiant à chaque fois (plus de code).
- Placement : on mélange les cases praticables avec `spawn_rng` et chaque unité prend la
  suivante. Tirage sans remise, sans zone par camp. Il y a toujours 56 cases praticables
  pour 12 unités.
- Petite fonction `all_positions()` : la boucle « toutes les cases » servait à 4 endroits.

### Faits pour les questions du rapport
- Enums plutôt qu'entiers : le compilateur refuse une valeur inexistante, et le `match`
  exhaustif signale tout cas oublié quand on ajoute une variante.
- `Copy` : petits types sans allocation, passés par valeur sans `clone()`. `PartialEq` :
  comparaisons et `assert_eq!` dans les tests. `Serialize`/`Deserialize` : échange JSON
  avec l'interface web.
- PV courants (`Unit::hp`) séparés des stats (`Unit::stats.hp`, PV max) : les dégâts ne
  modifient pas les caractéristiques, et on garde le maximum (utile à l'affichage et à l'IA).
- Bonus non cumulable : `stats()` part de `kind.base()`, qui construit une nouvelle valeur à
  chaque appel ; le bonus est ajouté une seule fois et le résultat est stocké dans l'unité à
  sa création, jamais réappliqué.
- Pourquoi BFS : il visite toute la zone connexe depuis une case, chaque case une fois
  (au plus 64). Le même outil, borné par la distance, servira pour `reachable` (exercice 2).
- Pourquoi `VecDeque` : file FIFO, `push_back` et `pop_front` en temps constant. Un `Vec`
  donnerait une pile (`pop`) ou un `remove(0)` qui décale tout le tableau.
- Pourquoi l'ensemble des visités (`HashSet<Pos>`) : il empêche de revisiter une case (sinon
  on boucle sans fin) et de la compter deux fois ; `insert` renvoie `false` si la case y
  est déjà. Sa taille finale sert de compteur.
- Taux de cartes refusées : environ 10 %. Mesure : simulation Python de 200 000 tirages
  uniformes de 8 obstacles sur 8×8 avec la même règle de connexité, 20 010 cartes non
  connexes (10,01 %). Ce n'est pas le générateur Rust, mais le mélange étant uniforme, la
  proportion attendue est la même.

### Tests
- Après l'exercice 1 : 6 / 29 (`base_stats`, `every_people_has_one_bonus`,
  `difficulty_depths`, `twelve_units_and_unique_spawns`, `map_seeded_connected`,
  `randomized_deployment_covers_whole_map`).

### Difficultés
- Le texte du sujet PDF a dû être extrait avec PDFKit (aucun outil `pdftotext` sur le Mac).
- Une première explication disait que `Copy` empêchait l'accumulation du bonus : c'est faux,
  c'est le fait que `base()` crée une nouvelle valeur à chaque appel. Corrigé.
- Une première estimation disait que les cartes non connexes étaient « rares » : la mesure
  donne environ 1 tirage sur 10. Corrigé.

### Ressources et aides
- Sujet `docs/sujet.pdf`, tests fournis `tests/rules.rs`, corrigé du TP5 (`main.rs`) pour le style.
- Documentation de `rand` 0.9 (`SliceRandom::shuffle`) et de `std::collections`.
- **IA :**
  - Claude Code a proposé le plan, écrit le code de l'exercice 1 et rédigé ces notes.
  - Claude, dans une conversation séparée, a préparé CLAUDE.md et les consignes, relu le code
    et signalé les deux explications à corriger.
  - Nous avons validé les étapes et lancé les commandes. [À compléter : ce que chacun a relu
    et peut expliquer]
