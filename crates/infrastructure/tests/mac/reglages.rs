//! Niveau 4 : les Réglages de l'application d'essai construite, ouverts par « Réglages… » du menu de l'icône, lus et
//! pilotés par l'accessibilité (`vox-pilote`), avec des événements simulés (`vox-simulateur`, dont les frappes ne
//! partent que si l'application attendue est au premier plan) et des clics simulés.
//!
//! Chaque application d'essai a son propre dossier des réglages (`MALOREAN_VOX_DOSSIER_REGLAGES`, dans le dossier
//! temporaire des tests), jamais celui de l'utilisateur ; l'application d'essai garde le lancement à l'ouverture de
//! session en mémoire et n'inscrit jamais rien auprès de macOS. Seuls les tests des raccourcis d'édition touchent au
//! presse-papiers : le simulateur le relève à son lancement et le remet à sa fin. Le moteur de dictée écoute un
//! fichier audio produit par `say`, jamais le micro.
//!
//! Exigent les autorisations accessibilité et micro du lanceur de tests (`scripts/ci.sh --fonction`) : marqués non
//! exécutés hors de lui, jamais réussis en silence.

use crate::bout_en_bout::{
    GREETING, GREETING_WRITTEN, start_listening, tap_right_command, wait_spoken, wait_written,
};

use crate::moteur::voice_file_saying;
use crate::pilote::{
    App, Frame, LISTENING_INDICATOR, LISTENING_PANEL, LISTENING_TIMEOUT_MS, MENU_SETTINGS,
    SCREEN_TIMEOUT_MS, SETTINGS, SETTINGS_BEEPS, SETTINGS_LANGUAGE, SETTINGS_LAUNCH_AT_LOGIN,
    SETTINGS_MICROPHONE, SETTINGS_RESTORE_SHORTCUT, SETTINGS_SHORTCUT, SETTINGS_SHORTCUT_MESSAGE,
    SETTINGS_TRY_DICTATION, STATUS_ICON, Seams, fresh_settings_dir, frontmost, pilot, within,
};
use crate::support::{Line, Simulator, line};
use infrastructure::settings_file::SETTINGS_FILE_NAME;
use serde_json::Value;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

/// Le contrôle « Raccourci » qui attend un geste.
const WAITING: &str = "Pressez un raccourci…";
/// Le raccourci de dictée par défaut, tel que le montre le contrôle « Raccourci ».
const RIGHT_COMMAND: &str = "⌘ droite";
/// Ctrl+Maj+D, tel que le montre le contrôle « Raccourci ».
const CONTROL_SHIFT_D: &str = "⌃⇧D";
/// Le fichier des réglages au lancement : bips désactivés, langue `fr-FR`. La double espace le distingue de toute
/// réécriture par l'application, qui n'en met qu'une.
pub(crate) const KNOWN_FILE: &[u8] = br#"{"beeps": false,  "dictation_language": "fr-FR"}"#;
/// Attente bornée d'un changement qui ne doit pas venir.
pub(crate) const NOTHING_COMES: Duration = Duration::from_millis(1_500);
/// Attente maximale d'une dictée arrêtée par le silence, puis écrite (délai de silence de 30 s, puis l'écriture).
const SILENCE_STOP: Duration = Duration::from_secs(60);
/// Taille du fichier des réglages trop gros (la limite est de 1 000 000 octets).
const TWO_MEGABYTES: usize = 2_000_000;
/// L'icône de la barre des menus apparaît en 2 s au plus après le lancement, même avec un fichier trop gros.
const ICON_LIMIT: Duration = Duration::from_secs(2);

/// Les contrôles dont la valeur est un réglage.
const SETTING_CONTROLS: [&str; 5] = [
    SETTINGS_SHORTCUT,
    SETTINGS_LANGUAGE,
    SETTINGS_MICROPHONE,
    SETTINGS_BEEPS,
    SETTINGS_LAUNCH_AT_LOGIN,
];

