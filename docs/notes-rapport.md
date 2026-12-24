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
 
## Exercice 2 : actions légales

### Choix faits
- `eligible` : vivante, du camp qui joue, et pas l'unité activée au dernier tour de ce camp
  (`last[turn]`). La fin de partie est testée dans `legal_actions`, pas ici.
- `reachable` : BFS borné, la file contient `(case, nombre de pas)` et on n'étend plus une
  case quand le nombre de pas atteint `movement`. Le BFS atteint chaque case d'abord par le
  plus court chemin, donc un seul ensemble `visited` suffit. 8 voisins ; en diagonale, les
  deux cases latérales doivent être libres (`free` : terrain praticable et aucune unité).
  Résultat dans un `Vec` (ordre du BFS) et non tiré du `HashSet`, dont l'ordre n'est pas fixe.
  La case de départ est exclue.
- `charge_clear` + `rock_touches_segment` : calcul entier, sans float. Coordonnées doublées :
  centre de la case (x, y) = (2x+1, 2y+1), case = carré fermé [2x, 2x+2] × [2y, 2y+2].
  Le signe du produit vectoriel indique de quel côté de la droite est chaque coin du rocher ;
  si les 4 coins sont strictement du même côté, pas de contact, sinon (signes mélangés ou 0)
  le segment touche, coins compris. On ne regarde que le rectangle englobant de `from` et
  `target` : le segment ne peut pas en sortir. Seuls les rochers bloquent l'assaut.
  Exemple : de (3,3) à (4,4) avec un rocher en (4,3) : A = (7,7), B = (9,9), coins
  (8,6), (10,6), (8,8), (10,8) → signes −, −, 0, − : contact au coin (8,8), assaut bloqué.
- `effects_at` : toutes les portées depuis `pos` (destination éventuelle), en Chebyshev.
  `Guard` ajoutée une seule fois hors de la boucle des cibles ; `Volley` à la portée normale ;
  `Charge` jusqu'à `CHARGE_RANGE` (= 2) si `charge_clear`. `match` exhaustif sur `Kind`.
- `legal_actions` : vide si la partie est finie ; sinon, pour chaque unité éligible, effets
  sur place (`to: None`), puis pour chaque destination `Wait` et les effets depuis celle-ci ;
  `Pass` à la fin.
- Pas de doublon par construction (aucun filtrage) : chaque unité une fois, `reachable` sans
  doublon et sans la case de départ (sinon « rester sur place » existerait avec `None` et
  avec `Some(position actuelle)`), chaque effet une fois.
- `Wait` seulement avec un déplacement : sans déplacement, ce serait un faux `Pass` qui
  mettrait l'unité au repos au lieu d'effacer la restriction, et une branche inutile pour l'IA.

### Faits utiles
- Les 5 tests ajoutés n'appellent que `reachable` / `legal_actions` : `path_blocked`,
  `diagonal_step_and_blocked_corner`, `charge_checks_final_position`,
  `diagonal_attack_uses_chebyshev`, `long_diagonal_charge_and_off_axis_rock`.
- `charge_cannot_cross_rocks`, `volley_after_move`, `cavalry_special_range`,
  `move_then_attack_same_turn` et `guard_once_and_cooldown` passent leurs vérifications de
  `legal_actions` mais échouent ensuite sur `apply_action` (`Incomplete`, exercice 3).
- Dans `path_blocked`, le cavalier en (3,3) est bloqué dès le premier pas vers (4,2) : la
  case latérale (4,3) est un rocher.

### Tests
- Après l'exercice 2 : 11 / 29.

### Difficultés
- Première explication de `path_blocked` fausse (elle plaçait le blocage au second pas) ;
  corrigée à notre demande. [À compléter : qui l'a repéré]

 
## Exercice 3 : application des règles

### Choix faits
- `winner` : `match` exhaustif sur `outcome` (`Won(t)` → `Some(t)`, `Playing | Draw` → `None`).
- `apply_action` : d'abord `Finished` si la partie est terminée (avant `legal_actions`, qui
  est vide en fin de partie, sinon on renverrait `IllegalAction`), puis `IllegalAction` si
  l'action complète n'est pas dans `legal_actions()`, puis seulement `apply_legal(action, true)`.
  Aucune mutation avant la fin des contrôles : rien à annuler, pas de clone de sauvegarde.
