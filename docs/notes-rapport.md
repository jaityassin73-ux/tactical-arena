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
  À confirmer.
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
  corrigée.

 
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

## Exercice 4 : évaluation, alpha-bêta, Rayon

### Formules
- États terminaux d'abord (`terminal_score`) : victoire de `root` +1 000 000, défaite
  −1 000 000, nul 0.
- `evaluate_material` (comparaison) : somme des valeurs des unités vivantes de `root` moins
  celle de l'adversaire ; soldat 100, archer 110, cavalier 150 (`match` exhaustif sur `Kind`).
  Les PV restants sont ignorés.
- `evaluate` (utilisée par le jeu) :
  - valeur d'une unité vivante = V − V × PV perdus / (2 × PV max) (division entière) ; une
    unité perd donc au plus la moitié de sa valeur avant de mourir. Unité morte : 0.
  - matériel = somme pour `root` − somme adverse ;
  - distance = somme, pour chaque unité vivante des **deux** camps, de sa distance de
    Chebyshev à l'ennemi vivant le plus proche ;
  - score = matériel × 100 − signum(matériel) × distance : en tête on cherche le contact,
    mené on s'éloigne, à égalité la distance est ignorée.
- Symétrie : la distance est la même vue des deux camps et le matériel change de signe,
  donc `evaluate(g, Blue) == −evaluate(g, Red)` (vérifié par
  `evaluation_is_relative_and_terminal`).

### Preuve du facteur 100
- Distance maximale entre deux cases d'une grille 8×8 : 7. Au plus 12 unités vivantes :
  distance totale ≤ 12 × 7 = 84.
- Un matériel non nul vaut au moins 1 en valeur absolue (entiers), donc
  |matériel × 100| ≥ 100 > 84 : la distance ne peut pas changer le signe du score.
- Deux matériels différents diffèrent d'au moins 1, donc leurs scores d'au moins 100 − 84 > 0 :
  la distance ne peut jamais faire préférer un matériel plus faible. Elle ne départage que
  des positions de même matériel.
- La victoire domine : matériel ≤ 2 × (100 + 110 + 150) = 720, donc score non terminal
  ≤ 720 × 100 + 84 = 72 084 < 1 000 000. Pas de débordement d'`i32`.

### Critères étudiés mais non retenus
Deux critères ont été testés en duels IA contre IA, dans une conversation séparée (voir
« Ressources et aides ») :
- Danger : un ennemi non au repos est à une distance inférieure ou égale à son déplacement
  plus sa portée, sans tenir compte des obstacles. Il faisait plutôt perdre.
- Capacité spéciale disponible : écartée, car elle aide à la profondeur 2 mais fait perdre à
  la profondeur 1, donc pas de gain régulier.

Chaque ligne oppose mon évaluation avec le critère à la même sans lui. Mesures faites par
Claude dans la conversation séparée, sur son prototype.

| Critère ajouté | Prof. 1, 800 parties : gagné / nul / perdu | Prof. 2, 300 parties : gagné / nul / perdu |
|---|---|---|
| Danger, malus de 10 % de la valeur | 16 / 64 / 20 % | 6 / 82 / 12 % |
| Capacité disponible, +10 points | 26 / 42 / 32 % | 22 / 65 / 13 % |

Les autres n'ont pas été testés ; les raisons ci-dessous sont des arguments, pas des mesures :
- Mobilité (nombre de cases atteignables) : non testé. Il faudrait un BFS par unité à chaque
  feuille.
- Garde active : non testé. Elle ne change qu'un seul dégât, que la recherche voit dans les PV
  quelques coups plus loin.
- Repos : non testé. Il ne dure qu'un tour, et la recherche le prend déjà en compte via
  `legal_actions`.
- Obstacles : non testé. La distance de Chebyshev les ignore ; une distance « réelle » (BFS)
  serait plus juste mais plus chère. Limite connue de mon évaluation.

### Recherche
- `alpha_beta` : Max quand `game.turn == root`, Min sinon (pas de negamax : −i32::MIN
  déborde). Coupure dès que alpha ≥ bêta. Profondeur exacte, sans limite de temps ni de
  nœuds. Chaque enfant = `simulated(action)`, un tour complet sans journal.