/// Les sept contrôles de la fenêtre et leur nom, dans l'ordre des tabulations.
const NAMED_CONTROLS: [(&str, &str); 7] = [
    (SETTINGS_SHORTCUT, "Raccourci"),
    (
        SETTINGS_RESTORE_SHORTCUT,
        "Rétablir le raccourci par défaut",
    ),
    (SETTINGS_LANGUAGE, "Langue de dictée"),
    (SETTINGS_MICROPHONE, "Micro"),
    (SETTINGS_TRY_DICTATION, "Essai de la dictée"),
    (SETTINGS_BEEPS, "Bips au début et à la fin de la dictée"),
    (SETTINGS_LAUNCH_AT_LOGIN, "Lancer à l'ouverture de session"),
];

/// L'application d'essai, son dossier des réglages contenant `KNOWN_FILE` ; sur le fichier audio « Bonjour » si
/// `voice` (toute dictée démarrée l'écoute, jamais le micro).
pub(crate) fn app(name: &str, voice: bool) -> App {
    let dir = fresh_settings_dir(name);
    std::fs::write(dir.join(SETTINGS_FILE_NAME), KNOWN_FILE).expect("fichier des réglages écrit");
    App::launch(Seams {
        audio_file: voice.then(|| voice_file_saying(name, GREETING)),
        settings_dir: Some(dir),
        ..Seams::default()
    })
}

/// Le contenu du fichier des réglages de l'application ; aucun s'il n'existe pas.
pub(crate) fn settings_file(dir: &Path) -> Option<Vec<u8>> {
    match std::fs::read(dir.join(SETTINGS_FILE_NAME)) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => panic!("fichier des réglages illisible : {error}"),
    }
}

/// Les réglages du fichier de l'application, sans « déjà autorisé » : l'application l'y écrit d'elle-même à son lancement
/// (`accessibility_granted_before`, l'autorisation accessibilité du lanceur de tests étant accordée) ; ce n'est pas un
/// réglage et il vient après le fichier connu. Aucun fichier : `None`.
pub(crate) fn settings_content(dir: &Path) -> Option<Value> {
    settings_file(dir).map(|bytes| {
        let mut content: Value =
            serde_json::from_slice(&bytes).expect("fichier des réglages en JSON");
        content
            .as_object_mut()
            .expect("fichier des réglages : un objet")
            .remove("accessibility_granted_before");
        content
    })
}

/// Les réglages de `KNOWN_FILE`, tels que `settings_content` les rend.
pub(crate) fn known_settings() -> Option<Value> {
    Some(serde_json::from_slice(KNOWN_FILE).expect("fichier connu en JSON"))
}

/// Ouvre les Réglages par « Réglages… » du menu de l'icône et attend leur fenêtre.
pub(crate) fn open_settings(app: &App) {
    assert_eq!(app.choose(MENU_SETTINGS), "Réglages…");
    assert!(
        app.wait_for(SETTINGS, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Réglages »"
    );
    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || windows(app)
            .1
            .as_deref()
            == Some(SETTINGS)),
        "la fenêtre « Réglages » a le focus avant les frappes et les clics : {:?}",
        windows(app)
    );
}

/// Les identifiants des fenêtres de l'application, et celui de la fenêtre qui a le focus.
pub(crate) fn windows(app: &App) -> (Vec<Option<String>>, Option<String>) {
    let reply = pilot(&["fenetres", &app.pid().to_string()]);
    let ids = reply["fenetres"]
        .as_array()
        .expect("liste des fenêtres")
        .iter()
        .map(|window| window["identifiant"].as_str().map(str::to_owned))
        .collect();
    (ids, reply["fenetre_au_focus"].as_str().map(str::to_owned))
}

/// Le nombre de fenêtres « Réglages » de l'application.
fn settings_windows(app: &App) -> usize {
    windows(app)
        .0
        .iter()
        .filter(|id| id.as_deref() == Some(SETTINGS))
        .count()
}

/// L'identifiant de l'élément de l'application qui a le focus.
pub(crate) fn focused(app: &App) -> Option<String> {
    pilot(&["focus", &app.pid().to_string()])["identifiant"]
        .as_str()
        .map(str::to_owned)
}

/// Donne le focus à l'élément `id`, comme un clic dans un champ, et attend qu'il l'ait.
pub(crate) fn focus_on(app: &App, id: &str) {
    let reply = pilot(&["focaliser", &app.pid().to_string(), id]);
    assert_eq!(reply["fait"], true, "focus donné à {id} : {reply}");
    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || focused(app)
            .as_deref()
            == Some(id)),
        "{id} a le focus"
    );
}

