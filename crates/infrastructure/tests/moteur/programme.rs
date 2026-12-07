//! `SwiftTranscriber` avec un faux programme `/bin/sh` (plan technique, étape 6) : événements dans l'ordre, fin du
//! flux dite une fois, ordre d'arrêt écrit puis entrée fermée, fin forcée d'un programme qui ignore l'ordre d'arrêt,
//! programme absent.

use application::ports::{EngineRequest, EngineSession, EngineUnavailable, Transcriber};
use domain::dictation::{EngineEvent, EngineSignal, SessionId};
use domain::settings::{DictationLanguage, MicrophoneId};
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// Attente maximale d'un signal du faux programme.
const SIGNAL_TIMEOUT: Duration = Duration::from_secs(5);
/// Nombre de vérifications de la fin d'un programme, espacées de `FINISH_POLL` : 5 s au plus.
const FINISH_TRIES: u32 = 1_000;
const FINISH_POLL: Duration = Duration::from_millis(5);

/// Moteur de dictée par `sh -c script` : `$0` vaut `listen`, `$1`… les options de la demande.
fn shell(script: &str) -> SwiftTranscriber {
    SwiftTranscriber::with_program("/bin/sh", ["-c", script])
}

fn request() -> EngineRequest {
    EngineRequest {
        session: SessionId(1),
        language: None,
        microphone: None,
    }
}

/// Lance le moteur ; ses signaux arrivent dans le récepteur rendu.
fn start(
    transcriber: &mut SwiftTranscriber,
    request: EngineRequest,
) -> (Box<dyn EngineSession + Send>, Receiver<EngineSignal>) {
    let (sender, signals) = channel();
    let session = transcriber
        .start(
            request,
            Box::new(move |signal| sender.send(signal).expect("le test écoute")),
        )
        .expect("le faux programme démarre");
    (session, signals)
}

/// Les signaux reçus jusqu'à la fin du flux comprise ; échoue si elle n'arrive pas à temps.
fn until_closed(signals: &Receiver<EngineSignal>) -> Vec<EngineSignal> {
    let mut received = Vec::new();
    loop {
        let signal = signals
            .recv_timeout(SIGNAL_TIMEOUT)
            .unwrap_or_else(|_| panic!("fin du flux attendue après {received:?}"));
        let closed = signal == EngineSignal::Closed;
        received.push(signal);
        if closed {
            return received;
        }
    }
}

/// Vrai si la session dit son programme terminé avant 5 s (attente bornée d'une condition, pas une pause fixe).
fn finishes(session: &(dyn EngineSession + Send)) -> bool {
    (0..FINISH_TRIES).any(|_| {
        let finished = session.is_finished();
        if !finished {
            std::thread::park_timeout(FINISH_POLL);
        }
        finished
    })
}

fn event(event: EngineEvent) -> EngineSignal {
    EngineSignal::Event(event)
}

/// Vrai si le processus `pid` existe encore (`kill -0`).
fn process_exists(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .expect("kill lancé")
        .success()
}

#[test]
fn events_arrive_in_order_then_the_end_of_the_stream_once() {
    let mut transcriber = shell(concat!(
        r#"echo '{"type":"preparing"}'; echo '{"type":"listening"}'; "#,
        r#"echo '{"type":"fixed","text":"Ça va à l’école ?"}'; echo '{"type":"level","value":0.4}'; "#,
        r#"echo '{"type":"ended"}'"#,
    ));
    let (session, signals) = start(&mut transcriber, request());
    assert_eq!(
        until_closed(&signals),
        vec![
            event(EngineEvent::Preparing),
            event(EngineEvent::Listening),
            event(EngineEvent::Fixed("Ça va à l’école ?".to_owned())),
            event(EngineEvent::Level(domain::dictation::MicLevel::new(0.4))),
            event(EngineEvent::Ended),
            EngineSignal::Closed,
        ]
    );
    assert!(finishes(session.as_ref()), "le programme fini est vu fini");
    assert!(
        signals.recv_timeout(Duration::from_millis(100)).is_err(),
        "rien après la fin du flux"
    );
}