- Racine (`search_report_with`) : ordre de `legal_actions` (non trié), chaque coup évalué
  par `score_action` avec une fenêtre complète `i32::MIN..i32::MAX` à profondeur − 1 :
  score exact et indépendant des autres coups. `par_iter()` si parallèle, `iter()` sinon,
  même fonction : Rayon seulement à la racine, pas d'alpha/bêta partagés, donc résultat
  identique dans les deux modes.
- `select` : `max_by_key` renvoie le **dernier** maximum (garanti par la documentation de
  Rust) → à égalité, la dernière action dans l'ordre initial. Le TP5 faisait l'inverse avec
  `Reverse`.
- `completed_depth` = profondeur demandée, ou 0 s'il n'y a aucune action.
- Choix de l'évaluation sans changer les signatures publiques : enum
  `Evaluation { Material, Positional }` passé aux versions `…_with` ; `alpha_beta`,
  `score_action` et `search_report` appellent ces versions avec `Positional`. Les
  stratégies n'ont pas de champ en plus, car les tests les construisent avec `{ depth }`.
- `strategy` : `match` sur le contrôleur du camp qui joue → `None` pour un humain, sinon
  `Box<dyn Strategy>` séquentielle ou parallèle à `difficulty.depth()`.

### Tri des coups (dans la récursion seulement)
- Tri **stable** par catégorie (`sort_by_key`) : il ne fait que réordonner, aucun coup n'est
  supprimé, et à catégorie égale l'ordre de `legal_actions` est gardé (déterminisme).
- Étape A : attaques (normale, volée, assaut) → déplacement seul → garde → passage.
- Étape B : éliminations d'abord → autres attaques → déplacement seul → garde → passage.
  Les dégâts viennent de `Game::hit` (engine.rs), extraite d'`activate` : la même fonction
  sert au moteur et au tri, la règle des dégâts (bonus de capacité, garde) n'existe qu'une
  fois.
- Étape C (version actuelle) : même ordre que B, mais avec `sort_by_cached_key`, stable lui
  aussi, qui calcule la clé une seule fois par action.
- Le tri ne change pas la valeur calculée (alpha-bêta exact), seulement le nombre de coupures.

### Mesures (benchmark fourni, `--release`, Mac 12 cœurs, 12 threads Rayon, 4 positions)
Médiane de 3 exécutions. Les trois versions ne diffèrent que par le tri.

| Position, profondeur | A séquentiel | A Rayon | B séquentiel | B Rayon | C séquentiel | C Rayon |
|---|---|---|---|---|---|---|
| ouverture, 3 | 250,4 ms | 39,9 ms | 372,7 ms | 57,2 ms | 276,4 ms | 46,3 ms |
| ouverture, 4 | 2,353 s | 363,7 ms | 2,037 s | 267,2 ms | 1,725 s | 264,8 ms |
| fin de partie, 3 et 4 | 19–36 µs | 161–311 µs | 21–36 µs | 127–240 µs | 19–36 µs | 207–324 µs |

- Accélération Rayon (séquentiel / Rayon) : A ×6,3 (p3) et ×6,5 (p4) ; B ×6,5 (p3) et ×7,6
  (p4) ; C ×6,0 (p3) et ×6,5 (p4).
- B contre A, éliminations en premier : **plus lent à profondeur 3** (+49 % en séquentiel),
  **plus rapide à profondeur 4** (−13 % en séquentiel, −27 % avec Rayon).
- Cause principale du ralentissement de B : `sort_by_key` recalcule la clé à chaque
  comparaison (`hit` + recherche de la cible). C ne change que ce point et gagne en
  séquentiel 26 % à profondeur 3 et 15 % à profondeur 4.
- B a été remesuré juste après C, dans la même session : 370,3 ms / 48,7 ms (p3) et
  2,049 s / 279,7 ms (p4). Le gain séquentiel est confirmé (25 % et 16 %). Avec Rayon, il
  n'est que d'environ 5 %, de l'ordre de la variation entre deux exécutions.
- C contre A, en séquentiel : encore 10 % plus lent à profondeur 3, 27 % plus rapide à
  profondeur 4. A n'a pas été remesuré dans cette session.
- Fin de partie : arbre minuscule (quelques µs) ; Rayon y est plus lent que le séquentiel,
  le coût de répartir le travail dépasse le calcul.