/// Remplace le contenu du champ `id` par `text`.
fn set_text(app: &App, id: &str, text: &str) {
    let reply = pilot(&["ecrire-valeur", &app.pid().to_string(), id, text]);
    assert_eq!(reply["fait"], true, "texte posé dans {id} : {reply}");
    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || text_of(
            app, id
        ) == text),
        "{id} contient {text:?}"
    );
}

/// La valeur de l'élément `id`, lue par l'accessibilité.
pub(crate) fn value_of(app: &App, id: &str) -> Value {
    let element = app.element(id);
    assert_eq!(element["trouve"], true, "élément {id}");
    element["valeur"].clone()
}

/// Le texte de l'élément `id` (contenu d'un champ, texte montré par le contrôle « Raccourci »).
pub(crate) fn text_of(app: &App, id: &str) -> String {
    value_of(app, id).as_str().unwrap_or_default().to_owned()
}

/// Vrai si l'élément `id` montre `text` avant `limit`.
fn shows(app: &App, id: &str, text: &str, limit: Duration) -> bool {
    within(limit, || text_of(app, id) == text)
}

/// Vrai si un message est montré sous le contrôle « Raccourci » (zone cachée quand elle est vide).
fn shortcut_message_shown(app: &App) -> bool {
    let zone = app.element(SETTINGS_SHORTCUT_MESSAGE);
    zone["trouve"] == true && zone["valeur"].as_str().is_some_and(|text| !text.is_empty())
}

/// La valeur de chaque contrôle qui porte un réglage.
pub(crate) fn setting_values(app: &App) -> Vec<Value> {
    SETTING_CONTROLS
        .iter()
        .map(|id| value_of(app, id))
        .collect()
}

/// Vrai si la liste (menu) de l'élément `id` est ouverte.
fn list_open(app: &App, id: &str) -> bool {
    pilot(&["liste-ouverte", &app.pid().to_string(), id])["ouverte"] == true
}

/// Clic gauche simulé au centre de l'élément `id`.
pub(crate) fn click_on(app: &App, id: &str) {
    let element = app.element(id);
    assert_eq!(element["trouve"], true, "élément {id}");
    let frame = Frame::of(&element["cadre"]);
    pilot(&[
        "cliquer",
        &frame.center_x().to_string(),
        &frame.center_y().to_string(),
    ]);
}

/// Les frappes suivantes ne partent que si l'application d'essai est au premier plan.
pub(crate) fn keys_to(app: &App, simulator: &mut Simulator) {
    simulator.play(&[Line::expect_front(Some(app.pid()))]);
}

/// Les frappes suivantes ne partent que si l'application cible est au premier plan, après l'y avoir remise.
fn keys_to_target(simulator: &mut Simulator) {
    simulator.activate_target(0);
    simulator.play(&[Line::expect_front(None)]);
}

/// Pression puis relâchement de la touche `code`, sans modificateur.
pub(crate) fn key(code: u8) -> Vec<Line> {
    vec![line("presser", code, &[]), line("relacher", code, &[])]
}

pub(crate) const TAB: u8 = 48;
pub(crate) const SPACE: u8 = 49;

/// ⌘ gauche maintenu, la touche du caractère `character` pressée puis relâchée.
pub(crate) fn command(character: char) -> Vec<Line> {
    vec![
        line("presser", 55, &["cmd-left"]),
        Line::character("presser", character, &["cmd-left"]),
        Line::character("relacher", character, &["cmd-left"]),
        line("relacher", 55, &[]),
    ]
}

/// Ctrl+Maj+D.
fn control_shift_d() -> Vec<Line> {
    let both = ["control-left", "shift-left"];
    vec![
        line("presser", 59, &["control-left"]),
        line("presser", 56, &both),
        Line::character("presser", 'd', &both),
        Line::character("relacher", 'd', &both),
        line("relacher", 56, &["control-left"]),
        line("relacher", 59, &[]),
    ]
}

/// Le texte du presse-papiers (type `public.utf8-plain-text`) ; aucun s'il n'en a pas.
fn clipboard_text(simulator: &mut Simulator) -> Option<String> {
    simulator.clipboard().split('|').skip(1).find_map(|part| {
        let (kind, hex) = part.split_once('=')?;
        (kind == "public.utf8-plain-text").then(|| {
            let bytes: Vec<u8> = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("octet en hexadécimal"))
                .collect();
            String::from_utf8(bytes).expect("texte UTF-8")
        })
    })
}

