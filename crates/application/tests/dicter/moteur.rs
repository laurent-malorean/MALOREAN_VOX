//! Le moteur de dictée : échec de la préparation (`dictee.echec-de-preparation`), arrêt du moteur de dictée
//! (`dictee.arret-du-moteur`), aucun micro (`dictee.aucun-micro`).

use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{Beep, EngineEvent, EngineSignal, IconState, Notice, PanelView};

const STOPPED: PanelView = PanelView::Notice(Notice::DictationStopped);
const PREPARATION_FAILED: PanelView = PanelView::Notice(Notice::PreparationFailed);
const NO_MICROPHONE: PanelView = PanelView::Notice(Notice::NoMicrophone);

/// Vrai si la dictée est revenue au repos : la dernière icône reçue est celle du repos.
fn at_rest(rig: &Rig) -> bool {
    rig.display.icons().last() == Some(&IconState::Idle)
}

// @spec dictee.echec-de-preparation.sans-reseau
#[test]
fn a_failed_preparation_shows_its_message_and_returns_to_rest_without_writing() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.sends(EngineEvent::PreparationFailed);

    assert_eq!(rig.display.panel(), PREPARATION_FAILED);
    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
}

// @spec dictee.echec-de-preparation.nouvelle-tentative
#[test]
fn after_a_failed_preparation_a_new_tap_prepares_the_language_again() {
    let mut rig = Rig::new();
    rig.preparing();
    rig.sends(EngineEvent::PreparationFailed);

    rig.preparing();

    assert_eq!(rig.engine.launches(), 2);
    assert_eq!(rig.display.panel(), PanelView::Preparing);
    assert_eq!(
        rig.display
            .panels()
            .iter()
            .filter(|view| **view == PanelView::Preparing)
            .count(),
        2
    );
}

// @spec dictee.echec-de-preparation.sans-bip
#[test]
fn a_failed_preparation_plays_no_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.preparing();

    rig.sends(EngineEvent::PreparationFailed);

    assert_eq!(rig.beeps.attempts(), 0);
    assert_eq!(rig.display.panel(), PREPARATION_FAILED);
}

// @spec dictee.echec-de-preparation.sans-annonce
#[test]
fn a_failed_preparation_without_announcement_shows_its_message_without_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.tap();

    rig.sends(EngineEvent::PreparationFailed);

    assert_eq!(rig.display.panel(), PREPARATION_FAILED);
    assert!(!rig.display.panels().contains(&STOPPED));
    assert_eq!(rig.beeps.attempts(), 0);
    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
}

// @spec dictee.arret-du-moteur.texte-garde
// @rule dictee.tout-arret-ecrit
#[test]
fn an_engine_failure_writes_the_text_then_shows_the_message() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.provisoire-garde
#[test]
fn an_engine_failure_writes_the_provisional_text_too() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.sends(EngineEvent::Provisional("à tous".to_owned()));

    rig.sends(EngineEvent::Failed);

    assert_eq!(rig.writer.texts(), vec!["Bonjour. à tous "]);
}

// @spec dictee.arret-du-moteur.programme-termine
// @rule dictee.tout-arret-ecrit
#[test]
fn an_engine_program_that_ends_without_event_writes_the_text_then_shows_the_message() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.closes();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.message-trois-secondes
#[test]
fn the_message_stays_3_s_then_the_panel_disappears() {
    let mut rig = Rig::new();
    rig.listening();
    rig.clock.set_ms(1_000);
    rig.sends(EngineEvent::Failed);
    assert_eq!(rig.display.panel(), STOPPED);

    rig.at_ms(3_900);
    assert_eq!(rig.display.panel(), STOPPED, "encore visible à 2,9 s");
    rig.at_ms(4_000);

    assert_eq!(rig.display.panel(), PanelView::Hidden);
}

// @spec dictee.arret-du-moteur.texte-vide
#[test]
fn an_engine_failure_without_text_writes_nothing_and_shows_the_message() {
    let mut rig = Rig::new();
    rig.listening();

    rig.sends(EngineEvent::Failed);

    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.muet-au-demarrage
#[test]
fn a_silent_engine_ends_the_dictation_at_10_s() {
    let mut rig = Rig::new();
    rig.tap();

    rig.at_ms(9_900);
    assert_eq!(rig.display.panel(), PanelView::Starting);
    assert!(rig.engine.stops_ms(0).is_empty());
    rig.at_ms(10_000);

    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.pendant-la-preparation
#[test]
fn an_engine_program_that_ends_during_the_preparation_writes_nothing_and_shows_the_message() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.closes();

    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.echec-pendant-la-preparation
#[test]
fn a_failure_during_the_preparation_shows_the_stop_message_not_the_preparation_one() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.sends(EngineEvent::Failed);

    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.panel(), STOPPED);
    assert!(!rig.display.panels().contains(&PREPARATION_FAILED));
}

