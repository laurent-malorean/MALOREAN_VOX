//! `SwiftLanguageCatalog`, catalogue des langues de dictée (plan technique du changement `reglages`, étape 9, contrat
//! de `vox-moteur languages`) : réponse lue avec de faux programmes `/bin/sh`, et liste vide pour un programme
//! absent, une réponse illisible ou un programme muet ; le vrai catalogue de macOS, comparé à celui que lit le test.

use application::ports::DictationLanguageCatalog;
use domain::settings::{DictationLanguage, TranscribableLanguage};
use infrastructure::engine::contract::{LanguageEntry, LanguagesReply, parse_languages};
use infrastructure::engine::swift_languages::SwiftLanguageCatalog;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Catalogue par `sh -c script` : `$0` vaut `languages`.
fn shell(script: &str) -> SwiftLanguageCatalog {
    SwiftLanguageCatalog::with_program("/bin/sh", ["-c", script])
        .with_timeout(Duration::from_millis(500))
}

fn languages(entries: &[(&str, &str)]) -> Vec<TranscribableLanguage> {
    entries
        .iter()
        .map(|(id, name)| TranscribableLanguage {
            language: DictationLanguage((*id).to_owned()),
            name: (*name).to_owned(),
        })
        .collect()
}

#[test]
fn the_transcribable_languages_are_read_from_the_reply() {
    let catalog = shell(concat!(
        r#"[ "$0" = languages ] || exit 3; "#,
        r#"echo '{"languages":[{"id":"fr-FR","name":"Français (France)"},"#,
        r#"{"id":"en-US","name":"English (United States)"}]}'"#,
    ));
    assert_eq!(
        catalog.transcribable(),
        languages(&[
            ("fr-FR", "Français (France)"),
            ("en-US", "English (United States)")
        ])
    );
}

#[test]
fn names_with_accents_emoji_and_eighty_characters_are_read_whole() {
    let long = "Ñ".repeat(80);
    let reply = LanguagesReply {
        languages: vec![
            LanguageEntry {
                id: "pt-BR".to_owned(),
                name: "Português (Brasil) 🇧🇷".to_owned(),
            },
            LanguageEntry {
                id: "es-ES".to_owned(),
                name: long.clone(),
            },
        ],
    };
    let line = serde_json::to_string(&reply).expect("réponse écrite");
    assert_eq!(
        serde_json::from_str::<LanguagesReply>(&line).expect("réponse relue"),
        reply,
        "aller-retour JSON"
    );
    let catalog = shell(&format!("printf '%s\\n' '{line}'"));
    assert_eq!(
        catalog.transcribable(),
        languages(&[("pt-BR", "Português (Brasil) 🇧🇷"), ("es-ES", &long)])
    );
    assert_eq!(catalog.transcribable()[1].name.chars().count(), 80);
}

#[test]
fn an_empty_catalog_is_an_empty_list() {
    assert_eq!(
        shell(r#"echo '{"languages":[]}'"#).transcribable(),
        languages(&[])
    );
}

#[test]
fn a_missing_program_gives_an_empty_list() {
    let catalog =
        SwiftLanguageCatalog::with_program("/nonexistent/vox-moteur", Vec::<String>::new());
    assert_eq!(catalog.transcribable(), languages(&[]));
}

#[test]
fn an_illegible_reply_gives_an_empty_list() {
    for reply in [
        "pas du JSON",
        r#"{"languages":"fr-FR"}"#,
        r#"{"languages":[{"name":"Français"}]}"#,
        r#"{"languages":[{"id":"fr-FR"}]}"#,
        r#"[{"languages":[]}]"#,
    ] {
        let catalog = shell(&format!("echo '{reply}'"));
        assert_eq!(catalog.transcribable(), languages(&[]), "réponse : {reply}");
    }
}

#[test]
fn a_program_that_never_answers_gives_an_empty_list_and_is_stopped() {
    // Le programme muet est arrêté à l'échéance : `transcribable` rend la main malgré `sleep 30`.
    assert_eq!(shell("exec sleep 30").transcribable(), languages(&[]));
}

#[test]
fn the_reply_contract_tolerates_unknown_fields() {
    assert_eq!(
        parse_languages(
            r#"{"languages":[{"id":"fr-FR","name":"Français","x":1}],"v":1}"#.as_bytes()
        ),
        Some(languages(&[("fr-FR", "Français")]))
    );
    assert_eq!(parse_languages(b"{}"), None);
}

/// Les identifiants des langues que macOS sait transcrire, lus directement auprès de macOS
/// (`SpeechTranscriber.supportedLocales`) par le programme d'essai `vox-releve-macos`.
fn languages_read_by_the_test() -> Vec<String> {
    let output = Command::new(env!("VOX_RELEVE_MACOS"))
        .arg("langues")
        .stdin(Stdio::null())
        .output()
        .expect("vox-releve-macos lancé");
    assert!(output.status.success(), "{:?}", output.status);
    let mut ids: Vec<String> = String::from_utf8(output.stdout)
        .expect("sortie UTF-8")
        .lines()
        .map(str::to_owned)
        .collect();
    ids.sort();
    ids
}

// @spec reglages.choisir-la-langue-de-dictee.catalogue-de-macos
#[test]
#[ignore = "mac: lit les langues que ce Mac sait transcrire (niveau 3 ; vide sur un Mac virtualisé)"]
fn the_catalog_of_the_application_gives_exactly_the_languages_macos_transcribes() {
    let expected = languages_read_by_the_test();
    assert!(
        !expected.is_empty(),
        "macOS sait transcrire au moins une langue"
    );

    let read = SwiftLanguageCatalog::vox_moteur().transcribable();

    let mut ids: Vec<String> = read.iter().map(|l| l.language.0.clone()).collect();
    ids.sort();
    assert_eq!(ids, expected, "ni plus ni moins");
    assert!(
        read.iter()
            .all(|l| l.name.chars().next().is_some_and(|c| !c.is_lowercase())),
        "chaque langue a un nom, qui ne commence jamais par une minuscule : {read:?}"
    );
}
