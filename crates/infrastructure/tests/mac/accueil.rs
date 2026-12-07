//! Niveau 4 : l'accueil de l'application d'essai construite, ouvert par le bouton « Ouvrir l'accueil » des Réglages,
//! lu et piloté par l'accessibilité (`vox-pilote`), avec des événements simulés (`vox-simulateur`, dont les frappes
//! ne partent que si l'application attendue est au premier plan) et des clics simulés.
//!
//! L'application d'essai hérite des autorisations du lanceur de tests (accessibilité et micro accordées) : l'accueil
//! ne s'ouvre donc pas au lancement, et montre « Tout est prêt » une fois ouvert. Chaque application d'essai a son
//! propre dossier des réglages (`MALOREAN_VOX_DOSSIER_REGLAGES`, dans le dossier temporaire des tests), jamais celui
//! de l'utilisateur ; elle n'inscrit jamais le lancement à l'ouverture de session auprès de macOS.
//!
//! Exigent les autorisations accessibilité et micro du lanceur de tests (`scripts/ci.sh --fonction`) : marqués non
//! exécutés hors de lui, jamais réussis en silence.

use crate::pilote::{
    App, AxElement, Frame, MENU_SETTINGS, SCREEN_TIMEOUT_MS, SETTINGS, SETTINGS_OPEN_WELCOME,
    SETTINGS_SHORTCUT, Seams, WELCOME, WELCOME_ACCESSIBILITY, WELCOME_ACCESSIBILITY_BUTTON,
    WELCOME_CONCLUSION, WELCOME_MICROPHONE, WELCOME_MICROPHONE_BUTTON, WELCOME_TITLE,
    fresh_settings_dir, frontmost, pilot, within,
};
use crate::reglages::{
    KNOWN_FILE, NOTHING_COMES, SPACE, TAB, app, click_on, command, focused, key, keys_to,
    open_settings, setting_values, settings_file, text_of, windows,
};
use crate::support::Simulator;
use std::time::Duration;

/// Le titre de la fenêtre de l'accueil, en français.
const WINDOW_TITLE: &str = "Accueil";
/// Le titre montré dans l'accueil.
const TITLE: &str = "Bienvenue dans MALOREAN_VOX";
/// La ligne du micro, autorisation accordée.
const MICROPHONE_GRANTED: &str = "Micro : accordée. Pour entendre votre voix.";
/// La ligne de l'accessibilité, autorisation accordée.
const ACCESSIBILITY_GRANTED: &str = "Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications.";
/// La conclusion avec le raccourci de dictée par défaut.
const ALL_SET: &str = "Tout est prêt : tapotez ⌘ droite pour dicter.";
/// Les trois boutons de l'accueil, qu'aucune autorisation manquante ne fait montrer ici.
const BUTTONS: [&str; 3] = [
    "Autoriser le micro",
    "Ouvrir les réglages du micro",
    "Ouvrir les réglages d'accessibilité",
];
/// Nombre maximal de tabulations pour atteindre « Ouvrir l'accueil », dernier des huit contrôles des Réglages.
const TABS_TO_OPEN_WELCOME: usize = 8;

fn screen_timeout() -> Duration {
    Duration::from_millis(SCREEN_TIMEOUT_MS)
}

/// Les identifiants des fenêtres de l'application qui sont l'accueil.
fn welcome_windows(app: &App) -> usize {
    windows(app)
        .0
        .iter()
        .filter(|id| id.as_deref() == Some(WELCOME))
        .count()
}

/// Le titre de la fenêtre `id` de l'application, lu par l'accessibilité.
fn window_title(app: &App, id: &str) -> Option<String> {
    let reply = pilot(&["fenetres", &app.pid().to_string()]);
    reply["fenetres"]
        .as_array()
        .expect("liste des fenêtres")
        .iter()
        .find(|window| window["identifiant"] == id)
        .and_then(|window| window["titre"].as_str().map(str::to_owned))
}

