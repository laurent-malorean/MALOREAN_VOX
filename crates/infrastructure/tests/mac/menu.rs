//! Niveau 4 : le menu de l'icône de l'application d'essai construite, lu et piloté par l'accessibilité
//! (`vox-pilote menu-elements` et `menu`) : son contenu et son ordre, sa langue, « Démarrer » et « Arrêter » sans
//! prendre le premier plan, la fin réelle de l'application par « Quitter » avec ses programmes.
//!
//! Les programmes lancés par l'application (moteur de dictée, écoute du clavier) sont relevés par leur numéro avant le
//! choix de « Quitter » (`pgrep -P`) : après la fin de l'application, ils seraient rattachés à `launchd`.
//!
//! Exigent les autorisations accessibilité et micro du lanceur de tests (`scripts/ci.sh --fonction`) : marqués non
//! exécutés hors de lui, jamais réussis en silence.

use crate::bout_en_bout::{GREETING, app_on_file, start_listening, wait_spoken, wait_written};
use crate::moteur::voice_file_saying;
use crate::pilote::{
    App, LISTENING_INDICATOR, LISTENING_PANEL, LISTENING_TIMEOUT_MS, MENU_DICTATE, MENU_QUIT,
    MENU_SETTINGS, MENU_WELCOME, MenuEntry, SCREEN_TIMEOUT_MS, STATUS_ICON, Seams, frontmost,
    pilot, processes_named, running, within,
};
use crate::support::Simulator;
use application::ports::Clock;
use infrastructure::system_clock::SystemClock;
use std::time::Duration;

/// La fin de l'application et de ses programmes, comptée depuis le choix de « Quitter ».
const QUIT_LIMIT: Duration = Duration::from_secs(3);
const ENGINE: &str = "vox-moteur";
const KEYBOARD: &str = "vox-clavier";

/// Le menu de l'icône au repos, en français.
fn menu_at_rest() -> Vec<MenuEntry> {
    vec![
        MenuEntry::item("Démarrer la dictée", MENU_DICTATE),
        MenuEntry::separator(),
        MenuEntry::item("Réglages…", MENU_SETTINGS),
        MenuEntry::item("Accueil", MENU_WELCOME),
        MenuEntry::separator(),
        MenuEntry::item("Quitter", MENU_QUIT),
    ]
}

/// Les titres des éléments du menu, sans les séparateurs.
fn titles(entries: &[MenuEntry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| entry.title.clone())
        .collect()
}

/// Les numéros des programmes `name` lancés par l'application.
fn children_named(app: &App, name: &str) -> Vec<u32> {
    app.children()
        .into_iter()
        .filter(|(_, child)| child == name)
        .map(|(pid, _)| pid)
        .collect()
}

/// Les mots d'un texte reconnu, en minuscules, sans ponctuation.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Une dictée en écoute dans l'application cible de forme « texte », après la parole du fichier audio (texte fixé
/// « Bonjour ») ; rend l'application, le simulateur et les programmes lancés par l'application à ce moment.
fn listening_with_greeting(name: &str) -> (App, Simulator, Vec<u32>, Vec<u32>) {
    let app = app_on_file(voice_file_saying(name, GREETING));
    let mut simulator = Simulator::with_target("texte");
    start_listening(&app, &mut simulator);
    wait_spoken(&app);
    let engines = children_named(&app, ENGINE);
    let keyboards = children_named(&app, KEYBOARD);
    assert_eq!(engines.len(), 1, "un programme du moteur de dictée");
    assert_eq!(keyboards.len(), 1, "un programme de l'écoute du clavier");
    (app, simulator, engines, keyboards)
}

// @spec menu.proposer.repos
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn at_rest_the_icon_menu_shows_start_settings_welcome_and_quit() {
    let app = App::launch(Seams::default());

    let entries = app.menu_entries();

    assert_eq!(
        titles(&entries),
        ["Démarrer la dictée", "Réglages…", "Accueil", "Quitter"],
        "{entries:?}"
    );
}

// @spec menu.proposer.ordre
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_icon_menu_is_exactly_start_separator_settings_welcome_separator_quit_without_shortcut() {
    let app = App::launch(Seams::default());

    let entries = app.menu_entries();

    assert_eq!(entries, menu_at_rest());
    assert!(
        entries.iter().all(|entry| entry.shortcut.is_none()),
        "aucun équivalent clavier : {entries:?}"
    );
}

// @spec menu.proposer.pendant-la-dictee
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn while_listening_only_the_first_item_becomes_stop_at_the_same_place() {
    let app = app_on_file(voice_file_saying("menu-pendant", GREETING));
    let mut simulator = Simulator::start();
    let at_rest = app.menu_entries();
    assert_eq!(at_rest, menu_at_rest(), "menu au repos");

    start_listening(&app, &mut simulator);
    let during = app.menu_entries();

    let mut expected = menu_at_rest();
    expected[0] = MenuEntry::item("Arrêter la dictée", MENU_DICTATE);
    assert_eq!(during, expected);
    assert_eq!(during[1..], at_rest[1..], "le reste du menu ne change pas");
    simulator.finish();
}

