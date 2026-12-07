//! Niveau 3 : le vrai programme `vox-moteur` ouvre le micro qu'on lui donne, ou celui de macOS, et le dit par
//! l'événement « micro ouvert » (doc/tests/strategie.md, « Micro choisi » : aucun second micro requis). L'appareil
//! d'entrée par défaut du Mac de test est lu directement auprès de macOS par `vox-releve-macos`. Exige l'autorisation
//! du micro du lanceur de tests.

use domain::dictation::EngineEvent;
use domain::settings::MicrophoneId;
use infrastructure::engine::contract::parse_line;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

/// Attente maximale de l'ouverture du micro.
const OPENING: Duration = Duration::from_secs(15);

/// L'identifiant de l'appareil d'entrée par défaut du Mac, lu auprès de macOS par le test.
fn default_input_read_by_the_test() -> MicrophoneId {
    let output = Command::new(env!("VOX_RELEVE_MACOS"))
        .arg("micro-par-defaut")
        .stdin(Stdio::null())
        .output()
        .expect("vox-releve-macos lancé");
    assert!(
        output.status.success(),
        "le Mac de test a un appareil d'entrée par défaut : {:?}",
        output.status
    );
    let id = String::from_utf8(output.stdout).expect("sortie UTF-8");
    MicrophoneId(id.trim_end().to_owned())
}

/// Lance `vox-moteur listen` avec `args`, attend le premier événement « micro ouvert » (ou la fin, ou l'échéance),
/// puis arrête le programme ; rend l'identifiant du micro ouvert, et les événements vus s'il n'y en a pas.
fn opened_microphone(args: &[&str]) -> Result<MicrophoneId, Vec<EngineEvent>> {
    let mut child = Command::new(env!("VOX_MOTEUR"))
        .arg("listen")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("vox-moteur lancé");
    let output = child.stdout.take().expect("sortie");
    let (sender, events) = channel();
    thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Some(event) = parse_line(&line) {
                sender.send(event).ok();
            }
        }
    });
    let mut seen = Vec::new();
    let opened = loop {
        match events.recv_timeout(OPENING) {
            Ok(EngineEvent::MicrophoneOpened(id)) => break Some(id),
            Ok(EngineEvent::Ended) | Err(_) => break None,
            Ok(event) => seen.push(event),
        }
    };
    if let Some(mut input) = child.stdin.take() {
        writeln!(input, "stop").ok();
    }
    child.kill().ok();
    child.wait().ok();
    opened.ok_or(seen)
}

// @spec reglages.choisir-le-micro.micro-ouvert-par-le-moteur
#[test]
#[ignore = "mac: autorisation du micro, par le lanceur de tests"]
fn the_engine_opens_the_microphone_given_by_its_identifier_and_says_so() {
    let default = default_input_read_by_the_test();
    assert_eq!(
        opened_microphone(&["--microphone", &default.0]),
        Ok(default)
    );
}

// @spec reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur
#[test]
#[ignore = "mac: autorisation du micro, par le lanceur de tests"]
fn without_an_identifier_the_engine_opens_the_microphone_of_macos_and_says_which() {
    let default = default_input_read_by_the_test();
    assert_eq!(opened_microphone(&[]), Ok(default));
}