/// Les Réglages ouverts et au premier plan, le contrôle « Raccourci » en attente d'un geste après un clic.
fn waiting_for_a_gesture(app: &App, simulator: &mut Simulator) {
    open_settings(app);
    keys_to(app, simulator);
    assert!(
        shows(app, SETTINGS_SHORTCUT, RIGHT_COMMAND, NOTHING_COMES),
        "raccourci de dictée « ⌘ droite »"
    );
    click_on(app, SETTINGS_SHORTCUT);
    assert!(
        shows(
            app,
            SETTINGS_SHORTCUT,
            WAITING,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "contrôle « Raccourci » en attente d'un geste"
    );
}

/// Attend que la dictée en cours s'arrête par le silence et que son texte soit écrit.
fn wait_stopped_by_silence(app: &App) {
    assert!(
        within(SILENCE_STOP, || app.element(STATUS_ICON)["description"]
            == "MALOREAN_VOX"),
        "dictée arrêtée par le silence, texte écrit"
    );
}

// @spec reglages.appliquer.libelles
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_settings_window_names_its_seven_controls() {
    let app = app("libelles", false);

    open_settings(&app);

    for (id, name) in NAMED_CONTROLS {
        let element = app.element(id);
        assert_eq!(element["trouve"], true, "contrôle {id}");
        assert!(
            element["titre"] == name || element["description"] == name,
            "{id} nommé « {name} » : {element}"
        );
    }
}

// @spec reglages.ouvrir-une-seule-fenetre.depuis-le-menu
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn choosing_settings_again_keeps_a_single_settings_window() {
    let app = app("une-fenetre", false);
    open_settings(&app);

    open_settings(&app);

    assert_eq!(settings_windows(&app), 1, "{:?}", windows(&app));
}

// @spec reglages.ouvrir-une-seule-fenetre.ramenee-au-premier-plan
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn settings_hidden_behind_another_application_come_back_in_front() {
    let app = app("premier-plan", false);
    let mut simulator = Simulator::start();
    open_settings(&app);
    simulator.activate_target(0);
    assert_ne!(frontmost().0, app.pid(), "l'application cible est devant");

    open_settings(&app);

    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || frontmost().0
            == app.pid()),
        "MALOREAN_VOX au premier plan"
    );
    let (ids, in_focus) = windows(&app);
    assert_eq!(
        in_focus.as_deref(),
        Some(SETTINGS),
        "Réglages devant : {ids:?}"
    );
    assert_eq!(settings_windows(&app), 1, "{ids:?}");
    simulator.finish();
}

// @spec reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn no_control_has_the_focus_at_opening_space_does_nothing_and_tab_reaches_the_shortcut() {
    let app = app("sans-focus", false);
    let mut simulator = Simulator::start();
    open_settings(&app);
    keys_to(&app, &mut simulator);

    let at_opening = focused(&app);
    let before = setting_values(&app);
    simulator.play(&key(SPACE));

    assert!(
        NAMED_CONTROLS
            .iter()
            .all(|(id, _)| at_opening.as_deref() != Some(*id)),
        "aucun contrôle n'a le focus à l'ouverture : {at_opening:?}"
    );
    assert!(
        !shows(&app, SETTINGS_SHORTCUT, WAITING, NOTHING_COMES),
        "Espace ne met pas le contrôle « Raccourci » en attente"
    );
    assert_eq!(setting_values(&app), before, "aucun réglage ne change");
    assert_eq!(settings_content(app.settings_dir()), known_settings());

    simulator.play(&key(TAB));

    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || focused(&app)
            .as_deref()
            == Some(SETTINGS_SHORTCUT)),
        "Tab donne le focus au contrôle « Raccourci » : focus {:?}, fenêtres {:?}",
        focused(&app),
        windows(&app)
    );
    simulator.finish();
}

