//! Fin de l'écoute (`dictee.finir-la-transcription`) : après un arrêt demandé ou au silence, le texte reconnu n'est
//! écrit que lorsque le moteur de dictée a fini de transcrire, au plus 2 s après l'ordre d'arrêt.

use crate::fakes::{
    FakeBeeps, FakeClock, FakeDisplay, FakeEngine, FakePermissions, FakeSecureInput, FakeWriter,
};
use crate::faux_reglages::Mac;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::ports::{DictationToggle, Moment};
use domain::dictation::{Beep, EngineEvent, EngineSignal, IconState, MicLevel, Notice, PanelView};
use domain::settings::MicrophoneId;
use domain::writing::SecureInput;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

/// Vrai si le panneau d'écoute a montré un message.
fn showed_a_notice(rig: &Rig) -> bool {
    rig.display
        .panels()
        .iter()
        .any(|view| matches!(view, PanelView::Notice(_)))
}

// @spec dictee.finir-la-transcription.attend-la-fin
// @rule dictee.arret-attend-la-transcription
#[test]
fn the_stop_order_and_the_end_beep_come_at_the_tap_and_the_text_is_written_after_the_end_event() {
    let mut rig = Rig::new().with_beeps();
    rig.listening_with(BONJOUR);

    rig.tap();

    assert_eq!(rig.engine.stops_ms(0), vec![0], "l'ordre d'arrêt part");
    assert_eq!(rig.display.panel(), PanelView::Hidden);
    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
    assert!(
        rig.writer.texts().is_empty(),
        "rien n'est écrit avant « fin »"
    );
    rig.sends(EngineEvent::Fixed("À tous.".to_owned()));
    assert!(rig.writer.texts().is_empty());
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec!["Bonjour. À tous. "]);
    assert_eq!(
        rig.beeps.played(),
        vec![Beep::Start, Beep::End],
        "aucun autre bip à l'écriture"
    );
}

// @spec dictee.finir-la-transcription.provisoire-puis-programme-termine
#[test]
fn a_provisional_text_then_the_closed_output_is_written_without_message() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();
    rig.sends_provisional("à tous");

    rig.closes();

    assert_eq!(rig.writer.texts(), vec!["Bonjour. à tous "]);
    assert!(!showed_a_notice(&rig), "aucun message");
}

// @spec dictee.finir-la-transcription.delai
#[test]
fn a_mute_engine_is_waited_for_two_seconds_then_the_text_known_is_written() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();
    rig.clock.set_ms(11_000);
    rig.sends_provisional("à tous");

    assert_eq!(
        rig.dictate.deadline(),
        Some(Moment::from_millis(12_000)),
        "la fin de l'écoute réveille la dictée à son échéance"
    );
    rig.at_ms(11_999);
    assert!(rig.writer.texts().is_empty(), "rien avant 12 s");
    rig.at_ms(12_000);

    assert_eq!(rig.writer.texts(), vec!["Bonjour. à tous "]);
}

// @spec dictee.finir-la-transcription.delai-limite
#[test]
fn a_text_arrived_just_before_the_delay_is_written_with_the_others() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();
    rig.clock.set_ms(11_900);
    rig.sends_provisional("à tous");
    assert!(rig.writer.texts().is_empty(), "rien à 11,9 s");

    rig.at_ms(12_000);

    assert_eq!(rig.writer.texts(), vec!["Bonjour. à tous "]);
}

// @spec dictee.finir-la-transcription.apres-le-delai-ignore
#[test]
fn what_a_late_engine_sends_after_the_delay_is_never_written() {
    let mut rig = Rig::new().with_beeps();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();
    rig.at_ms(12_000);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);

    rig.clock.set_ms(12_500);
    rig.sends(EngineEvent::Fixed("Merci.".to_owned()));
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN], "une seule fois");
    assert!(!showed_a_notice(&rig), "aucun message");
    assert_eq!(
        rig.beeps.played(),
        vec![Beep::Start, Beep::End],
        "aucun second bip"
    );
}

