//! Contrat de `vox-moteur` → application : chaque message du contrat (plan technique, « Contrats ») est lu tel
//! qu'écrit, et toute ligne qui ne le suit pas est illisible.

use domain::dictation::{EngineEvent, MicLevel};
use domain::settings::MicrophoneId;
use infrastructure::engine::contract::parse_line;

#[test]
fn each_message_of_the_contract_gives_its_event() {
    let cases = [
        (r#"{"type":"preparing"}"#, EngineEvent::Preparing),
        (
            r#"{"type":"preparation-failed"}"#,
            EngineEvent::PreparationFailed,
        ),
        (r#"{"type":"no-microphone"}"#, EngineEvent::NoMicrophone),
        (
            r#"{"type":"microphone-opened","id":"BuiltInMicrophoneDevice"}"#,
            EngineEvent::MicrophoneOpened(MicrophoneId("BuiltInMicrophoneDevice".to_owned())),
        ),
        (r#"{"type":"listening"}"#, EngineEvent::Listening),
        (
            r#"{"type":"provisional","text":"Bonjour"}"#,
            EngineEvent::Provisional("Bonjour".to_owned()),
        ),
        (
            r#"{"type":"fixed","text":"Bonjour."}"#,
            EngineEvent::Fixed("Bonjour.".to_owned()),
        ),
        (
            r#"{"type":"level","value":0.25}"#,
            EngineEvent::Level(MicLevel::new(0.25)),
        ),
        (
            r#"{"type":"failed","reason":"accès au micro refusé"}"#,
            EngineEvent::Failed,
        ),
        (r#"{"type":"ended"}"#, EngineEvent::Ended),
    ];
    for (line, event) in cases {
        assert_eq!(parse_line(line), Some(event), "ligne : {line}");
    }
}

#[test]
fn texts_are_kept_code_point_for_code_point() {
    assert_eq!(
        parse_line(r#"{"type":"fixed","text":"Ça va ? l’été 👍  à  bientôt "}"#),
        Some(EngineEvent::Fixed(
            "Ça va ? l’été 👍  à  bientôt ".to_owned()
        ))
    );
    assert_eq!(
        parse_line(r#"{"type":"provisional","text":""}"#),
        Some(EngineEvent::Provisional(String::new())),
        "un texte provisoire vide efface le précédent"
    );
}

#[test]
fn a_level_out_of_bounds_is_brought_back_to_the_nearest_bound() {
    assert_eq!(
        parse_line(r#"{"type":"level","value":1.7}"#),
        Some(EngineEvent::Level(MicLevel::new(1.0)))
    );
    assert_eq!(
        parse_line(r#"{"type":"level","value":-0.2}"#),
        Some(EngineEvent::Level(MicLevel::ZERO))
    );
    assert_eq!(
        parse_line(r#"{"type":"level","value":3}"#),
        Some(EngineEvent::Level(MicLevel::new(1.0))),
        "un nombre entier est un nombre"
    );
}

#[test]
fn unknown_fields_and_surrounding_spaces_are_tolerated() {
    assert_eq!(
        parse_line(r#"{"type":"listening","since":12,"extra":{"a":[1]}}"#),
        Some(EngineEvent::Listening)
    );
    assert_eq!(
        parse_line(" {\"type\":\"ended\"}\r\n"),
        Some(EngineEvent::Ended)
    );
}

/// Lignes qui ne suivent pas le contrat : chacune est illisible.
pub(crate) const ILLEGIBLE: [&str; 22] = [
    "",
    "\n",
    r#"{"type": "#,
    "ceci n'est pas du JSON",
    "null",
    "42",
    r#"["listening"]"#,
    r#"{"type":"bidule"}"#,
    r#"{"type":"LISTENING"}"#,
    r#"{"text":"Bonjour."}"#,
    r#"{"type":42}"#,
    r#"{"type":"fixed","text":42}"#,
    r#"{"type":"fixed","text":null}"#,
    r#"{"type":"fixed"}"#,
    r#"{"type":"provisional"}"#,
    r#"{"type":"level","value":"fort"}"#,
    r#"{"type":"level","value":null}"#,
    r#"{"type":"level"}"#,
    r#"{"type":"microphone-opened"}"#,
    r#"{"type":"microphone-opened","id":7}"#,
    r#"{"type":"failed"}"#,
    r#"{"type":"failed","reason":["panne"]}"#,
];

#[test]
fn each_line_off_the_contract_is_illegible() {
    for line in ILLEGIBLE {
        assert_eq!(parse_line(line), None, "ligne : {line:?}");
    }
}