// @spec reglages.ouvrir-une-seule-fenetre.cmd-w-ferme
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn command_w_closes_the_settings_which_reopen_alone_with_an_empty_try_field() {
    for with_text in [false, true] {
        let app = app("cmd-w-ferme", false);
        let mut simulator = Simulator::start();
        open_settings(&app);
        if with_text {
            set_text(&app, SETTINGS_TRY_DICTATION, "Bonjour.");
            focus_on(&app, SETTINGS_TRY_DICTATION);
        }
        let before = setting_values(&app);
        keys_to(&app, &mut simulator);

        simulator.play(&command('w'));

        assert!(
            app.wait_for(SETTINGS, false, SCREEN_TIMEOUT_MS),
            "Réglages fermés (texte dans le champ d'essai : {with_text})"
        );
        open_settings(&app);
        assert_eq!(settings_windows(&app), 1, "une seule fenêtre de Réglages");
        assert_eq!(
            text_of(&app, SETTINGS_TRY_DICTATION),
            "",
            "champ d'essai vide"
        );
        assert_eq!(setting_values(&app), before, "aucun réglage ne change");
        assert_eq!(settings_content(app.settings_dir()), known_settings());
        simulator.finish();
    }
}

// @spec raccourci.choisir.cmd-w-pendant-l-attente
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn command_w_while_waiting_becomes_the_shortcut_and_the_settings_stay_open() {
    let app = app("cmd-w-attente", false);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    simulator.play(&command('w'));

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            "⌘W",
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "le raccourci de dictée devient « ⌘W »"
    );
    assert!(!shortcut_message_shown(&app), "aucun message");
    assert!(
        !app.wait_for(SETTINGS, false, NOTHING_COMES.as_millis() as u64),
        "les Réglages restent ouverts"
    );
    simulator.finish();
}

// @spec raccourci.choisir.combinaison
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn control_shift_d_pressed_while_waiting_becomes_the_shortcut_and_starts_a_dictation_at_once() {
    let app = app("combinaison", true);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    simulator.play(&control_shift_d());

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            CONTROL_SHIFT_D,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "le raccourci de dictée devient « ⌃⇧D »"
    );
    keys_to_target(&mut simulator);
    simulator.play(&control_shift_d());
    assert!(
        app.wait_for(LISTENING_INDICATOR, true, LISTENING_TIMEOUT_MS),
        "Ctrl+Maj+D démarre une dictée tout de suite"
    );
    simulator.finish();
}

// @spec raccourci.choisir.pas-de-bascule-pendant-l-attente
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn right_command_tapped_while_waiting_starts_no_dictation() {
    let app = app("pas-de-bascule", true);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    simulator.play(&tap_right_command());

    assert!(
        !app.wait_for(LISTENING_PANEL, true, NOTHING_COMES.as_millis() as u64),
        "aucun panneau d'écoute"
    );
    simulator.finish();
}

// @spec raccourci.choisir.au-clavier
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn tab_then_space_begin_the_wait_and_control_shift_d_becomes_the_shortcut() {
    let app = app("au-clavier", false);
    let mut simulator = Simulator::start();
    open_settings(&app);
    keys_to(&app, &mut simulator);
    simulator.play(&key(TAB));
    assert!(
        within(Duration::from_millis(SCREEN_TIMEOUT_MS), || focused(&app)
            .as_deref()
            == Some(SETTINGS_SHORTCUT)),
        "focus sur le contrôle « Raccourci », atteint par Tab"
    );

    simulator.play(&key(SPACE));

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            WAITING,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "Espace met le contrôle en attente d'un geste"
    );
    assert_eq!(
        settings_content(app.settings_dir()),
        known_settings(),
        "Espace ne change pas le raccourci de dictée"
    );

    simulator.play(&control_shift_d());

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            CONTROL_SHIFT_D,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "le raccourci de dictée devient « ⌃⇧D »"
    );
    simulator.finish();
}

// @spec raccourci.annuler-l-attente.second-clic
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_second_click_ends_the_wait_and_right_command_starts_a_dictation() {
    let app = app("second-clic", true);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    click_on(&app, SETTINGS_SHORTCUT);

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            RIGHT_COMMAND,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "plus d'attente : le contrôle montre « ⌘ droite »"
    );
    start_listening(&app, &mut simulator);
    simulator.finish();
}