#[test]
fn the_program_is_launched_with_listen_and_no_option_by_default() {
    let mut transcriber = shell(r#"echo "{\"type\":\"fixed\",\"text\":\"$0 $*\"}""#);
    let (_session, signals) = start(&mut transcriber, request());
    assert_eq!(
        until_closed(&signals),
        vec![
            event(EngineEvent::Fixed("listen ".to_owned())),
            EngineSignal::Closed
        ]
    );
}

#[test]
fn the_language_and_the_microphone_are_passed_as_options() {
    let mut transcriber = shell(r#"echo "{\"type\":\"fixed\",\"text\":\"$0 $*\"}""#);
    let (_session, signals) = start(
        &mut transcriber,
        EngineRequest {
            session: SessionId(7),
            language: Some(DictationLanguage("fr-FR".to_owned())),
            microphone: Some(MicrophoneId("micro-usb-1".to_owned())),
        },
    );
    assert_eq!(
        until_closed(&signals),
        vec![
            event(EngineEvent::Fixed(
                "listen --language fr-FR --microphone micro-usb-1".to_owned()
            )),
            EngineSignal::Closed,
        ]
    );
}

#[test]
fn the_audio_file_is_passed_after_the_options_of_the_request() {
    let mut transcriber = shell(r#"echo "{\"type\":\"fixed\",\"text\":\"$0 $*\"}""#)
        .with_audio_file("/chemin/voix à l’école.aiff");
    let (_session, signals) = start(
        &mut transcriber,
        EngineRequest {
            session: SessionId(2),
            language: Some(DictationLanguage("fr-FR".to_owned())),
            microphone: None,
        },
    );
    assert_eq!(
        until_closed(&signals),
        vec![
            event(EngineEvent::Fixed(
                "listen --language fr-FR --audio-file /chemin/voix à l’école.aiff".to_owned()
            )),
            EngineSignal::Closed,
        ]
    );
}

#[test]
fn stop_writes_stop_then_closes_the_input() {
    // Le faux programme renvoie la première ligne reçue, puis attend la fin de son entrée avant de finir.
    let mut transcriber = shell(concat!(
        r#"echo '{"type":"listening"}'; read line; "#,
        r#"echo "{\"type\":\"fixed\",\"text\":\"$line\"}"; cat >/dev/null; echo '{"type":"ended"}'"#,
    ));
    let (session, signals) = start(&mut transcriber, request());
    assert_eq!(
        signals.recv_timeout(SIGNAL_TIMEOUT),
        Ok(event(EngineEvent::Listening))
    );
    assert!(
        !session.is_finished(),
        "le programme attend l'ordre d'arrêt"
    );
    session.stop();
    assert_eq!(
        until_closed(&signals),
        vec![
            event(EngineEvent::Fixed("stop".to_owned())),
            event(EngineEvent::Ended),
            EngineSignal::Closed,
        ]
    );
    assert!(finishes(session.as_ref()));
}

#[test]
fn kill_ends_a_program_that_ignores_stop() {
    let mut transcriber = shell(r#"echo '{"type":"listening"}'; exec sleep 30"#);
    let (session, signals) = start(&mut transcriber, request());
    assert_eq!(
        signals.recv_timeout(SIGNAL_TIMEOUT),
        Ok(event(EngineEvent::Listening))
    );
    session.stop();
    assert!(
        signals.recv_timeout(Duration::from_millis(200)).is_err(),
        "le programme ignore l'ordre d'arrêt"
    );
    assert!(
        !session.is_finished(),
        "toujours en cours après l'ordre d'arrêt"
    );
    session.kill();
    assert!(session.is_finished(), "fini dès que `kill` rend la main");
    assert_eq!(until_closed(&signals), vec![EngineSignal::Closed]);
}

#[test]
fn kill_and_stop_after_the_end_of_the_program_change_nothing() {
    let mut transcriber = shell(r#"echo '{"type":"ended"}'"#);
    let (session, signals) = start(&mut transcriber, request());
    assert_eq!(
        until_closed(&signals),
        vec![event(EngineEvent::Ended), EngineSignal::Closed]
    );
    assert!(finishes(session.as_ref()));
    session.stop();
    session.kill();
    assert!(session.is_finished());
    assert!(signals.recv_timeout(Duration::from_millis(100)).is_err());
}

#[test]
fn dropping_the_session_kills_the_program() {
    let mut transcriber =
        shell(r#"echo "{\"type\":\"provisional\",\"text\":\"$$\"}"; exec sleep 30"#);
    let (session, signals) = start(&mut transcriber, request());
    let Ok(EngineSignal::Event(EngineEvent::Provisional(pid))) =
        signals.recv_timeout(SIGNAL_TIMEOUT)
    else {
        panic!("numéro du programme attendu");
    };
    assert!(process_exists(&pid), "le programme {pid} tourne");
    drop(session);
    assert!(
        !process_exists(&pid),
        "le programme {pid} est tué et attendu quand la session disparaît"
    );
    assert_eq!(until_closed(&signals), vec![EngineSignal::Closed]);
}

#[test]
fn a_missing_program_is_unavailable_and_sends_nothing() {
    let mut transcriber =
        SwiftTranscriber::with_program("/nonexistent/vox-moteur", Vec::<String>::new());
    let (sender, signals) = channel();
    let started = transcriber.start(
        request(),
        Box::new(move |signal| sender.send(signal).expect("le test écoute")),
    );
    assert_eq!(started.err(), Some(EngineUnavailable));
    assert!(
        signals.recv_timeout(Duration::from_millis(100)).is_err(),
        "aucun signal pour un moteur jamais lancé"
    );
}

#[test]
fn two_sessions_run_side_by_side() {
    // Une ancienne session peut finir pendant qu'une nouvelle dictée tourne (plan technique, `Dictate`).
    let mut transcriber = shell(r#"echo '{"type":"listening"}'; exec sleep 30"#);
    let (old, old_signals) = start(&mut transcriber, request());
    let (new, new_signals) = start(&mut transcriber, request());
    assert_eq!(
        old_signals.recv_timeout(SIGNAL_TIMEOUT),
        Ok(event(EngineEvent::Listening))
    );
    assert_eq!(
        new_signals.recv_timeout(SIGNAL_TIMEOUT),
        Ok(event(EngineEvent::Listening))
    );
    old.kill();
    assert_eq!(until_closed(&old_signals), vec![EngineSignal::Closed]);
    assert!(!new.is_finished(), "la nouvelle session continue");
    new.kill();
    assert_eq!(until_closed(&new_signals), vec![EngineSignal::Closed]);
}
