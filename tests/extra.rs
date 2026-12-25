//! Tests ajoutés pour l'exercice 6, en complément des 29 tests fournis.
use rand::{rngs::StdRng, seq::IndexedRandom, SeedableRng};
use std::collections::HashSet;
use tactical_arena::{ai::*, model::*, service::Shared};

/// Partie entre humains sur un plateau sans obstacle : Bleus en colonne 1, Rouges en colonne 6.
fn plateau_vide() -> Game {
    let mut partie = Game::new(42, [People::Romans; 2], [Controller::Human; 2]);
    partie.tiles = [[Tile::Grass; SIZE]; SIZE];
    for unite in &mut partie.units {
        let colonne = if unite.team == Team::Blue { 1 } else { 6 };
        unite.pos = Pos::new(colonne, unite.id % 6 + 1);
    }
    partie
}

#[test]
fn deplacement_sur_case_occupee_refuse() {
    let mut partie = plateau_vide();
    // L'ennemi 6 serait à portée depuis (1, 2), mais l'allié 1 occupe déjà cette case.
    partie.units[6].pos = Pos::new(2, 3);
    let avant = partie.clone();
    let coup = Action::Activate {
        unit: 0,
        to: Some(Pos::new(1, 2)),
        effect: Effect::Attack { target: 6 },
    };
    assert_eq!(partie.apply_action(coup), Err(GameError::IllegalAction));
    assert_eq!(partie, avant);

    // Case libérée : le même coup passe, donc le refus venait bien de la case occupée.
    partie.units[1].pos = Pos::new(0, 0);
    assert!(partie.apply_action(coup).is_ok());
    assert_eq!(partie.turn, Team::Red);
}

#[test]
fn ia_passe_si_seul_coup() {
    let mut partie = plateau_vide();
    for unite in &mut partie.units {
        if unite.id != 0 && unite.id != 6 {
            unite.hp = 0;
        }
    }
    // La seule unité bleue vient de jouer : elle est au repos.
    partie.last[Team::Blue.index()] = Some(0);
    assert_eq!(partie.legal_actions(), vec![Action::Pass]);

    let depth = 3;
    let attendu = SearchReport {
        action: Some(Action::Pass),
        completed_depth: depth,
    };
    assert_eq!(SequentialStrategy { depth }.analyze(&partie), attendu);
    assert_eq!(ParallelStrategy { depth }.analyze(&partie), attendu);
}

#[tokio::test]
async fn partie_remplacee_pendant_le_calcul() {
    let mut ancienne = plateau_vide();
    // Le test ne dépend pas de la durée du calcul : sur ce runtime à un seul thread, ai_turn,
    // une fois en attente, ne reprend qu'après le bloc de remplacement, même si le calcul est
    // déjà fini.
    ancienne.controllers[Team::Blue.index()] = Controller::Ai {
        difficulty: Difficulty::Veteran,
        parallel: true,
    };
    let nouvelle = Game::new(7, [People::Greeks; 2], [Controller::Human; 2]);
    let service = Shared::new(ancienne);

    // join! lance d'abord ai_turn, qui rend la main en attendant le calcul : pas besoin de sleep.
    let (resultat, ()) = tokio::join!(service.ai_turn(0), async {
        assert_eq!(service.ai_slot.available_permits(), 0);
        service.session.lock().await.replace(nouvelle.clone());
    });

    // Le message prouve que le refus a lieu après le calcul, et pas avant.
    assert_eq!(
        resultat.err().as_deref(),
        Some("La partie a changé pendant le calcul de l'IA")
    );
    let session = service.session.lock().await;
    assert_eq!(session.game, nouvelle);
    assert_eq!(session.revision, 1);
}

#[tokio::test]
async fn partie_finie_refuse_tout() {
    let ia = Controller::Ai {
        difficulty: Difficulty::Recruit,
        parallel: false,
    };
    for controleur in [Controller::Human, ia] {
        let mut partie = plateau_vide();
        partie.controllers = [controleur; 2];
        let en_cours = Shared::new(partie.clone());
        partie.outcome = Outcome::Draw;
        let finie = Shared::new(partie.clone());

        // Les messages distinguent ce refus d'un autre, par exemple un coup illégal.
        if controleur.is_ai() {
            assert!(en_cours.ai_turn(0).await.is_ok());
            let erreur = finie.ai_turn(0).await.err();
            assert_eq!(erreur, Some(GameError::Finished.to_string()));
        } else {
            assert!(en_cours.human_turn(0, Action::Pass).await.is_ok());
            let erreur = finie.human_turn(0, Action::Pass).await.err();
            assert_eq!(
                erreur.as_deref(),
                Some("Tour humain obsolète ou non autorisé")
            );
        }
        let session = finie.session.lock().await;
        assert_eq!(session.game, partie);
        assert_eq!(session.revision, 0);
    }
}

/// Règles qui doivent rester vraies après n'importe quel coup.
fn verifier_unites(partie: &Game) {
    let mut occupees = HashSet::new();
    for unite in partie.units.iter().filter(|u| u.alive()) {
        assert!(occupees.insert(unite.pos), "deux unités sur la même case");
        let case = partie.tiles[usize::from(unite.pos.y)][usize::from(unite.pos.x)];
        assert!(case.passable(), "unité sur un obstacle");
        assert!(unite.hp <= unite.stats.hp, "PV au-dessus du maximum");
    }
}

#[test]
fn parties_au_hasard() {
    const PARTIES: u32 = 100;
    for graine in 0..PARTIES {
        // La graine fixe la carte et les coups : un échec peut être rejoué à l'identique.
        let mut hasard = StdRng::seed_from_u64(u64::from(graine));
        let peuples = [People::Romans, People::Germans];
        let mut partie = Game::new(graine, peuples, [Controller::Human; 2]);
        // Boucle bornée : si la limite de tours ne marche plus, le test échoue sans tourner sans fin.
        for _ in 0..MAX_TURNS {
            if partie.outcome != Outcome::Playing {
                break;
            }
            let camp = partie.turn;
            let coup = *partie.legal_actions().choose(&mut hasard).unwrap();
            partie.apply_action(coup).unwrap();
            verifier_unites(&partie);
            if partie.outcome == Outcome::Playing {
                assert_eq!(partie.turn, camp.other());
            }
        }
        assert_ne!(partie.outcome, Outcome::Playing, "graine {graine}");
    }
}