// @spec raccourci.annuler-l-attente.fermeture
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn closing_the_settings_ends_the_wait_and_they_reopen_at_rest() {
    let app = app("fermeture", true);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    let closed = pilot(&["fermer", &app.pid().to_string(), SETTINGS]);
    assert_eq!(closed["fait"], true, "bouton de fermeture : {closed}");
    assert!(
        app.wait_for(SETTINGS, false, SCREEN_TIMEOUT_MS),
        "Réglages fermés"
    );
    keys_to_target(&mut simulator);

    start_listening(&app, &mut simulator);
    open_settings(&app);
    assert_eq!(
        text_of(&app, SETTINGS_SHORTCUT),
        RIGHT_COMMAND,
        "pas d'attente"
    );
    simulator.finish();
}

// @spec raccourci.annuler-l-attente.perte-du-premier-plan
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn another_application_in_front_ends_the_wait_and_right_command_starts_a_dictation() {
    let app = app("perte-du-premier-plan", true);
    let mut simulator = Simulator::start();
    waiting_for_a_gesture(&app, &mut simulator);

    keys_to_target(&mut simulator);

    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            RIGHT_COMMAND,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "plus d'attente : le contrôle montre « ⌘ droite »"
    );
    start_listening(&app, &mut simulator);
    assert_eq!(
        settings_content(app.settings_dir()),
        known_settings(),
        "le raccourci de dictée reste « ⌘ droite »"
    );
    simulator.finish();
}