// @spec dictee.arret-du-moteur.preparation-annoncee
#[test]
fn an_announced_preparation_has_no_time_limit() {
    let mut rig = Rig::new();
    rig.tap();
    rig.clock.set_ms(1_000);
    rig.sends(EngineEvent::Preparing);

    rig.at_ms(60_000);

    assert_eq!(rig.display.panel(), PanelView::Preparing);
    assert!(!rig.display.panels().contains(&STOPPED));
    assert!(rig.engine.stops_ms(0).is_empty());
}

// @spec dictee.arret-du-moteur.micro-debranche
#[test]
fn an_unplugged_microphone_while_listening_writes_the_text_then_shows_the_message() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
    assert!(at_rest(&rig));
}

// @spec dictee.arret-du-moteur.fin-inattendue
#[test]
fn an_unrequested_end_writes_the_text_then_shows_the_message() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
}

// @spec dictee.arret-du-moteur.lancement-impossible
#[test]
fn an_engine_that_cannot_launch_ends_the_dictation_with_the_message_and_one_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.engine.fails_to_launch();

    rig.tap();

    assert_eq!(rig.engine.launches(), 1);
    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.panel(), STOPPED);
    assert_eq!(rig.beeps.played(), vec![Beep::End]);
    assert_eq!(
        rig.dictate.deadline().map(|at| at.as_millis()),
        Some(3_000),
        "seul le message reste à cacher"
    );
}

// @spec dictee.arret-du-moteur.muet-puis-tardif
#[test]
fn listening_announced_after_the_10_s_limit_is_ignored() {
    let mut rig = Rig::new().with_beeps();
    rig.tap();
    rig.at_ms(10_000);
    let beeps = rig.beeps.played();
    assert_eq!(beeps, vec![Beep::End]);

    rig.clock.set_ms(11_000);
    rig.sends(EngineEvent::Listening);

    assert!(!rig.display.shows_indicator());
    assert!(!rig.display.panels().contains(&PanelView::Listening));
    assert_eq!(rig.beeps.played(), beeps, "aucun bip de plus");
    assert!(at_rest(&rig));
    assert_eq!(rig.engine.stops_ms(0), vec![10_000]);
}

// @spec dictee.arret-du-moteur.echec-de-preparation-pendant-l-ecoute
#[test]
fn a_failed_preparation_while_listening_is_an_engine_stop() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::PreparationFailed);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
    assert!(!rig.display.panels().contains(&PREPARATION_FAILED));
}

// @spec dictee.arret-du-moteur.aucun-micro-pendant-l-ecoute
#[test]
fn no_microphone_while_listening_is_an_engine_stop() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::NoMicrophone);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.panel(), STOPPED);
    assert!(!rig.display.panels().contains(&NO_MICROPHONE));
}

// @spec dictee.aucun-micro.debranche
#[test]
fn no_microphone_at_start_shows_its_message_and_returns_to_rest() {
    let mut rig = Rig::new();
    rig.tap();

    rig.sends(EngineEvent::NoMicrophone);

    assert_eq!(rig.display.panel(), NO_MICROPHONE);
    assert!(!rig.display.panels().contains(&STOPPED));
    assert!(!rig.display.panels().contains(&PanelView::Listening));
    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
}

// @spec dictee.aucun-micro.apres-la-preparation
#[test]
fn no_microphone_after_the_preparation_shows_its_message_and_returns_to_rest() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.sends(EngineEvent::NoMicrophone);

    assert_eq!(rig.display.panel(), NO_MICROPHONE);
    assert!(!rig.display.panels().contains(&PanelView::Listening));
    assert!(at_rest(&rig));
    assert!(rig.writer.texts().is_empty());
}

#[test]
fn a_microphone_opened_event_changes_nothing() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    let shown = rig.display.log();

    rig.engine
        .send(EngineSignal::Event(EngineEvent::MicrophoneOpened(
            domain::settings::MicrophoneId("micro-integre".to_owned()),
        )));
    rig.pump();

    assert_eq!(rig.display.log(), shown);
    rig.tap_and_end();
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}
