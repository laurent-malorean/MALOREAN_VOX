//! La boucle du fil de la dictée (`Dictate::run`) et sa file d'entrée.

use crate::fakes::{
    FakeBeeps, FakeCatalog, FakeClock, FakeDisplay, FakeEngine, FakePermissions, FakeSecureInput,
    FakeSettings, FakeWriter,
};
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::DictationToggle;
use domain::dictation::{EngineEvent, EngineSignal, Notice, PanelView, Request};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

#[test]
fn requests_reach_the_queue_in_order() {
    let (requests, inputs) = DictationRequests::channel();

    requests.toggle();
    requests.start();
    requests.stop();
    requests.open_settings();
    requests.quit();

    assert_eq!(
        inputs.try_iter().collect::<Vec<_>>(),
        vec![
            DictationInput::Request(Request::Toggle),
            DictationInput::Request(Request::Start),
            DictationInput::Request(Request::Stop),
            DictationInput::Request(Request::OpenSettings),
            DictationInput::Request(Request::Quit),
        ]
    );
}

#[test]
fn a_request_after_the_dictation_thread_has_ended_is_dropped() {
    let (requests, inputs) = DictationRequests::channel();
    drop(inputs);

    requests.toggle();

    assert!(requests.feedback().sender().is_some());
}

#[test]
fn the_feedback_does_not_keep_the_queue_open() {
    let (requests, inputs) = DictationRequests::channel();
    let feedback = requests.feedback();

    drop(requests);

    assert!(feedback.sender().is_none());
    assert!(inputs.recv().is_err(), "file fermée");
}

#[test]
fn a_start_queued_after_the_last_requester_is_gone_ends_as_an_engine_stop() {
    let rig = Rig::new();
    rig.requests.toggle();
    let Rig {
        mut dictate,
        requests,
        inputs,
        engine,
        display,
        ..
    } = rig;
    drop(requests);

    for input in inputs.try_iter() {
        dictate.handle(input);
    }

    assert_eq!(
        engine.launches(),
        0,
        "aucun moteur lancé sans retour vers la file"
    );
    assert_eq!(display.panel(), PanelView::Notice(Notice::DictationStopped));
}

/// Le fil de la dictée traite les entrées dans l'ordre, passe les délais échus quand rien n'arrive, et s'arrête
/// quand la file se ferme. L'horloge avance de 3 s à chaque lecture : le message (3 s) est déjà échu à la lecture
/// suivante, le démarrage (10 s) jamais, et le fil n'attend jamais en vrai.
#[test]
fn the_dictation_thread_runs_until_the_queue_closes() {
    let clock = FakeClock::default();
    clock.advance_on_each_read_ms(3_000);
    let engine = FakeEngine::new(clock.clone());
    engine.replays(vec![
        EngineSignal::Event(EngineEvent::Listening),
        EngineSignal::Event(EngineEvent::Fixed(BONJOUR.to_owned())),
        EngineSignal::Event(EngineEvent::Ended),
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
        settings: Box::new(FakeSettings::default()),
        microphones: Box::new(FakeCatalog::default()),
        clock: Box::new(clock),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    let (ended, thread_ended) = channel();
    let thread = thread::spawn(move || {
        dictate.run(inputs);
        ended.send(()).expect("le test attend la fin du fil");
    });

    requests.toggle();
    engine.wait_for_launch();
    writer.wait_for_text();
    // Le message disparaît quand son délai échoit, sans autre entrée que le passage du temps.
    display.wait_for_panels_ending(&[
        PanelView::Notice(Notice::DictationStopped),
        PanelView::Hidden,
    ]);
    drop(requests);

    thread_ended
        .recv_timeout(Duration::from_secs(5))
        .expect("le fil de la dictée s'arrête quand la file se ferme");
    thread.join().expect("fil de la dictée sans panique");
    assert_eq!(writer.texts(), vec![BONJOUR_WRITTEN]);
}

#[test]
fn the_use_case_can_be_printed_for_debugging() {
    let rig = Rig::new();
    assert!(format!("{rig:?}").contains("Dictate"));
}

#[test]
fn the_ports_can_be_printed_for_debugging() {
    let ports = DictationPorts {
        transcriber: Box::new(FakeEngine::default()),
        writer: Box::new(FakeWriter::default()),
        secure_input: Box::new(FakeSecureInput::default()),
        beeps: Box::new(FakeBeeps::default()),
        display: Box::new(FakeDisplay::default()),
        permissions: Box::new(FakePermissions::default()),
        settings: Box::new(FakeSettings::default()),
        microphones: Box::new(FakeCatalog::default()),
        clock: Box::new(FakeClock::default()),
    };
    assert_eq!(format!("{ports:?}"), "DictationPorts { .. }");
}