/// Ouvre l'accueil par un clic sur « Ouvrir l'accueil » des Réglages déjà ouverts, et attend sa fenêtre.
fn open_welcome_by_click(app: &App) {
    click_on(app, SETTINGS_OPEN_WELCOME);
    assert!(
        app.wait_for(WELCOME, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Accueil »"
    );
}

/// L'application d'essai (fichier des réglages connu), ses Réglages ouverts par le menu, puis l'accueil par le bouton.
fn welcome_from_settings(name: &str) -> App {
    let app = app(name, false);
    open_settings(&app);
    open_welcome_by_click(&app);
    app
}

/// Les éléments de la fenêtre de l'accueil, une fois sa conclusion montrée.
fn welcome_elements(app: &App, conclusion: &str) -> Vec<AxElement> {
    assert!(
        within(screen_timeout(), || text_of(app, WELCOME_CONCLUSION)
            == conclusion),
        "conclusion « {conclusion} »"
    );
    app.elements(WELCOME)
}

// @spec accueil.guider.titre
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_welcome_opened_from_the_settings_has_its_title_and_its_window_title() {
    let app = welcome_from_settings("accueil-titre");

    assert_eq!(window_title(&app, WELCOME).as_deref(), Some(WINDOW_TITLE));
    assert_eq!(text_of(&app, WELCOME_TITLE), TITLE);
}

// @spec accueil.guider.sans-bouton-si-tout-accorde
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn with_everything_granted_the_welcome_shows_none_of_its_buttons() {
    let app = welcome_from_settings("accueil-sans-bouton");

    let elements = welcome_elements(&app, ALL_SET);

    for id in [WELCOME_MICROPHONE_BUTTON, WELCOME_ACCESSIBILITY_BUTTON] {
        assert!(
            elements
                .iter()
                .all(|element| element.id.as_deref() != Some(id)),
            "{id} absent : {elements:?}"
        );
    }
    for button in BUTTONS {
        assert!(
            elements.iter().all(|element| element.name != button),
            "bouton « {button} » absent : {elements:?}"
        );
    }
}

// @spec accueil.guider.lu-par-l-accessibilite
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_welcome_reads_title_rows_and_conclusion_in_order_and_names_every_element() {
    let app = welcome_from_settings("accueil-lu");

    let elements = welcome_elements(&app, ALL_SET);

    let expected = [TITLE, MICROPHONE_GRANTED, ACCESSIBILITY_GRANTED, ALL_SET];
    let read: Vec<&str> = elements
        .iter()
        .map(|element| element.name.as_str())
        .filter(|name| expected.contains(name))
        .collect();
    assert_eq!(read, expected, "ordre de lecture : {elements:?}");
    for (id, text) in [
        (WELCOME_MICROPHONE, MICROPHONE_GRANTED),
        (WELCOME_ACCESSIBILITY, ACCESSIBILITY_GRANTED),
    ] {
        assert_eq!(text_of(&app, id), text, "{id}");
    }
    let unnamed: Vec<&AxElement> = elements
        .iter()
        .filter(|element| element.name.is_empty())
        .collect();
    assert!(unnamed.is_empty(), "éléments sans nom : {unnamed:?}");
}

// @spec accueil.conclure.deja-pret-bout-en-bout
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn with_everything_granted_and_the_default_shortcut_the_welcome_says_all_set() {
    let app = welcome_from_settings("accueil-deja-pret");

    assert!(
        within(screen_timeout(), || text_of(&app, WELCOME_CONCLUSION)
            == ALL_SET),
        "conclusion : {:?}",
        text_of(&app, WELCOME_CONCLUSION)
    );
}

// @spec accueil.guider.cmd-w-ferme
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn command_w_closes_the_welcome_and_keeps_the_settings_open_unchanged() {
    let app = welcome_from_settings("accueil-cmd-w");
    let mut simulator = Simulator::start();
    assert!(
        within(screen_timeout(), || windows(&app).1.as_deref()
            == Some(WELCOME)),
        "accueil au premier plan : {:?}",
        windows(&app)
    );
    let before = setting_values(&app);
    keys_to(&app, &mut simulator);

    simulator.play(&command('w'));

    assert!(
        app.wait_for(WELCOME, false, SCREEN_TIMEOUT_MS),
        "accueil fermé"
    );
    assert_eq!(
        windows(&app).0,
        [Some(SETTINGS.to_owned())],
        "Réglages ouverts"
    );
    assert_eq!(setting_values(&app), before, "aucun réglage ne change");
    assert_eq!(
        settings_file(app.settings_dir()).as_deref(),
        Some(KNOWN_FILE),
        "fichier des réglages inchangé"
    );
    simulator.finish();
}

// @spec reglages.rouvrir-l-accueil.double-clic
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn two_clicks_100_ms_apart_on_open_welcome_open_a_single_welcome() {
    let app = app("accueil-double-clic", false);
    open_settings(&app);
    let element = app.element(SETTINGS_OPEN_WELCOME);
    assert_eq!(element["trouve"], true, "bouton « Ouvrir l'accueil »");
    let frame = Frame::of(&element["cadre"]);

    pilot(&[
        "cliquer",
        &frame.center_x().to_string(),
        &frame.center_y().to_string(),
        "2",
        "100",
    ]);

    assert!(
        app.wait_for(WELCOME, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Accueil »"
    );
    assert!(
        !within(NOTHING_COMES, || welcome_windows(&app) != 1),
        "une seule fenêtre d'accueil : {:?}",
        windows(&app)
    );
}

// @spec reglages.rouvrir-l-accueil.deja-ouvert
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn reopening_a_hidden_welcome_brings_it_in_front_without_a_second_window() {
    let app = welcome_from_settings("accueil-deja-ouvert");
    let mut simulator = Simulator::start();
    simulator.activate_target(0);
    assert!(
        within(screen_timeout(), || frontmost().0 != app.pid()),
        "l'application cible est devant"
    );

    open_settings(&app);
    click_on(&app, SETTINGS_OPEN_WELCOME);

    assert!(
        within(screen_timeout(), || frontmost().0 == app.pid()),
        "MALOREAN_VOX au premier plan"
    );
    assert!(
        within(screen_timeout(), || windows(&app).1.as_deref()
            == Some(WELCOME)),
        "accueil devant : {:?}",
        windows(&app)
    );
    let (ids, _) = windows(&app);
    assert_eq!(
        welcome_windows(&app),
        1,
        "une seule fenêtre d'accueil : {ids:?}"
    );
    assert!(
        ids.contains(&Some(SETTINGS.to_owned())),
        "Réglages ouverts : {ids:?}"
    );
    simulator.finish();
}

// @spec reglages.rouvrir-l-accueil.au-clavier
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn tab_to_open_welcome_then_space_opens_the_welcome_in_front_of_the_settings() {
    let app = app("accueil-au-clavier", false);
    let mut simulator = Simulator::start();
    open_settings(&app);
    let before = setting_values(&app);
    keys_to(&app, &mut simulator);
    let mut tabs = 0;
    while focused(&app).as_deref() != Some(SETTINGS_OPEN_WELCOME) {
        assert!(
            tabs < TABS_TO_OPEN_WELCOME,
            "« Ouvrir l'accueil » atteint par Tab : focus sur {:?}",
            focused(&app)
        );
        simulator.play(&key(TAB));
        tabs += 1;
        // Le focus suit la frappe : attendre qu'il ait quitté le contrôle précédent, borné.
        let _moved = within(Duration::from_millis(500), || {
            focused(&app).as_deref() == Some(SETTINGS_OPEN_WELCOME)
        });
    }

    simulator.play(&key(SPACE));

    assert!(
        app.wait_for(WELCOME, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Accueil »"
    );
    assert!(
        within(screen_timeout(), || windows(&app).1.as_deref()
            == Some(WELCOME)),
        "accueil devant les Réglages : {:?}",
        windows(&app)
    );
    assert!(
        windows(&app).0.contains(&Some(SETTINGS.to_owned())),
        "Réglages ouverts"
    );
    assert_eq!(setting_values(&app), before, "aucun réglage ne change");
    assert_eq!(
        settings_file(app.settings_dir()).as_deref(),
        Some(KNOWN_FILE),
        "fichier des réglages inchangé"
    );
    simulator.finish();
}

// @spec interface.parler-la-langue-du-mac.accueil-en-italien
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn in_italian_the_welcome_says_all_set_with_the_shortcut_label_of_the_settings() {
    let app = App::launch_in(
        Seams {
            settings_dir: Some(fresh_settings_dir("accueil-en-italien")),
            ..Seams::default()
        },
        "(it-IT)",
    );
    app.choose(MENU_SETTINGS);
    assert!(
        app.wait_for(SETTINGS, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Impostazioni »"
    );
    let shortcut_label = text_of(&app, SETTINGS_SHORTCUT);

    open_welcome_by_click(&app);

    assert_eq!(window_title(&app, WELCOME).as_deref(), Some("Benvenuto"));
    assert_eq!(text_of(&app, WELCOME_TITLE), "Benvenuto in MALOREAN_VOX");
    let all_set = "Tutto pronto: premi brevemente ⌘ destro per dettare.";
    assert!(
        within(screen_timeout(), || text_of(&app, WELCOME_CONCLUSION)
            == all_set),
        "conclusion : {:?}",
        text_of(&app, WELCOME_CONCLUSION)
    );
    assert_eq!(
        shortcut_label, "⌘ destro",
        "libellé du contrôle « Raccourci »"
    );
    assert!(
        all_set.contains(&format!(" {shortcut_label} ")),
        "la conclusion reprend le libellé des Réglages"
    );
}
