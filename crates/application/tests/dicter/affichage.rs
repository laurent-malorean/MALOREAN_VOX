//! Montrer la dictée : panneau d'écoute (`dictee.montrer-le-demarrage`, `dictee.montrer-l-ecoute`,
//! `dictee.montrer-la-preparation`) et icône (`dictee.montrer-l-etat-dans-l-icone`).

use crate::fakes::Shown;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{EngineEvent, IconState, MicLevel, PanelView};

// @spec dictee.montrer-le-demarrage.sans-voyant
#[test]
fn while_starting_the_panel_shows_a_flat_level_and_no_indicator() {
    let mut rig = Rig::new();

    rig.tap();

    assert_eq!(rig.display.panel(), PanelView::Starting);
    assert!(!rig.display.shows_indicator());
    assert!(
        rig.display.levels().is_empty(),
        "aucun niveau reçu : la vue du démarrage montre le niveau 0"
    );
}

// @spec dictee.montrer-l-ecoute.niveau
#[test]
fn the_microphone_level_reaches_the_panel_and_no_text_does() {
    let mut rig = Rig::new();
    rig.listening();
    let shown_before = rig.display.log().len();

    rig.sends(EngineEvent::Level(MicLevel::new(0.4)));

    assert_eq!(
        rig.display.log()[shown_before..],
        [Shown::Level(MicLevel::new(0.4))],
        "le panneau ne reçoit que le niveau, aucun texte"
    );
    assert!(rig.writer.texts().is_empty());
}

// @spec dictee.montrer-l-ecoute.niveau-hors-bornes
#[test]
fn a_level_out_of_bounds_reaches_the_panel_at_the_nearest_bound() {
    let mut rig = Rig::new();
    rig.listening();

    rig.sends(EngineEvent::Level(MicLevel::new(1.7)));
    rig.sends(EngineEvent::Level(MicLevel::new(-0.2)));

    assert_eq!(rig.display.levels(), vec![1.0, 0.0]);
}

// @spec dictee.montrer-l-ecoute.voyant
#[test]
fn the_indicator_appears_when_listening_begins_and_not_before() {
    let mut rig = Rig::new();
    rig.preparing();
    assert!(!rig.display.shows_indicator());

    rig.sends(EngineEvent::Listening);

    assert!(rig.display.shows_indicator());
}

// @spec dictee.montrer-la-preparation.premier-usage
#[test]
fn the_preparation_message_stays_until_listening_begins() {
    let mut rig = Rig::new();
    rig.preparing();
    assert_eq!(rig.display.panel(), PanelView::Preparing);
    rig.at_ms(20_000);
    assert_eq!(rig.display.panel(), PanelView::Preparing);

    rig.sends(EngineEvent::Listening);

    assert_eq!(rig.display.panel(), PanelView::Listening);
}

// @spec dictee.montrer-la-preparation.langue-prete
#[test]
fn with_a_language_ready_listening_begins_without_the_preparation_message() {
    let mut rig = Rig::new();

    rig.listening();

    assert_eq!(
        rig.display.panels(),
        vec![PanelView::Starting, PanelView::Listening]
    );
}

// @spec dictee.montrer-la-preparation.annoncee-deux-fois
#[test]
fn a_preparation_announced_twice_is_shown_once() {
    let mut rig = Rig::new();
    rig.tap();

    rig.sends(EngineEvent::Preparing);
    rig.sends(EngineEvent::Preparing);

    assert_eq!(
        rig.display.panels(),
        vec![PanelView::Starting, PanelView::Preparing]
    );
    assert_eq!(rig.display.icon(), IconState::Dictating);
}

// @spec dictee.montrer-l-etat-dans-l-icone.preparation
#[test]
fn during_the_preparation_the_icon_shows_a_dictation_and_the_menu_offers_to_stop() {
    let mut rig = Rig::new();

    rig.preparing();

    assert_eq!(rig.display.icon(), IconState::Dictating);
    assert_eq!(rig.display.menu_item(), "Arrêter la dictée");
}

// @spec dictee.montrer-l-etat-dans-l-icone.demarrage
#[test]
fn while_starting_the_icon_shows_a_dictation_and_the_menu_offers_to_stop() {
    let mut rig = Rig::new();

    rig.tap();

    assert_eq!(rig.display.icons(), vec![IconState::Dictating]);
    assert_eq!(rig.display.menu_item(), "Arrêter la dictée");
}

// @spec dictee.montrer-l-etat-dans-l-icone.pendant-l-ecriture
#[test]
fn the_icon_shows_a_dictation_until_the_writer_is_done() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(&"a".repeat(2_000));
    rig.tap_and_end();
    assert_eq!(rig.writer.texts().len(), 1);
    assert_eq!(rig.display.icon(), IconState::Dictating);

    rig.writer.finish();
    rig.pump();

    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.menu_item(), "Démarrer la dictée");
}

// @spec dictee.montrer-l-etat-dans-l-icone.retour-au-repos
#[test]
fn once_the_text_is_written_the_icon_is_at_rest_and_the_menu_offers_to_start() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(
        rig.display.icons(),
        vec![IconState::Dictating, IconState::Idle]
    );
    assert_eq!(rig.display.menu_item(), "Démarrer la dictée");
}

/// Ce que fait un essai sur le banc d'essai.
type Gesture = fn(&mut Rig);

// @spec dictee.montrer-l-etat-dans-l-icone.retour-au-repos-apres-un-echec
#[test]
fn after_each_failure_the_icon_is_at_rest_and_the_menu_offers_to_start() {
    let failures: [(&str, Gesture); 4] = [
        ("échec de la préparation", |rig| {
            rig.preparing();
            rig.sends(EngineEvent::PreparationFailed);
        }),
        ("aucun micro", |rig| {
            rig.tap();
            rig.sends(EngineEvent::NoMicrophone);
        }),
        ("arrêt du moteur de dictée", |rig| {
            rig.listening();
            rig.sends(EngineEvent::Failed);
        }),
        ("10 s sans événement", |rig| {
            rig.tap();
            rig.at_ms(10_000);
        }),
    ];
    for (case, fail) in failures {
        let mut rig = Rig::new();
        fail(&mut rig);
        assert_eq!(
            rig.display.icons(),
            vec![IconState::Dictating, IconState::Idle],
            "{case}"
        );
        assert_eq!(rig.display.menu_item(), "Démarrer la dictée", "{case}");
    }
}