- Duel `examples/duel.rs`, lancé par moi : évaluation du jeu (`evaluate`) contre matériel
  seul (`evaluate_material`), 100 graines, camps échangés pour chaque graine, 200 parties.
  Même peuple pour les deux camps, qui change avec la graine (graine % 8). Résultats de
  `evaluate` :
  - profondeur 1 : 103 gagnées, 96 nulles, 1 perdue ;
  - profondeur 2 : 54 gagnées, 146 nulles, 0 perdue ;
  - victoires en Bleus / en Rouges, sur 100 parties chacun : 63 / 40 à la profondeur 1,
    36 / 18 à la profondeur 2. Jouer en premier est un avantage ;
  - Germains : 22 victoires sur 24 à la profondeur 1.

### Exemples tactiques
Positions construites à la main dans `examples/tactique.rs`. Chaque évaluation choisit son coup à
la même profondeur, de 1 à 4.
- Cible à blesser : le matériel seul passe aux profondeurs 1 à 4, car il ignore les PV ;
  l'évaluation du jeu attaque.
- Unité menacée : à la profondeur 1, l'évaluation du jeu avance un soldat à 1 PV en D4, à portée
  du cavalier. À la profondeur 2, elle voit la réponse adverse et recule en B4.
- Cavalier bloqué, profondeur 3 : l'IA passe, car attaquer tout de suite ou plus tard donne le
  même score, 2792. À égalité, la dernière action l'emporte, et `Pass` est toujours la dernière.
- Coût d'un appel sur mon Mac : 8 ns pour `Material`, 127 ns pour `Positional`.

### Limite sur les victoires
- Toutes les victoires valent 1 000 000, quelle que soit la profondeur où elles arrivent :
  l'IA peut préférer une victoire plus lointaine à une victoire immédiate si elles ont le même
  score (départage par le dernier coup), et donc la retarder. Même chose pour les défaites :
  elle ne cherche pas à les retarder.
- Un bonus pour les victoires rapides, calculé avec `game.ply`, a été testé dans la même
  conversation séparée que les critères ci-dessus, sur 520 parties : sans effet. Il n'a donc
  pas été ajouté.
- Sans effet sur `all_levels_take_win` : les deux archers sont enfermés et les seuls coups
  gagnants (attaque, volée) gagnent immédiatement.

### Tests
- Après l'exercice 4 : 25 / 29 (étapes A, B et C). Les 4 échecs restants sont les tests
  de `ai_turn` (exercice 5).

## Exercice 5 : tour de l'IA asynchrone

### Choix faits
- Ordre dans `ai_turn` : créneau de calcul → verrou, contrôles (révision, partie en cours,
  camp joué par une IA), copie → verrou relâché → calcul dans `spawn_blocking` → verrou
  repris, révision revérifiée → `apply_action`, journal, révision + 1.
- `try_acquire_owned` et non `acquire` : la seconde demande est refusée tout de suite au lieu
  d'attendre son tour.
- Le permis part dans la tâche, qui le rend avec le rapport. Si la requête est abandonnée
  (page rechargée), la tâche `spawn_blocking` déjà lancée continue : le créneau reste donc
  occupé jusqu'à la fin du calcul. Alternative écartée : garder le permis dans `ai_turn`, il
  serait libéré trop tôt et deux gros calculs pourraient tourner ensemble.
- `strategy(&game)` sert aussi de contrôle : `None` veut dire que le camp est humain.
- Erreurs : tâche qui panique (`JoinError`), absence de coup et coup refusé deviennent des
  `Err(String)`, sans `unwrap`. Le calcul travaille sur une copie, la partie reste intacte.
- Révision : chaque coup et chaque nouvelle partie l'augmentent. Si elle a changé pendant le
  calcul, le coup est jeté.
- Journal : la ligne de l'IA (camp et `completed_depth`) est placée avant les lignes du coup.
  On note la longueur du journal avant `apply_action`, puis on insère la ligne à cet endroit
  une fois le coup accepté : un coup refusé ne laisse aucune trace.
  Exemple réel : « IA des Bleus : recherche exacte à la profondeur 2. », puis « Bleus :
  Cavalier #5 va en B3. »

### Réponses aux questions du rapport
- **Pourquoi `Send` ?** La stratégie est créée dans `ai_turn`, puis déplacée vers le thread de
  `spawn_blocking`. `Send` garantit que ce déplacement entre threads est sûr. Sans lui, le
  compilateur refuserait la `Box<dyn Strategy>` dans la tâche.
