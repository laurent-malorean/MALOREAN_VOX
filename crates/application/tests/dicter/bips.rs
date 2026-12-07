//! Bips de début et de fin (`dictee.biper`).

use crate::fakes::Shown;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{Beep, EngineEvent, PanelView};

// @spec dictee.biper.actives
#[test]
fn with_beeps_on_a_dictation_beeps_when_listening_begins_and_at_its_end() {
    let mut rig = Rig::new().with_beeps();

    rig.listening();
    assert_eq!(rig.beeps.played(), vec![Beep::Start]);
    rig.tap();

    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

// @spec dictee.biper.desactives
#[test]
fn with_beeps_off_a_dictation_plays_no_beep() {
    let mut rig = Rig::new();

    rig.listening();
    rig.tap();

    assert_eq!(rig.beeps.attempts(), 0);
    assert_eq!(
        rig.engine.stops_ms(0),
        vec![0],
        "la dictée a bien démarré puis s'est arrêtée"
    );
}

// @spec dictee.biper.apres-la-preparation
#[test]
fn no_beep_during_the_preparation_and_one_when_listening_begins() {
    let mut rig = Rig::new().with_beeps();

    rig.preparing();
    assert!(rig.beeps.played().is_empty());
    rig.sends(EngineEvent::Listening);

    assert_eq!(rig.beeps.played(), vec![Beep::Start]);
}

// @spec dictee.biper.silence
#[test]
fn a_stop_after_30_s_of_silence_plays_the_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.listening();

    rig.at_ms(30_000);

    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

// @spec dictee.biper.arret-pendant-la-preparation
#[test]
fn a_stop_during_the_preparation_plays_only_the_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.preparing();

    rig.tap();

    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}

// @spec dictee.biper.arret-du-moteur
#[test]
fn an_engine_failure_plays_the_start_then_the_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

// @spec dictee.biper.arret-du-moteur-pendant-la-preparation
#[test]
fn an_engine_program_ending_during_the_preparation_plays_only_the_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.preparing();

    rig.closes();

    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}

// @spec dictee.biper.arret-en-demarrage
#[test]
fn two_quick_taps_play_only_the_end_beep() {
    let mut rig = Rig::new().with_beeps();

    rig.tap();
    rig.clock.set_ms(300);
    rig.tap();

    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}

// @spec dictee.biper.aucun-micro
#[test]
fn no_microphone_plays_only_the_end_beep() {
    let mut rig = Rig::new().with_beeps();
    rig.tap();

    rig.sends(EngineEvent::NoMicrophone);

    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}

// @spec dictee.biper.texte-vide
#[test]
fn a_stop_without_text_writes_nothing_and_plays_the_end_beep_after_the_start_one() {
    let mut rig = Rig::new().with_beeps();
    rig.listening();

    rig.tap();

    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

// @spec dictee.biper.son-impossible
#[test]
fn a_beep_that_cannot_play_changes_nothing_else() {
    let mut rig = Rig::new().with_beeps();
    rig.beeps.fails();

    rig.listening_with(BONJOUR);
    assert_eq!(rig.display.panel(), PanelView::Listening);
    rig.tap();

    assert_eq!(rig.beeps.attempts(), 2, "les deux bips ont été tentés");
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert!(
        !rig.display
            .log()
            .iter()
            .any(|shown| matches!(shown, Shown::Panel(PanelView::Notice(_)))),
        "aucun message"
    );
}

#[test]
fn the_beeps_setting_is_read_at_each_start() {
    let mut rig = Rig::new();
    rig.listening();
    rig.tap();
    rig.settings
        .change(|settings| settings.beeps = domain::settings::Beeps::On);

    rig.listening();

    assert_eq!(rig.beeps.played(), vec![Beep::Start]);
}
