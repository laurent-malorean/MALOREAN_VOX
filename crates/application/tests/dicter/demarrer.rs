//! Démarrer une dictée (`dictee.demarrer`) et micro à ouvrir (`dictee.aucun-micro.micro-choisi-debranche`).

use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{EngineEvent, EngineSignal, IconState, Notice, PanelView};
use domain::settings::{Microphone, MicrophoneChoice, MicrophoneId};

fn usb_choice(id: &MicrophoneId) -> MicrophoneChoice {
    MicrophoneChoice::Chosen(Microphone {
        id: id.clone(),
        name: "Micro USB".to_owned(),
    })
}

// @spec dictee.demarrer.raccourci
#[test]
fn the_dictation_shortcut_starts_a_dictation_and_shows_the_listening_panel() {
    let mut rig = Rig::new();

    rig.tap();

    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.display.panel(), PanelView::Starting);
}

// @spec dictee.demarrer.menu
#[test]
fn start_from_the_menu_starts_a_dictation_and_shows_the_listening_panel() {
    let mut rig = Rig::new();

    rig.menu_start();

    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.display.panel(), PanelView::Starting);
}

// @spec dictee.demarrer.deux-tapotements-rapides
#[test]
fn two_taps_300_ms_apart_start_then_stop_a_dictation_without_writing() {
    let mut rig = Rig::new();

    rig.tap();
    rig.clock.set_ms(300);
    rig.tap();

    assert_eq!(
        rig.engine.launches(),
        1,
        "le premier tapotement n'est pas perdu"
    );
    assert_eq!(rig.engine.stops_ms(0), vec![300]);
    assert_eq!(
        rig.display.panels(),
        vec![PanelView::Starting, PanelView::Hidden]
    );
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.demarrer.efface-le-message
#[test]
fn a_new_dictation_clears_the_message_shown_for_one_second() {
    let mut rig = Rig::new();
    rig.listening();
    rig.sends(EngineEvent::Failed);
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::DictationStopped)
    );
    rig.clock.set_ms(1_000);

    rig.tap();

    assert_eq!(rig.engine.launches(), 2);
    assert_eq!(rig.display.panel(), PanelView::Starting);
}

// @spec dictee.demarrer.evenements-de-l-ancienne-dictee
#[test]
fn events_of_a_former_dictation_belong_to_no_dictation() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    rig.listening();
    let shown_before = rig.display.log();

    rig.engine.send_from(
        0,
        EngineSignal::Event(EngineEvent::Fixed("Vieux.".to_owned())),
    );
    rig.engine
        .send_from(0, EngineSignal::Event(EngineEvent::Ended));
    rig.pump();

    assert_eq!(
        rig.display.log(),
        shown_before,
        "la seconde dictée reste en écoute, sans message"
    );
    assert_eq!(rig.display.panel(), PanelView::Listening);
    rig.tap();
    assert_eq!(
        rig.writer.texts(),
        vec![BONJOUR_WRITTEN],
        "« Vieux. » n'est jamais écrit"
    );
}

// @spec dictee.aucun-micro.micro-choisi-debranche
#[test]
fn a_chosen_microphone_that_is_unplugged_gives_no_microphone_to_the_engine() {
    let mut rig = Rig::new();
    let usb = MicrophoneId("micro-usb-1".to_owned());
    rig.settings
        .change(|settings| settings.microphone = usb_choice(&usb));
    rig.catalog
        .connect(vec![MicrophoneId("micro-integre".to_owned())]);

    rig.tap();

    assert_eq!(rig.engine.requests()[0].microphone, None);
    assert_eq!(rig.catalog.asked(), 1);
    assert_eq!(
        application::ports::SettingsStore::load(&rig.settings).microphone,
        usb_choice(&usb),
        "le micro choisi reste dans les Réglages"
    );
}

#[test]
fn a_chosen_microphone_that_is_plugged_is_given_to_the_engine() {
    let mut rig = Rig::new();
    let usb = MicrophoneId("micro-usb-1".to_owned());
    rig.settings
        .change(|settings| settings.microphone = usb_choice(&usb));
    rig.catalog.connect(vec![usb.clone()]);

    rig.tap();

    assert_eq!(rig.engine.requests()[0].microphone, Some(usb));
}

#[test]
fn the_mac_default_microphone_does_not_ask_the_catalog() {
    let mut rig = Rig::new();
    rig.catalog
        .connect(vec![MicrophoneId("micro-usb-1".to_owned())]);

    rig.tap();

    assert_eq!(rig.engine.requests()[0].microphone, None);
    assert_eq!(rig.catalog.asked(), 0);
}

#[test]
fn the_dictation_language_of_the_settings_is_given_to_the_engine() {
    let mut rig = Rig::new();
    let language = domain::settings::DictationLanguage("fr-FR".to_owned());
    rig.settings
        .change(|settings| settings.dictation_language = Some(language.clone()));

    rig.tap();

    let request = &rig.engine.requests()[0];
    assert_eq!(request.language, Some(language));
    assert_eq!(request.session, rig.engine.session(0));
}
