//! Niveau 4 : la section « Autorisations » de la fenêtre « Réglages » de l'application d'essai construite, lue et
//! pilotée par l'accessibilité (`vox-pilote`) et par des frappes simulées (`vox-simulateur`).
//!
//! L'application d'essai hérite des autorisations du lanceur de tests (accessibilité et micro accordées) : la section
//! montre donc « accordée » deux fois, sans bouton. Les états « non accordée » et leurs boutons sont prouvés au
//! niveau 3 (fenêtre AppKit) et au niveau 2 (cas d'usage), où l'état des autorisations se change.
//!
//! Exigent les autorisations accessibilité et micro du lanceur de tests (`scripts/ci.sh --fonction`) : marqués non
//! exécutés hors de lui, jamais réussis en silence.

use crate::pilote::{
    App, MENU_SETTINGS, SCREEN_TIMEOUT_MS, SETTINGS, SETTINGS_LAUNCH_AT_LOGIN,
    SETTINGS_PERMISSION_ACCESSIBILITY, SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
    SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE, SETTINGS_PERMISSION_MICROPHONE,
    SETTINGS_PERMISSION_MICROPHONE_BUTTON, SETTINGS_SHORTCUT, Seams, fresh_settings_dir, within,
};
use crate::reglages::{TAB, app, focus_on, focused, key, keys_to, open_settings, text_of};
use crate::support::Simulator;
use std::time::Duration;

/// La phrase de la ligne du micro, autorisation accordée.
const MICROPHONE_GRANTED: &str = "Micro : accordée. Pour entendre votre voix.";
/// La phrase de la ligne de l'accessibilité, autorisation accordée.
const ACCESSIBILITY_GRANTED: &str = "Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications.";

/// Les textes visibles de la section, qui ne doivent pas être des éléments lus en plus des phrases.
const VISIBLE_TEXTS: [&str; 3] = ["Accès au micro", "Accordée", "Non accordée"];

/// L'ancien bouton « Ouvrir l'accueil » des Réglages, retiré.
const OLD_BUTTON_ID: &str = "vox.reglages.ouvrir-l-accueil";
const OLD_BUTTON_NAME: &str = "Ouvrir l'accueil";

// @spec reglages.autorisations-accessibles.phrases-lues
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_settings_read_the_two_sentences_in_order_and_not_the_visible_names_and_states() {
    let app = app("autorisations-phrases", false);

    open_settings(&app);

    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || {
            text_of(&app, SETTINGS_PERMISSION_MICROPHONE) == MICROPHONE_GRANTED
        }),
        "phrase du micro : {:?}",
        text_of(&app, SETTINGS_PERMISSION_MICROPHONE)
    );
    assert_eq!(
        text_of(&app, SETTINGS_PERMISSION_ACCESSIBILITY),
        ACCESSIBILITY_GRANTED
    );
    let elements = app.elements(SETTINGS);
    let sentences: Vec<&str> = elements
        .iter()
        .map(|element| element.name.as_str())
        .filter(|name| [MICROPHONE_GRANTED, ACCESSIBILITY_GRANTED].contains(name))
        .collect();
    assert_eq!(
        sentences,
        [MICROPHONE_GRANTED, ACCESSIBILITY_GRANTED],
        "dans cet ordre : {elements:?}"
    );
    for text in VISIBLE_TEXTS {
        assert!(
            elements.iter().all(|element| element.name != text),
            "« {text} » n'est pas un élément lu : {elements:?}"
        );
    }
    let micro = elements
        .iter()
        .filter(|element| element.name == "Micro")
        .count();
    assert_eq!(micro, 1, "un seul élément nommé « Micro » : {elements:?}");
    for id in [
        SETTINGS_PERMISSION_MICROPHONE_BUTTON,
        SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
        SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE,
    ] {
        assert!(
            elements
                .iter()
                .all(|element| element.id.as_deref() != Some(id)),
            "{id} absent quand tout est accordé : {elements:?}"
        );
    }
}

// @spec reglages.montrer-les-autorisations.ancien-bouton-retire
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_old_open_welcome_button_is_gone_from_the_settings() {
    let app = app("autorisations-ancien-bouton", false);

    open_settings(&app);

    assert_eq!(app.element(OLD_BUTTON_ID)["trouve"], false);
    let elements = app.elements(SETTINGS);
    assert!(
        elements
            .iter()
            .all(|element| element.name != OLD_BUTTON_NAME
                && element.id.as_deref() != Some(OLD_BUTTON_ID)),
        "aucun élément « {OLD_BUTTON_NAME} » : {elements:?}"
    );
}

// @spec reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn with_everything_granted_tab_after_the_last_control_stops_on_nothing_of_the_section() {
    let app = app("autorisations-tabulation", false);
    let mut simulator = Simulator::start();
    open_settings(&app);
    focus_on(&app, SETTINGS_LAUNCH_AT_LOGIN);
    keys_to(&app, &mut simulator);

    simulator.play(&key(TAB));

    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || focused(&app)
            .as_deref()
            == Some(SETTINGS_SHORTCUT)),
        "Tab revient au contrôle « Raccourci » : focus sur {:?}",
        focused(&app)
    );
    simulator.finish();
}

// @spec reglages.parler-les-autorisations.section-en-italien
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn in_italian_the_section_says_the_two_sentences_of_the_welcome_in_italian() {
    let app = App::launch_in(
        Seams {
            settings_dir: Some(fresh_settings_dir("autorisations-en-italien")),
            ..Seams::default()
        },
        "(it-IT)",
    );
    app.choose(MENU_SETTINGS);
    assert!(
        app.wait_for(SETTINGS, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Impostazioni »"
    );

    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || {
            text_of(&app, SETTINGS_PERMISSION_MICROPHONE)
                == "Microfono: consentito. Per sentire la tua voce."
        }),
        "phrase du micro : {:?}",
        text_of(&app, SETTINGS_PERMISSION_MICROPHONE)
    );
    assert_eq!(
        text_of(&app, SETTINGS_PERMISSION_ACCESSIBILITY),
        "Accessibilità: consentita. Per scrivere il testo e riconoscere l'abbreviazione di dettatura nelle altre app."
    );
    let elements = app.elements(SETTINGS);
    for text in VISIBLE_TEXTS {
        assert!(
            elements.iter().all(|element| element.name != text),
            "aucun texte français dans la section : {elements:?}"
        );
    }
}