// @spec reglages.lire-un-fichier-illisible.trop-gros
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_two_megabyte_file_is_set_aside_and_the_icon_appears_within_two_seconds() {
    let dir = fresh_settings_dir("trop-gros");
    let mut content = br#"{"beeps": true}"#.to_vec();
    content.resize(TWO_MEGABYTES, b' ');
    std::fs::write(dir.join(SETTINGS_FILE_NAME), &content).expect("fichier de 2 Mo écrit");

    let app = App::launch(Seams {
        settings_dir: Some(dir.clone()),
        ..Seams::default()
    });

    assert!(
        app.icon_after() <= ICON_LIMIT,
        "icône en {:?} après le lancement",
        app.icon_after()
    );
    let entries: Vec<String> = std::fs::read_dir(&dir)
        .expect("dossier des réglages lisible")
        .map(|entry| {
            entry
                .expect("entrée du dossier")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    // L'application écrit ensuite d'elle-même, dans un nouveau `settings.json`, « déjà autorisé » (l'autorisation
    // accessibilité du lanceur de tests est accordée) avec tous les réglages, aux valeurs par défaut. Le fichier mis de
    // côté, lui, n'est jamais réécrit.
    let (aside, rest): (Vec<_>, Vec<_>) = entries
        .iter()
        .partition(|name| name.starts_with("reglages.illisible-"));
    assert_eq!(aside.len(), 1, "un seul fichier mis de côté : {entries:?}");
    assert!(
        rest.iter().all(|name| name.as_str() == SETTINGS_FILE_NAME),
        "rien d'autre que le nouveau fichier des réglages : {entries:?}"
    );
    if !rest.is_empty() {
        assert_eq!(
            serde_json::from_slice::<Value>(
                &std::fs::read(dir.join(SETTINGS_FILE_NAME)).expect("nouveau fichier lisible")
            )
            .expect("nouveau fichier en JSON"),
            serde_json::json!({"accessibility_granted_before": true, "beeps": false}),
            "« déjà autorisé » et les valeurs par défaut (bips désactivés), non ceux du fichier mis de côté"
        );
    }
    let entries = aside;
    assert_eq!(
        std::fs::read(dir.join(entries[0])).expect("fichier mis de côté lisible"),
        content,
        "mis de côté tel quel"
    );
    open_settings(&app);
    assert_eq!(
        value_of(&app, SETTINGS_BEEPS),
        0.0,
        "bips désactivés par défaut"
    );
    assert_eq!(text_of(&app, SETTINGS_SHORTCUT), RIGHT_COMMAND);
}

// @spec reglages.recevoir-la-dictee.champ-de-texte
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_dictation_writes_in_the_try_field_of_the_settings_in_front() {
    let app = app("champ-de-texte", true);
    let mut simulator = Simulator::start();
    open_settings(&app);
    focus_on(&app, SETTINGS_TRY_DICTATION);
    keys_to(&app, &mut simulator);
    start_listening(&app, &mut simulator);
    wait_spoken(&app);

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "dictée arrêtée"
    );
    wait_written(&app);
    assert_eq!(text_of(&app, SETTINGS_TRY_DICTATION), GREETING_WRITTEN);
    simulator.finish();
}

// @spec reglages.recevoir-la-dictee.aucun-reglage-change
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_dictation_typed_on_a_control_that_is_no_text_field_changes_no_setting() {
    for control in [
        SETTINGS_BEEPS,
        SETTINGS_LAUNCH_AT_LOGIN,
        SETTINGS_RESTORE_SHORTCUT,
        SETTINGS_LANGUAGE,
        SETTINGS_MICROPHONE,
    ] {
        let app = app("aucun-reglage-change", true);
        let mut simulator = Simulator::start();
        open_settings(&app);
        focus_on(&app, control);
        let before = setting_values(&app);
        assert_eq!(value_of(&app, SETTINGS_BEEPS), 0.0, "bips décochés");
        assert_eq!(
            value_of(&app, SETTINGS_LAUNCH_AT_LOGIN),
            0.0,
            "lancement décoché"
        );
        keys_to(&app, &mut simulator);
        start_listening(&app, &mut simulator);
        wait_spoken(&app);

        simulator.play(&tap_right_command());

        assert!(
            app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
            "dictée arrêtée ({control})"
        );
        wait_written(&app);
        assert_eq!(
            setting_values(&app),
            before,
            "aucun réglage ne change ({control})"
        );
        for list in [SETTINGS_LANGUAGE, SETTINGS_MICROPHONE] {
            assert!(!list_open(&app, list), "liste {list} fermée ({control})");
        }
        assert_eq!(
            windows(&app).0,
            [Some(SETTINGS.to_owned())],
            "aucune autre fenêtre, pas d'accueil ({control})"
        );
        assert_eq!(
            settings_content(app.settings_dir()),
            known_settings(),
            "fichier des réglages inchangé ({control})"
        );
        simulator.finish();
    }
}

// @spec reglages.recevoir-la-dictee.controle-raccourci-en-attente
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_dictation_typed_while_the_shortcut_control_waits_is_no_gesture() {
    let app = app("controle-en-attente", true);
    let mut simulator = Simulator::start();
    open_settings(&app);
    keys_to(&app, &mut simulator);
    start_listening(&app, &mut simulator);
    click_on(&app, SETTINGS_SHORTCUT);
    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            WAITING,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "contrôle « Raccourci » en attente d'un geste"
    );

    wait_spoken(&app);
    wait_stopped_by_silence(&app);

    assert_eq!(
        text_of(&app, SETTINGS_SHORTCUT),
        WAITING,
        "toujours en attente"
    );
    assert!(!shortcut_message_shown(&app), "aucun message");
    assert_eq!(
        settings_content(app.settings_dir()),
        known_settings(),
        "le raccourci de dictée reste « ⌘ droite »"
    );
    click_on(&app, SETTINGS_SHORTCUT);
    assert!(
        shows(
            &app,
            SETTINGS_SHORTCUT,
            RIGHT_COMMAND,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "attente finie : « ⌘ droite »"
    );
    simulator.finish();
}

/// Un geste d'édition dans le champ d'essai et ce qu'il doit donner.
struct EditingCase {
    keys: &'static [char],
    field: &'static str,
    clipboard: &'static str,
    /// Le texte sélectionné attendu après les gestes, si le critère le dit.
    selected: Option<&'static str>,
    /// La place attendue du curseur (début de la sélection, longueur nulle), si le critère le dit.
    cursor: Option<i64>,
}

/// Les Réglages au premier plan, le presse-papiers « Salut », le champ d'essai qui contient `text` et a le focus.
fn editing_in_try_field(name: &str, text: &str) -> (App, Simulator) {
    let app = app(name, false);
    let mut simulator = Simulator::start();
    simulator.set_clipboard_text("Salut");
    open_settings(&app);
    if !text.is_empty() {
        set_text(&app, SETTINGS_TRY_DICTATION, text);
    }
    focus_on(&app, SETTINGS_TRY_DICTATION);
    keys_to(&app, &mut simulator);
    (app, simulator)
}

/// Le texte sélectionné du champ d'essai et le début et la longueur de la sélection.
fn try_field_selection(app: &App) -> (Option<String>, Option<i64>, Option<i64>) {
    let reply = pilot(&["selection", &app.pid().to_string(), SETTINGS_TRY_DICTATION]);
    (
        reply["texte_selectionne"].as_str().map(str::to_owned),
        reply["debut"].as_i64(),
        reply["longueur"].as_i64(),
    )
}

/// Les quatre cas du critère : ⌘A puis ⌘C ; ⌘A puis ⌘X ; ⌘A puis ⌘V ; ⌘A puis ⌘X puis ⌘Z.
fn editing_cases() -> [EditingCase; 4] {
    [
        EditingCase {
            keys: &['a', 'c'],
            field: "Bonjour le monde",
            clipboard: "Bonjour le monde",
            selected: Some("Bonjour le monde"),
            cursor: None,
        },
        EditingCase {
            keys: &['a', 'x'],
            field: "",
            clipboard: "Bonjour le monde",
            selected: None,
            cursor: None,
        },
        EditingCase {
            keys: &['a', 'v'],
            field: "Salut",
            clipboard: "Salut",
            selected: None,
            cursor: Some(5),
        },
        EditingCase {
            keys: &['a', 'x', 'z'],
            field: "Bonjour le monde",
            clipboard: "Bonjour le monde",
            selected: None,
            cursor: None,
        },
    ]
}

/// Joue un cas dans le champ d'essai qui contient « Bonjour le monde », puis vérifie ce qu'il doit donner.
fn check_editing_case(case: &EditingCase) {
    let (app, mut simulator) = editing_in_try_field("raccourcis-d-edition", "Bonjour le monde");
    let before = setting_values(&app);

    for character in case.keys {
        simulator.play(&command(*character));
        assert_eq!(
            focused(&app).as_deref(),
            Some(SETTINGS_TRY_DICTATION),
            "le champ garde le focus après ⌘{character}"
        );
    }

    let gestures: String = case.keys.iter().collect();
    assert!(
        shows(
            &app,
            SETTINGS_TRY_DICTATION,
            case.field,
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "⌘{gestures} : champ {:?}, lu {:?}",
        case.field,
        text_of(&app, SETTINGS_TRY_DICTATION)
    );
    assert_eq!(
        clipboard_text(&mut simulator).as_deref(),
        Some(case.clipboard),
        "⌘{gestures} : presse-papiers"
    );
    let (selected, start, length) = try_field_selection(&app);
    if let Some(expected) = case.selected {
        assert_eq!(
            selected.as_deref(),
            Some(expected),
            "⌘{gestures} : sélection"
        );
    }
    if let Some(expected) = case.cursor {
        assert_eq!(
            (start, length),
            (Some(expected), Some(0)),
            "⌘{gestures} : curseur"
        );
    }
    assert_eq!(
        setting_values(&app),
        before,
        "⌘{gestures} : aucun réglage ne change"
    );
    assert_eq!(
        settings_content(app.settings_dir()),
        known_settings(),
        "⌘{gestures} : fichier des réglages inchangé"
    );
    simulator.finish();
}

// @spec reglages.recevoir-la-dictee.raccourcis-d-edition
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_editing_shortcuts_work_in_the_try_field_as_in_any_field_of_macos() {
    for case in editing_cases() {
        check_editing_case(&case);
    }
}

// @spec reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn in_the_empty_try_field_select_all_cut_and_copy_change_nothing_then_paste_writes() {
    let (app, mut simulator) = editing_in_try_field("raccourcis-d-edition-vide", "");

    for character in ['a', 'x', 'c'] {
        simulator.play(&command(character));
        assert_eq!(
            focused(&app).as_deref(),
            Some(SETTINGS_TRY_DICTATION),
            "le champ garde le focus après ⌘{character}"
        );
    }

    assert_eq!(
        text_of(&app, SETTINGS_TRY_DICTATION),
        "",
        "champ toujours vide"
    );
    assert_eq!(
        clipboard_text(&mut simulator).as_deref(),
        Some("Salut"),
        "presse-papiers toujours « Salut »"
    );

    simulator.play(&command('v'));

    assert!(
        shows(
            &app,
            SETTINGS_TRY_DICTATION,
            "Salut",
            Duration::from_millis(SCREEN_TIMEOUT_MS)
        ),
        "⌘V écrit « Salut »"
    );
    assert_eq!(
        focused(&app).as_deref(),
        Some(SETTINGS_TRY_DICTATION),
        "le champ garde le focus après ⌘V"
    );
    simulator.finish();
}