- `apply_legal`, ordre : `Pass` efface le repos du camp ; sinon déplacement, effet
  (`match` exhaustif sur `Effect`), garde de la cible, repos (`last`) ; puis `ply += 1`,
  victoire (camp adverse sans unité vivante) **avant** le nul (`ply >= MAX_TURNS`), et
  changement de camp dans tous les cas, même en fin de partie.
- Capacité consommée seulement dans les bras `Guard`, `Volley` et `Charge`. Dégâts :
  `attack`, + `SPECIAL_DAMAGE` (= 1) pour volée et assaut. Garde : − `GUARD_ABSORB` (= 1)
  sur la prochaine attaque reçue, puis `shield = false`. PV en `saturating_sub`.
- Fonction privée `activate` pour la partie « unité activée », afin que `apply_legal`
  reste lisible ; deux petites fonctions `cell_label` et `unit_label` pour le journal.
- Journal seulement si `record` : mêmes notations que `web/app.js` (case D5 = lettre pour x,
  y + 1 ; unité #5 = id + 1), nom du type avec `Kind::label` (et non les noms par peuple de
  l'interface, qui n'existent qu'en JavaScript). Quand `record` vaut false, aucune chaîne
  n'est construite (`String::new()` n'alloue rien).
  Exemple réel : « Bleus : Soldat #2 attaque Soldat #7 : 1 dégât(s) (garde : 1 absorbé),
  éliminé. »

### Réponses aux questions du rapport
- **Option pour le vainqueur, Result pour appliquer un coup** : ne pas avoir de vainqueur est
  un cas normal (partie en cours ou nulle), pas une erreur → `Option`. Un coup refusé est un
  échec que l'appelant doit traiter et expliquer (`Finished` ou `IllegalAction`) → `Result`,
  que l'on ne peut pas ignorer sans avertissement.
- **Valider avant de muter** : si on modifiait d'abord (déplacement), puis découvrait que
  l'attaque est invalide, il faudrait tout annuler à la main, au risque d'oublier un champ
  (position, journal, repos…). En validant d'abord avec `legal_actions` (`&self`, lecture
  seule), une erreur laisse l'état strictement identique (`invalid_composite_is_atomic`).
- **Éviter deux emprunts mutables du même vecteur** : on emprunte d'abord l'attaquant
  (`&mut self.units[a]`), on le modifie et on copie dans des variables locales ce qui sert
  ensuite (dégâts, type). Cet emprunt n'est plus utilisé, il se termine ; on emprunte alors la
  cible (`&mut self.units[t]`). Jamais deux `&mut` vivants en même temps, vérifié par le
  compilateur, sans `split_at_mut`, sans clone ni `unsafe`. L'accès direct par indice repose
  sur l'invariant « id = indice » (créé dans `Game::new`, vérifié par
  `twelve_units_and_unique_spawns`) ; une unité morte garde sa place dans le vecteur.

### Tests
- Après l'exercice 3 : 21 / 29 (le CLAUDE.md disait 20 ; mis à jour).
- Deux tests passent sans être de vrais tests de l'exercice 3 :
  - `human_vs_human_both_sides` : il attend que `ai_turn` refuse, et le squelette de
    `ai_turn` renvoie toujours une erreur ;
  - `alpha_beta_agrees_with_minimax` : `alpha_beta` et `evaluate` valent encore 0 partout,
    le test compare 0 à 0. Il ne prouvera quelque chose qu'à l'exercice 4.

### Ressources et aides
- Sujet page 5, tests fournis `tests/rules.rs`, `web/app.js` (format des cases et des unités).
- **IA :**
  - Claude Code a proposé le plan, écrit tout le code de l'exercice 3, y compris `winner` et
    `apply_action` (à notre demande, alors que le plan prévoyait que nous les écrivions),
    lancé `cargo fmt`, `cargo clippy` et `cargo test`, et rédigé ces notes.
  - Nous avons validé le plan et choisi le format du journal (notations de `web/app.js`).
    [À compléter : ce que chacun a relu et peut expliquer]
