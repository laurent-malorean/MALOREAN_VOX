//! Le vrai programme `vox-moteur`, dans ce qui ne demande ni micro, ni reconnaissance vocale, ni autorisation
//! (plan technique, étape 7) : liste des micros, commande ou option inconnue, fichier audio illisible, programme
//! absent. Le reste (écoute d'un fichier audio) est au niveau 3 (`tests/mac/moteur.rs`).

use crate::fakes::FakeClock;
use crate::support::Rig;
use application::dictate::{Dictate, DictationPorts};
use application::ports::MicrophoneCatalog;
use domain::dictation::{Beep, EngineEvent, IconState, Notice, PanelView};
use infrastructure::engine::contract::{parse_line, parse_microphones};
use infrastructure::engine::swift_microphones::SwiftMicrophoneCatalog;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use std::process::{Command, Output, Stdio};

/// Lance `vox-moteur` avec ces arguments, entrée fermée, et rend ce qu'il a fait.
fn vox_moteur(args: &[&str]) -> Output {
    Command::new(env!("VOX_MOTEUR"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("vox-moteur lancé")
}

/// Les lignes de la sortie standard, en texte.
fn lines(output: &Output) -> Vec<String> {
    String::from_utf8(output.stdout.clone())
        .expect("sortie en UTF-8")
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_list_of_microphones_follows_the_contract() {
    let output = vox_moteur(&["microphones"]);
    assert!(output.status.success(), "{:?}", output.status);
    let lines = lines(&output);
    assert_eq!(lines.len(), 1, "une seule ligne : {lines:?}");
    let microphones = parse_microphones(lines[0].as_bytes())
        .unwrap_or_else(|| panic!("réponse lisible : {}", lines[0]));
    assert_eq!(
        SwiftMicrophoneCatalog::vox_moteur().connected(),
        microphones,
        "le catalogue lit le vrai programme"
    );
}

#[test]
fn an_unknown_command_writes_nothing_and_fails() {
    let output = vox_moteur(&["chanter"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty(), "{:?}", lines(&output));
}

#[test]
fn an_unknown_option_of_listen_is_a_failure_then_the_end() {
    for args in [
        &["listen", "--volume", "11"][..],
        &["listen", "--language"][..],
    ] {
        let output = vox_moteur(args);
        let events: Vec<_> = lines(&output).iter().map(|l| parse_line(l)).collect();
        assert_eq!(
            events,
            vec![Some(EngineEvent::Failed), Some(EngineEvent::Ended)],
            "{args:?}"
        );
    }
}

#[test]
fn an_unreadable_audio_file_is_no_microphone_then_the_end() {
    let output = vox_moteur(&["listen", "--audio-file", "/nonexistent/voix.aiff"]);
    assert!(output.status.success(), "{:?}", output.status);
    let events: Vec<_> = lines(&output).iter().map(|l| parse_line(l)).collect();
    assert_eq!(
        events,
        vec![Some(EngineEvent::NoMicrophone), Some(EngineEvent::Ended)]
    );
}

/// Le cas d'usage du banc d'essai, avec ce moteur de dictée réel à la place du faux, bips activés.
fn rig_with(transcriber: SwiftTranscriber) -> Rig {
    let mut rig = Rig::new().with_beeps();
    let ports = DictationPorts {
        transcriber: Box::new(transcriber),
        writer: Box::new(rig.writer.clone()),
        secure_input: Box::new(rig.secure_input.clone()),
        beeps: Box::new(rig.beeps.clone()),
        display: Box::new(rig.display.clone()),
        permissions: Box::new(rig.permissions.clone()),
        settings: Box::new(rig.settings.clone()),
        microphones: Box::new(rig.catalog.clone()),
        clock: Box::new(FakeClock::clone(&rig.clock)),
    };
    rig.dictate = Dictate::new(ports, rig.requests.feedback());
    rig
}

// @spec dictee.arret-du-moteur.lancement-impossible
#[test]
fn a_missing_engine_program_ends_the_dictation_with_the_message_and_one_end_beep() {
    let absent = format!("{}-absent", env!("VOX_MOTEUR"));
    let mut rig = rig_with(SwiftTranscriber::with_program(absent, Vec::<String>::new()));

    rig.tap();

    assert_eq!(rig.display.icons().last(), Some(&IconState::Idle));
    assert!(rig.writer.texts().is_empty());
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::DictationStopped)
    );
    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}