// @spec menu.proposer.premier-plan-garde
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn start_and_stop_from_the_menu_keep_the_target_in_front_and_write_in_its_field() {
    let app = app_on_file(voice_file_saying("premier-plan", "Bonjour à tous"));
    let mut simulator = Simulator::with_target("texte");
    let before = frontmost();
    assert_eq!(before.1, "AXTextArea", "curseur dans le champ de la cible");

    assert_eq!(app.choose(MENU_DICTATE), "Démarrer la dictée");
    assert_eq!(frontmost(), before, "après « Démarrer la dictée »");
    assert!(
        app.wait_for(LISTENING_INDICATOR, true, LISTENING_TIMEOUT_MS),
        "dictée en écoute"
    );
    assert_eq!(frontmost(), before, "pendant l'écoute");
    wait_spoken(&app);
    assert_eq!(frontmost(), before, "après la fin du fichier audio");
    assert_eq!(app.choose(MENU_DICTATE), "Arrêter la dictée");
    assert_eq!(frontmost(), before, "après « Arrêter la dictée »");
    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "dictée arrêtée"
    );
    wait_written(&app);
    assert_eq!(frontmost(), before, "après l'écriture");

    let written = simulator.report().texte;
    simulator.finish();
    assert_eq!(words(&written), ["bonjour", "à", "tous"], "{written:?}");
    assert!(
        written.ends_with(' ') && !written.ends_with("  "),
        "le texte reconnu suivi d'une espace : {written:?}"
    );
}

// @spec menu.proposer.quitter-au-repos
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn quit_at_rest_ends_the_application_its_icon_and_its_keyboard_watch_within_3_s() {
    let engines_before = processes_named(ENGINE);
    let mut app = App::launch(Seams::default());
    let mut simulator = Simulator::with_target("texte");
    let keyboards = children_named(&app, KEYBOARD);
    assert_eq!(keyboards.len(), 1, "un programme de l'écoute du clavier");
    let pid = app.pid().to_string();
    let clock = SystemClock::new();

    assert_eq!(app.choose(MENU_QUIT), "Quitter");
    // Les 3 s se comptent à partir du choix, pas du temps que met le pilote à ouvrir le menu (mesuré : 0,5 s).
    let chosen = clock.now();

    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(
        app.exits_within(left),
        "application terminée en 3 s au plus"
    );
    assert_eq!(
        pilot(&["element", &pid, STATUS_ICON])["trouve"],
        false,
        "icône disparue de la barre des menus"
    );
    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(
        within(left, || keyboards.iter().all(|k| !running(*k))),
        "écoute du clavier terminée : {keyboards:?}"
    );
    let new_engines: Vec<_> = processes_named(ENGINE)
        .into_iter()
        .filter(|engine| !engines_before.contains(engine))
        .collect();
    assert_eq!(
        new_engines,
        Vec::<u32>::new(),
        "aucun moteur de dictée lancé"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
}

// @spec menu.proposer.quitter-pendant-la-dictee
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn quit_while_listening_ends_the_application_with_its_engine_and_writes_nothing() {
    let (mut app, mut simulator, engines, _) = listening_with_greeting("quitter-pendant");
    let clock = SystemClock::new();

    assert_eq!(app.choose(MENU_QUIT), "Quitter");
    // Les 3 s se comptent à partir du choix, pas du temps que met le pilote à ouvrir le menu (mesuré : 0,5 s).
    let chosen = clock.now();

    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(app.exits_within(left), "application terminée");
    // Un programme fini attend d'être relevé par `launchd` après la fin de l'application : attente bornée.
    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(
        within(left, || engines.iter().all(|engine| !running(*engine))),
        "programme du moteur de dictée terminé avec l'application : {engines:?}"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
}

// @spec menu.proposer.quitter-sans-programme-orphelin
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn three_seconds_after_quit_no_engine_nor_keyboard_watch_of_the_application_runs() {
    let (mut app, mut simulator, engines, keyboards) = listening_with_greeting("orphelin");
    let programs: Vec<u32> = engines.into_iter().chain(keyboards).collect();
    let clock = SystemClock::new();

    assert_eq!(app.choose(MENU_QUIT), "Quitter");
    // Les 3 s se comptent à partir du choix, pas du temps que met le pilote à ouvrir le menu (mesuré : 0,5 s).
    let chosen = clock.now();

    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(app.exits_within(left), "application terminée");
    let left = QUIT_LIMIT.saturating_sub(clock.now().since(chosen));
    assert!(
        within(left, || programs.iter().all(|p| !running(*p))),
        "3 s après le choix, aucun programme lancé par l'application ne tourne : {programs:?}"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "", "l'application cible n'a rien reçu");
    assert_eq!(report.texte, "");
}

// @spec interface.parler-la-langue-du-mac.menu-en-italien
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn with_italian_preferred_the_first_menu_item_is_avvia_dettatura() {
    let app = App::launch_in(Seams::default(), "(it-IT)");

    let entries = app.menu_entries();

    assert_eq!(
        entries.first().and_then(|entry| entry.title.as_deref()),
        Some("Avvia dettatura"),
        "{entries:?}"
    );
}

// @spec interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn with_japanese_preferred_the_first_menu_item_is_start_dictation() {
    let app = App::launch_in(Seams::default(), "(ja-JP)");

    let entries = app.menu_entries();

    assert_eq!(
        entries.first().and_then(|entry| entry.title.as_deref()),
        Some("Start Dictation"),
        "{entries:?}"
    );
}