// @spec dictee.finir-la-transcription.fin-et-delai-simultanes
#[test]
fn the_end_event_at_the_instant_of_the_delay_writes_once() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();

    rig.clock.set_ms(12_000);
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.finir-la-transcription.echec-du-moteur
#[test]
fn an_engine_failure_during_the_end_writes_at_once_without_message() {
    let mut rig = Rig::new().with_beeps();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();

    rig.clock.set_ms(10_100);
    rig.sends(EngineEvent::Failed);

    assert_eq!(
        rig.writer.texts(),
        vec![BONJOUR_WRITTEN],
        "sans attendre 2 s"
    );
    assert!(!showed_a_notice(&rig), "pas « La dictée s'est arrêtée. »");
    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

// @spec dictee.finir-la-transcription.evenements-sans-effet
#[test]
fn levels_and_other_events_change_nothing_during_the_end() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();
    let shown = rig.display.log();

    rig.sends(EngineEvent::Level(MicLevel::new(0.7)));
    rig.sends(EngineEvent::Preparing);
    rig.sends(EngineEvent::NoMicrophone);
    rig.sends(EngineEvent::PreparationFailed);
    rig.sends(EngineEvent::MicrophoneOpened(MicrophoneId(
        "micro".to_owned(),
    )));

    assert_eq!(rig.display.log(), shown, "rien de montré");
    assert!(rig.writer.texts().is_empty());
    rig.sends(EngineEvent::Ended);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.finir-la-transcription.jonction-et-unicode
#[test]
fn the_writer_receives_the_join_and_the_unicode_of_the_end_untouched() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();

    rig.sends(EngineEvent::Fixed("cafe\u{301} 😀".to_owned()));
    rig.sends(EngineEvent::Ended);

    let written = rig.writer.texts();
    assert_eq!(written, vec!["Bonjour. cafe\u{301} 😀 "]);
    assert!(written[0].contains("e\u{301} 😀"), "rien n'est normalisé");
}

// @spec dictee.finir-la-transcription.raccourci-et-menu-ignores
#[test]
fn a_shortcut_tap_and_the_menu_stop_during_the_end_are_ignored() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();

    rig.tap();
    rig.menu_stop();
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.engine.stops_ms(0), vec![0], "un seul ordre d'arrêt");
    assert_eq!(
        rig.writer.texts(),
        vec![BONJOUR_WRITTEN],
        "écrit une seule fois"
    );
    assert_eq!(rig.engine.launches(), 1, "aucune écoute n'a démarré");
    assert_eq!(rig.dictate.deadline(), None, "plus de dictée en cours");
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.finir-la-transcription.reglages-honores
#[test]
fn the_settings_are_opened_during_the_end_without_delaying_it() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();

    rig.menu_settings();
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.display.settings_opened(), 1);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.engine.stops_ms(0), vec![10_000]);
}

// @spec dictee.finir-la-transcription.quitter-moteur-muet
#[test]
fn a_quit_during_the_end_of_a_mute_engine_writes_at_the_delay_then_quits_once() {
    let mut rig = Rig::new();
    rig.engine.ignores_stop();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(10_000);
    rig.tap();
    rig.clock.set_ms(10_500);

    rig.menu_quit();
    rig.at_ms(11_999);

    assert!(rig.writer.texts().is_empty(), "rien avant 12 s");
    assert_eq!(rig.display.quits(), 0);
    rig.at_ms(12_000);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.quits(), 1, "une seule fois");
    assert!(!showed_a_notice(&rig), "sans message");
    assert_eq!(rig.engine.launches(), 1);
}

// @spec dictee.finir-la-transcription.quitter-texte-vide
#[test]
fn a_quit_during_the_end_without_text_quits_after_the_end_event_and_writes_nothing() {
    let mut rig = Rig::new();
    rig.listening();
    rig.tap();

    rig.menu_quit();
    rig.sends(EngineEvent::Ended);

    assert!(rig.writer.texts().is_empty());
    assert!(!showed_a_notice(&rig));
    assert_eq!(rig.display.quits(), 1);
}

// @spec dictee.finir-la-transcription.demandes-pendant-la-fin
#[test]
fn a_quit_during_the_end_is_deferred_after_the_writing_and_no_dictation_starts() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();

    rig.tap();
    rig.menu_quit();
    assert_eq!(rig.display.quits(), 0, "pas avant l'écriture");
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.quits(), 1);
    assert_eq!(rig.engine.launches(), 1, "aucune nouvelle dictée");
}