- **Pourquoi `&Game` dans le trait ?** L'IA a seulement besoin de lire la partie. L'emprunt
  partagé l'empêche de la modifier et évite une copie à l'appel ; les branches de Rayon peuvent
  aussi lire le même état en même temps. Les simulations travaillent sur leurs propres copies.
- **Pourquoi asynchrone ne veut pas dire parallèle ?** L'asynchronisme permet de faire autre
  chose pendant une attente, même sur un seul thread. Le parallélisme exécute plusieurs calculs
  au même instant sur plusieurs cœurs. Ici Tokio gère les attentes et Rayon le parallélisme ; en
  mode séquentiel, `ai_turn` reste asynchrone alors que la recherche n'utilise qu'un cœur.
- **Pourquoi ne pas garder le mutex pendant la recherche ?** Toutes les autres requêtes
  (afficher l'état, créer une partie) attendraient la fin du calcul. On travaille sur une copie,
  et la révision remplace le verrou pour détecter un changement.
- **Pourquoi paralléliser à la racine ?** Les branches racine sont indépendantes et assez
  grosses pour compenser le coût de répartition, sans alpha/bêta à partager. À chaque nœud, il
  y aurait beaucoup de petites tâches, et il faudrait partager les bornes ou perdre des coupures.

### Limite
- Si une nouvelle partie est créée pendant un calcul, son tour IA est refusé tant que l'ancien
  calcul n'est pas fini. L'interface propose de relancer.

### Tests
- Après l'exercice 5 : 29 / 29, aucun avertissement clippy.
- Quatre contrôles temporaires, hors du dépôt, ont aussi réussi : ordre du journal, partie
  remplacée pendant le calcul, requête abandonnée (créneau toujours occupé), tâche qui panique
  (erreur renvoyée, partie intacte, créneau libéré). Les tests fournis ne couvrent pas ces cas.

## Exercice 6 : tests

Cinq tests dans `tests/extra.rs`, en plus des 29 fournis, qui ne sont pas modifiés.

### Rôle de chaque test
- `deplacement_sur_case_occupee_refuse` (tour composé invalide) : un déplacement vers une case
  occupée, suivi d'une attaque, est refusé en entier et la partie reste identique, journal
  compris. Une fois la case libérée, le même coup passe.
- `ia_passe_si_seul_coup` (cas limite d'IA) : la seule unité du camp est au repos, donc `Pass`
  est le seul coup légal. L'IA le renvoie avec la profondeur demandée, dans les deux modes.
- `partie_remplacee_pendant_le_calcul` (concurrence) : la partie est remplacée pendant que l'IA
  calcule. L'ancien coup est refusé et la nouvelle partie reste intacte. Pas de `sleep` :
  `tokio::join!` lance d'abord `ai_turn`, qui rend la main en attendant le calcul.
- `partie_finie_refuse_tout` : humain et IA sont refusés quand la partie est finie. Le même
  tour est accepté sur la même partie encore en cours, donc le refus vient bien de la fin.
- `parties_au_hasard` : 100 parties à graines fixes, coups tirés dans `legal_actions`. Après
  chaque coup : une unité par case, aucune sur un obstacle, PV sous le maximum, changement de
  camp. Toutes les parties se terminent en 80 tours au plus.

### Vérification des tests
Chaque règle a été cassée une par une, dans une copie hors du dépôt. Le test visé a échoué à
chaque fois.

| Test | Règles cassées |
|---|---|
| `deplacement_sur_case_occupee_refuse` | case occupée acceptée ; légalité non vérifiée dans `apply_action` |
| `ia_passe_si_seul_coup` | repos ignoré ; `Pass` retiré à la racine ; profondeur annoncée fausse ; mauvaise profondeur en parallèle seulement |
| `partie_remplacee_pendant_le_calcul` | révision non revérifiée ; créneau libéré avant le calcul |
| `partie_finie_refuse_tout` | fin de partie non vérifiée dans `human_turn`, puis dans `ai_turn` |
| `parties_au_hasard` | deux unités par case ; obstacles traversables ; attaque qui soigne ; camp inchangé ; pas de limite de tours |

### Résultat
- 34 / 34 : 29 tests fournis et 5 ajoutés, aucun avertissement clippy.
- Le test de concurrence a été lancé 60 fois de suite : 60 réussites.

## Exercice 6 : mesures

### Protocole
- Apple M4 Pro, 12 cœurs (8 rapides, 4 économes), 48 Go, 12 threads Rayon, mode release.
- Commandes : `cargo run --release --example mesures`, puis avec `-- --longue`.
- Médiane de 5 répétitions, 3 pour la profondeur 5. Chaque temps couvre 4 décisions.
- Mesures lancées par moi.

### Résultats
#### Ouverture (médiane de 5 répétitions, 3 pour la profondeur 5)

| Profondeur | Ts (séquentiel) | Tp (Rayon) | S = Ts / Tp |
|---|---|---|---|
| 1 | 203.08µs | 418.38µs | 0.49 |
| 2 | 11.48ms | 2.48ms | 4.64 |
| 3 | 275.25ms | 47.04ms | 5.85 |
| 4 | 1.71s | 308.34ms | 5.55 |
| 5 | 24.14s | 4.00s | 6.03 |

#### Fin de partie 3 contre 3 (médiane de 5 répétitions)

| Profondeur | Ts (séquentiel) | Tp (Rayon) | S = Ts / Tp |
|---|---|---|---|
| 1 | 45.79µs | 351.62µs | 0.13 |
| 2 | 1.47ms | 638.04µs | 2.30 |
| 3 | 17.31ms | 4.46ms | 3.89 |
| 4 | 76.72ms | 16.31ms | 4.70 |
| 5 | 477.10ms | 108.35ms | 4.40 |
| 6 | 1.09s | 223.66ms | 4.85 |

#### Fin de partie du benchmark (médiane de 5 répétitions)

| Profondeur | Ts (séquentiel) | Tp (Rayon) | S = Ts / Tp |
|---|---|---|---|
| 1 | 4.08µs | 167.83µs | 0.02 |
| 2 | 10.62µs | 164.88µs | 0.06 |
| 3 | 15.25µs | 179.00µs | 0.09 |
| 4 | 19.67µs | 132.83µs | 0.15 |
| 5 | 28.38µs | 196.71µs | 0.14 |
| 6 | 31.12µs | 167.29µs | 0.19 |

#### Coût des évaluations, ouverture, séquentiel (médiane de 5 répétitions)

| Profondeur | Material | Positional | Positional / Material |
|---|---|---|---|
| 1 | 94.79µs | 115.58µs | 1.22 |
| 2 | 6.43ms | 11.02ms | 1.71 |
| 3 | 262.20ms | 277.16ms | 1.06 |
| 4 | 1.03s | 1.69s | 1.64 |

### Interprétation
- Rayon perd à la profondeur 1 et sur la fin de partie du benchmark : le calcul est trop court
  pour compenser le coût de répartition.
- L'accélération est d'environ 6 au mieux pour 12 threads. Explication probable, non mesurée :
  les branches racine sont de tailles inégales et les cœurs n'ont pas tous la même vitesse.
- Coût des évaluations : c'est le temps de toute la recherche, coupures comprises, et non celui
  de la fonction d'évaluation seule.
- **Ouverture à la profondeur 6 : non mesurée.**

## Ressources et aides

- Sujet `docs/sujet.pdf`, tests fournis `tests/rules.rs`, `examples/benchmark.rs` fourni.
- Corrigés du TP5 : `main.rs` pour le style ; `tp5.rs` pour la structure minimax /
  `score_move` / départage / `par_iter`.
- Corrigé du TP6 : `service.rs` pour `spawn_blocking` et les erreurs de tâche.
- `web/app.js` : format des cases et des unités dans le journal.
- Documentation de `rand` 0.9 (`SliceRandom::shuffle`) et de `std::collections`.
- **IA (Claude, dont Claude Code) :**
  - a proposé les plans et l'évaluation ;
  - a écrit le code des exercices 1 à 5, y compris `examples/duel.rs` ;
  - a écrit les 5 tests de l'exercice 6 (`tests/extra.rs`) et vérifié qu'ils échouent quand on
    casse les règles testées ;
  - a écrit le programme de mesures `examples/mesures.rs` et mis à jour le README ; les mesures
    de l'exercice 6 ont été lancées par moi ;
  - a écrit `examples/tactique.rs` dans une conversation séparée ;
  - a relu le code, lancé les tests et les mesures, et rédigé ces notes ;
  - a testé, dans une conversation séparée, le danger, la capacité disponible et le bonus de
    victoire rapide (duels IA contre IA).
- J'ai validé chaque étape.
- Parties écrites par moi : [à compléter]