// @spec dictee.finir-la-transcription.icone
#[test]
fn the_icon_is_busy_during_the_end_and_at_rest_after_the_writing() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);

    rig.tap();

    assert_eq!(rig.display.icon(), IconState::Dictating);
    assert_eq!(rig.display.menu_item(), "Arrêter la dictée");
    rig.sends(EngineEvent::Ended);
    assert_eq!(
        rig.display.icon(),
        IconState::Dictating,
        "pendant l'écriture"
    );
    rig.writer.finish();
    rig.pump();
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.menu_item(), "Démarrer la dictée");
}

// @spec dictee.finir-la-transcription.nouvelle-dictee-apres-la-fin
#[test]
fn the_late_events_of_the_previous_dictation_do_not_touch_the_new_one() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);

    rig.listening();
    let shown = rig.display.log();
    rig.engine.send_from(
        0,
        EngineSignal::Event(EngineEvent::Fixed("Tardif.".to_owned())),
    );
    rig.engine
        .send_from(0, EngineSignal::Event(EngineEvent::Ended));
    rig.pump();

    assert_eq!(rig.engine.launches(), 2, "une nouvelle dictée a démarré");
    assert_eq!(rig.display.log(), shown, "la nouvelle dictée n'a rien reçu");
    assert_eq!(rig.display.panel(), PanelView::Listening);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute
#[test]
fn a_secure_input_turned_on_during_the_end_is_read_at_the_writing() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap();
    rig.secure_input.set(SecureInput::Active);
    assert_eq!(
        rig.secure_input.reads(),
        0,
        "rien n'est lu à l'ordre d'arrêt"
    );

    rig.sends(EngineEvent::Ended);

    assert!(
        rig.writer.texts().is_empty(),
        "l'écrivain n'est jamais appelé"
    );
    assert_eq!(rig.secure_input.reads(), 1);
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::SecureInputRefused)
    );
}

// @spec dictee.finir-la-transcription.silence
#[test]
fn the_silence_stop_writes_at_the_end_event_not_before() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.at_ms(30_000);

    assert_eq!(rig.engine.stops_ms(0), vec![30_000]);
    assert!(rig.writer.texts().is_empty(), "pas avant « fin »");
    rig.sends(EngineEvent::Ended);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

/// Le fil de la dictée écrit à l'échéance de la fin de l'écoute, sans autre entrée que le passage du temps : le moteur
/// de dictée ne dit plus rien après l'arrêt. L'horloge avance de 3 s à chaque lecture : les 2 s sont échues à la lecture
/// suivante, et le fil n'attend jamais en vrai.
// @spec dictee.finir-la-transcription.delai
#[test]
fn the_dictation_thread_wakes_up_at_the_delay_of_the_end_of_the_listening() {
    let clock = FakeClock::default();
    clock.advance_on_each_read_ms(3_000);
    let engine = FakeEngine::new(clock.clone());
    engine.replays(vec![
        EngineSignal::Event(EngineEvent::Listening),
        EngineSignal::Event(EngineEvent::Fixed(BONJOUR.to_owned())),
    ]);
    let writer = FakeWriter::default();
    let display = FakeDisplay::default();
    let (requests, inputs) = DictationRequests::channel();
    let ports = DictationPorts {
        transcriber: Box::new(engine.clone()),
        writer: Box::new(writer.clone()),
        secure_input: Box::new(FakeSecureInput::default()),
        beeps: Box::new(FakeBeeps::default()),
        display: Box::new(display.clone()),
        permissions: Box::new(FakePermissions::default()),
        settings: Mac::without_file().launch().0,
        clock: Box::new(clock),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    let (ended, thread_ended) = channel();
    let thread = thread::spawn(move || {
        dictate.run(inputs);
        ended.send(()).expect("le test attend la fin du fil");
    });
    requests.toggle();
    display.wait_for_panels_ending(&[PanelView::Starting, PanelView::Listening]);

    requests.toggle();

    writer.wait_for_text();
    drop(requests);
    thread_ended
        .recv_timeout(Duration::from_secs(5))
        .expect("le fil de la dictée s'arrête quand la file se ferme");
    thread.join().expect("fil de la dictée sans panique");
    assert_eq!(writer.texts(), vec![BONJOUR_WRITTEN]);
}
