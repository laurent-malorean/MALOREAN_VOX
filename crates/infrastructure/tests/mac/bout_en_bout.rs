//! Niveau 4 : l'application d'essai construite (`scripts/construire-app.sh --essais`), pilotée de bout en bout comme
//! un utilisateur : tapotement simulé du raccourci de dictée dans l'application cible, menu de l'icône, clic simulé ;
//! ce qu'elle montre est lu par l'accessibilité et le serveur de fenêtres (`vox-pilote`). Le moteur de dictée écoute
//! un fichier audio produit par `say`, jamais le micro ni la voix d'une personne.
//!
//! Exigent les autorisations accessibilité et micro du lanceur de tests (`scripts/ci.sh --fonction`) : marqués non
//! exécutés hors de lui, jamais réussis en silence. Ce qui est écrit est lu dans le relevé de l'application cible, une
//! fois l'écriture finie (icône de la barre des menus revenue au repos).

use crate::destination::assert_strict_beginning;
use crate::ecriture::long_text;
use crate::moteur::{
    COUNTING, SPEECH, changed, open_files, snapshot, voice_file, voice_file_saying,
};
use crate::pilote::{
    App, FIXED_TEXT_ENGINE, Frame, LISTENING_INDICATOR, LISTENING_PANEL, LISTENING_TIMEOUT_MS,
    MESSAGE, MIC_LEVEL, SCREEN_TIMEOUT_MS, STATUS_ICON, Seams, essais_app, fresh_settings_dir,
    frontmost, main_screen, pilot, window_levels,
};
use crate::support::{Line, Simulator, TypingObserver, record_measure};
use crate::tap;
use application::ports::Clock;
use infrastructure::system_clock::SystemClock;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Rôle d'accessibilité du champ de texte de l'application cible.
const TARGET_FIELD: &str = "AXTextArea";
/// Niveau de fenêtre flottant du serveur de fenêtres (`kCGFloatingWindowLevel`).
const FLOATING_LEVEL: i64 = 3;
/// Ce que dit le fichier audio des tests qui écrivent, et ce que le vrai moteur en reconnaît : « Bonjour », sans point
/// (mesuré avec `vox-moteur` sur `say` : un énoncé d'un mot, dit avec ou sans point, n'est jamais reconnu avec un
/// point ; le texte fixé « Bonjour. » des critères est celui du faux moteur des niveaux 1 et 2).
pub(crate) const GREETING: &str = "Bonjour";
/// Ce que l'écriture met dans le champ pour `GREETING` : le texte reconnu, puis l'espace finale.
pub(crate) const GREETING_WRITTEN: &str = "Bonjour ";
/// Attente maximale de la parole du fichier audio entendue en entier.
const SPOKEN_TIMEOUT: Duration = Duration::from_secs(30);
/// Attente maximale de la fin de l'écriture (délai de l'écriture du cas d'usage).
const WRITTEN_TIMEOUT: Duration = Duration::from_secs(30);
/// Délai de la fin de l'écoute (règle `dictee.arret-attend-la-transcription`) et marge de mesure : le tapotement est
/// simulé par un autre programme et l'écran lu par interrogation de l'accessibilité, deux sources de retard qui ne sont
/// pas celui de l'application (la marge ne desserre pas la règle, qui porte sur l'ordre d'arrêt).
const FINISHING_LIMIT: Duration = Duration::from_secs(2);
const MEASURE_MARGIN: Duration = Duration::from_secs(1);
/// Description de l'icône de la barre des menus au repos.
const ICON_AT_REST: &str = "MALOREAN_VOX";
/// Le message de l'écriture interrompue, en français (langue de l'application d'essai).
const WRITE_INTERRUPTED: &str = "Écriture interrompue : l'application a changé.";
/// Après le message d'une écriture interrompue, attente avant de relever A et B, puis durée suivie après le retour de A
/// (`dictee.ecrire-vers-la-destination.pas-de-reprise`).
const AFTER_MESSAGE: Duration = Duration::from_secs(1);
const AFTER_RETURN: Duration = Duration::from_secs(2);

pub(crate) fn tap_right_command() -> Vec<Line> {
    tap(54, "cmd-right")
}

/// L'application d'essai sur le fichier audio de `say`.
fn app_on_voice(name: &str) -> App {
    App::launch(Seams {
        audio_file: Some(voice_file(name)),
        engine: None,
        ..Seams::default()
    })
}

/// L'application d'essai sur le fichier audio `file`.
pub(crate) fn app_on_file(file: PathBuf) -> App {
    App::launch(Seams {
        audio_file: Some(file),
        engine: None,
        ..Seams::default()
    })
}

/// Attend que le fichier audio ait été entendu en entier : le niveau du micro monte au-dessus de 0, puis y revient.
pub(crate) fn wait_spoken(app: &App) {
    let clock = SystemClock::new();
    let started = clock.now();
    let mut heard = false;
    loop {
        assert!(
            clock.now().since(started) < SPOKEN_TIMEOUT,
            "parole entendue, puis silence (entendue : {heard})"
        );
        let level = app.element(MIC_LEVEL)["valeur"]
            .as_f64()
            .expect("valeur du niveau du micro");
        if level > 0.0 {
            heard = true;
        } else if heard {
            return;
        }
    }
}

/// Attend la fin de l'écriture : l'icône de la barre des menus revient au repos.
pub(crate) fn wait_written(app: &App) {
    let clock = SystemClock::new();
    let started = clock.now();
    loop {
        if app.element(STATUS_ICON)["description"] == ICON_AT_REST {
            return;
        }
        assert!(
            clock.now().since(started) < WRITTEN_TIMEOUT,
            "écriture finie : icône au repos"
        );
    }
}

/// Le processus du moteur de dictée lancé par l'application `app`.
fn engine_pid(app: &App) -> u32 {
    let output = Command::new("pgrep")
        .args(["-P", &app.pid().to_string(), "-x", "vox-moteur"])
        .output()
        .expect("pgrep lancé");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .and_then(|pid| pid.trim().parse().ok())
        .expect("programme du moteur de dictée en cours")
}

/// Tapote le raccourci de dictée dans l'application cible et attend le voyant d'écoute ; rend la durée mesurée, du
/// tapotement simulé au voyant lu par l'accessibilité.
pub(crate) fn start_listening(app: &App, simulator: &mut Simulator) -> Duration {
    let clock = SystemClock::new();
    let tapped = clock.now();
    simulator.play(&tap_right_command());
    assert!(
        app.wait_for(LISTENING_INDICATOR, true, LISTENING_TIMEOUT_MS),
        "voyant d'écoute dans la fenêtre « Panneau d'écoute »"
    );
    clock.now().since(tapped)
}

/// Relevé non bloquant du critère de succès (début de l'écoute moins de 500 ms après le tapotement), gardé dans
/// `tmp/mesures/` du projet. Majorant : il compte aussi le lancement du pilote.
fn record_start_measure(measure: Duration) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/mesures");
    std::fs::create_dir_all(&dir).expect("dossier des mesures");
    let line = format!(
        "{} ms du tapotement au voyant d'écoute\n",
        measure.as_millis()
    );
    std::fs::write(dir.join("debut-de-l-ecoute.txt"), line).expect("mesure écrite");
}

// @spec dictee.demarrer.raccourci
// @spec raccourci.partout.autre-application
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_tap_of_right_command_in_another_application_shows_the_listening_panel() {
    let app = app_on_voice("raccourci");
    let mut simulator = Simulator::start();
    let (target, _) = frontmost();

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(LISTENING_PANEL, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Panneau d'écoute » visible"
    );
    assert_eq!(
        frontmost().0,
        target,
        "l'application cible reste au premier plan"
    );
    simulator.finish();
}

// @spec dictee.demarrer.menu
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn choosing_start_in_the_icon_menu_shows_the_listening_panel() {
    let app = app_on_voice("menu");
    let simulator = Simulator::start();

    let (_, label) = app.menu(true);

    assert_eq!(label, "Démarrer la dictée");
    assert!(
        app.wait_for(LISTENING_PANEL, true, SCREEN_TIMEOUT_MS),
        "fenêtre « Panneau d'écoute » visible"
    );
    simulator.finish();
}

// @spec dictee.montrer-l-ecoute.voyant-reel
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_listening_indicator_is_in_the_panel_once_listening_starts() {
    let app = app_on_voice("voyant");
    let mut simulator = Simulator::start();

    let measure = start_listening(&app, &mut simulator);

    let indicator = app.element(LISTENING_INDICATOR);
    let indicator_frame = Frame::of(&indicator["cadre"]);
    assert!(
        indicator_frame.inside(app.panel_frame()),
        "voyant dans la fenêtre « Panneau d'écoute »"
    );
    record_start_measure(measure);
    simulator.finish();
}

// @spec dictee.montrer-l-ecoute.focus-garde
// @rule panneau-d-ecoute.sans-focus
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_target_application_keeps_the_focus_and_its_field_when_dictation_starts() {
    let app = app_on_voice("focus");
    let mut simulator = Simulator::start();
    let before = frontmost();
    assert_eq!(before.1, TARGET_FIELD, "curseur dans le champ de la cible");

    start_listening(&app, &mut simulator);

    assert_eq!(
        frontmost(),
        before,
        "même application au premier plan, même champ"
    );
    simulator.finish();
}

// @spec dictee.montrer-l-ecoute.niveau-reel
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_microphone_level_rises_while_speaking_and_no_element_shows_the_text() {
    const SPEECH_MS: u64 = 3_000;
    let app = app_on_voice("niveau");
    let mut simulator = Simulator::start();
    start_listening(&app, &mut simulator);

    let clock = SystemClock::new();
    let started = clock.now();
    let mut levels = Vec::new();
    while clock.now().as_millis() - started.as_millis() < SPEECH_MS {
        let level = app.element(MIC_LEVEL);
        levels.push(level["valeur"].as_f64().expect("valeur du niveau du micro"));
    }

    assert!(
        levels.iter().any(|level| *level > 0.0),
        "un niveau au-dessus de 0 pendant la parole : {levels:?}"
    );
    let shown = app.texts(LISTENING_PANEL).join(" ").to_lowercase();
    for word in SPEECH
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 5)
    {
        assert!(
            !shown.contains(&word.to_lowercase()),
            "« {word} » montré dans le panneau d'écoute : {shown}"
        );
    }
    simulator.finish();
}

// @spec dictee.montrer-l-ecoute.position
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_panel_floats_above_a_full_screen_target_centered_in_the_lower_half_of_the_main_screen() {
    let app = app_on_voice("position");
    let mut simulator = Simulator::start_with(&["--plein-ecran"]);
    let (target, _) = frontmost();
    let full = pilot(&["attendre-plein-ecran", &target.to_string(), "10000"]);
    assert_eq!(full["atteint"], true, "application cible en plein écran");

    simulator.play(&tap_right_command());
    assert!(
        app.wait_for(LISTENING_PANEL, true, SCREEN_TIMEOUT_MS),
        "panneau visible"
    );

    let panel = app.panel_frame();
    let screen = main_screen();
    let panel_level = window_levels(app.pid())
        .into_iter()
        .find(|(_, frame)| (frame.x - panel.x).abs() <= 1.0 && (frame.y - panel.y).abs() <= 1.0)
        .map(|(level, _)| level)
        .expect("fenêtre du panneau d'écoute chez le serveur de fenêtres");
    // La fenêtre de l'application cible est la plus grande de ses fenêtres : en plein écran, macOS en ajoute d'autres,
    // petites, à des niveaux plus hauts (barre de titre qui redescend, niveau 26) qui ne montrent pas le texte.
    let target_windows = window_levels(target);
    let target_level = target_windows
        .iter()
        .max_by(|(_, a), (_, b)| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .map(|(level, _)| *level)
        .expect("fenêtre de l'application cible");
    assert_eq!(panel_level, FLOATING_LEVEL, "niveau flottant");
    assert!(
        panel_level > target_level,
        "{panel_level} au-dessus de {target_level} ({target_windows:?})"
    );
    assert!(
        (panel.center_x() - screen.center_x()).abs() <= 1.0,
        "centré sur l'écran principal : {panel:?} sur {screen:?}"
    );
    assert!(
        panel.y >= screen.center_y() && panel.inside(screen),
        "dans la moitié basse de l'écran principal : {panel:?} sur {screen:?}"
    );
    simulator.finish();
}

// @spec dictee.montrer-l-ecoute.clic-sans-focus
// @rule panneau-d-ecoute.sans-focus
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_click_on_the_panel_keeps_the_target_in_front_and_the_dictation_listening() {
    const AFTER_CLICK_MS: u64 = 500;
    let app = app_on_voice("clic");
    let mut simulator = Simulator::start();
    let before = frontmost();
    start_listening(&app, &mut simulator);
    let panel = app.panel_frame();

    pilot(&[
        "cliquer",
        &panel.center_x().to_string(),
        &panel.center_y().to_string(),
    ]);

    assert!(
        !app.wait_for(LISTENING_PANEL, false, AFTER_CLICK_MS),
        "le panneau d'écoute reste visible après le clic"
    );
    assert_eq!(
        frontmost(),
        before,
        "même application au premier plan, même champ"
    );
    assert_eq!(
        app.element(LISTENING_INDICATOR)["trouve"],
        true,
        "la dictée reste en écoute"
    );
    simulator.finish();
}

// @spec dictee.echec-de-preparation.message-entier
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_preparation_failure_message_is_whole_inside_the_panel_and_the_screen() {
    let app = App::launch(Seams {
        audio_file: None,
        engine: Some("vox-moteur-echec"),
        ..Seams::default()
    });
    let mut simulator = Simulator::start();

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(MESSAGE, true, SCREEN_TIMEOUT_MS),
        "message montré"
    );
    let message = app.element(MESSAGE);
    let panel = app.panel_frame();
    assert_eq!(
        message["valeur"],
        "Impossible de préparer la langue : vérifiez la connexion."
    );
    let frame = Frame::of(&message["cadre"]);
    assert!(
        frame.inside(panel),
        "message dans la fenêtre : {frame:?} dans {panel:?}"
    );
    assert!(
        panel.inside(main_screen()),
        "fenêtre dans l'écran : {panel:?}"
    );
    simulator.finish();
}

/// Annonce VoiceOver d'un message (plan d'interface, « Annonce VoiceOver ») : le panneau ne prend jamais le focus, le
/// message est donc annoncé, et c'est la première annonce de la dictée (aucune au démarrage).
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_message_is_the_first_announcement_of_the_dictation() {
    let app = App::launch(Seams {
        audio_file: None,
        engine: Some("vox-moteur-echec"),
        ..Seams::default()
    });
    let mut simulator = Simulator::start();
    let watch = app.listen_for_announcement(SCREEN_TIMEOUT_MS);

    simulator.play(&tap_right_command());

    assert_eq!(
        watch.first().as_deref(),
        Some("Impossible de préparer la langue : vérifiez la connexion.")
    );
    simulator.finish();
}

// @spec dictee.montrer-l-etat-dans-l-icone.en-cours
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn while_listening_the_icon_says_dictation_in_progress_and_the_menu_offers_stop() {
    let app = app_on_voice("icone-en-cours");
    let mut simulator = Simulator::start();
    start_listening(&app, &mut simulator);

    let (description, label) = app.menu(false);

    assert_eq!(description, "MALOREAN_VOX — dictée en cours");
    assert_eq!(label, "Arrêter la dictée");
    simulator.finish();
}

// @spec dictee.arreter.raccourci
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_second_tap_writes_the_fixed_text_and_hides_the_listening_panel() {
    let app = app_on_file(voice_file_saying("arret", GREETING));
    let mut simulator = Simulator::with_target("texte");
    start_listening(&app, &mut simulator);
    wait_spoken(&app);

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "fenêtre « Panneau d'écoute » disparue"
    );
    wait_written(&app);
    assert_eq!(
        simulator.report().texte,
        GREETING_WRITTEN,
        "« Bonjour » est écrit"
    );
    simulator.finish();
}

// @spec dictee.finir-la-transcription.dernier-mot-ecrit
// @rule dictee.arret-attend-la-transcription
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_last_spoken_word_is_written_within_2_s_of_the_tap() {
    let app = app_on_file(voice_file_saying("dernier-mot", COUNTING));
    let mut simulator = Simulator::with_target("texte");
    start_listening(&app, &mut simulator);
    wait_spoken(&app);
    let clock = SystemClock::new();

    let tapped = clock.now();
    simulator.play(&tap_right_command());
    wait_written(&app);
    let written_after = clock.now().since(tapped);

    let written = simulator.report().texte;
    simulator.finish();
    // Le vrai moteur écrit les nombres en chiffres (mesuré : « 2, 3, 4, 5,6 7,8 9, 10, 11 12. ») : le dernier mot dit,
    // « douze », est écrit « 12 ».
    assert!(
        written.contains("douze") || written.trim_end_matches(['.', ' ']).ends_with("12"),
        "le dernier mot dit est écrit : {written:?}"
    );
    assert!(
        written_after <= FINISHING_LIMIT + MEASURE_MARGIN,
        "écrit {written_after:?} après le tapotement"
    );
}

// @spec dictee.ecrire.autre-application
// @rule ecriture.vers-le-champ-actif-a-l-arret
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_text_is_written_in_the_target_in_front_at_the_stop_and_never_in_the_first_one() {
    let app = app_on_file(voice_file_saying("autre-application", GREETING));
    let mut simulator = Simulator::with_target("texte");
    start_listening(&app, &mut simulator);
    wait_spoken(&app);
    let second = simulator.open_reported_target("texte", "Cible-B");

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "dictée arrêtée"
    );
    wait_written(&app);
    let in_second = simulator.report_of(second);
    simulator.activate_target(0);
    let in_first = simulator.report();
    simulator.finish();
    assert_eq!(
        in_second.texte, GREETING_WRITTEN,
        "écrit dans l'application cible B"
    );
    assert_eq!(in_first.recues, "", "l'application cible A ne reçoit rien");
    assert_eq!(in_first.texte, "");
}

// @spec dictee.ecrire.rien-garde
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_dictation_written_end_to_end_keeps_no_file_and_its_engine_opens_no_connection() {
    let file = voice_file_saying("rien-garde", GREETING);
    let settings_dir = fresh_settings_dir("rien-garde");
    // « Déjà autorisé » est déjà enregistré : l'application n'écrit rien d'elle-même à son lancement, et tout fichier
    // nouveau du dossier est le fait de la dictée.
    std::fs::write(
        settings_dir.join(infrastructure::settings_file::SETTINGS_FILE_NAME),
        br#"{"accessibility_granted_before": true}"#,
    )
    .expect("fichier des réglages écrit");
    let watched = [
        (
            "dossier des réglages de l'application",
            settings_dir.clone(),
        ),
        ("dossier de l'application installée", essais_app()),
        ("dossier temporaire de l'utilisateur", std::env::temp_dir()),
    ];
    let before: Vec<_> = watched.iter().map(|(_, dir)| snapshot(dir)).collect();
    let app = App::launch(Seams {
        audio_file: Some(file),
        settings_dir: Some(settings_dir),
        ..Seams::default()
    });
    let mut simulator = Simulator::with_target("texte");
    start_listening(&app, &mut simulator);
    let engine = engine_pid(&app);
    let during_listening = open_files(engine);
    wait_spoken(&app);
    let before_stop = open_files(engine);

    simulator.play(&tap_right_command());
    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "dictée arrêtée"
    );
    wait_written(&app);
    let report = simulator.report();
    let after: Vec<_> = watched.iter().map(|(_, dir)| snapshot(dir)).collect();
    simulator.finish();

    assert_eq!(report.texte, GREETING_WRITTEN, "le texte est écrit");
    for (moment, (connections, _)) in [
        ("pendant l'écoute", during_listening),
        ("juste avant l'arrêt", before_stop),
    ] {
        assert!(connections.is_empty(), "{moment} : réseau {connections:?}");
    }
    for (((name, _), before), after) in watched.iter().zip(&before).zip(&after) {
        assert_eq!(changed(before, after), Vec::<PathBuf>::new(), "{name}");
    }
}

// @spec dictee.montrer-l-etat-dans-l-icone.retour-au-repos
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn after_the_dictation_ends_the_icon_is_back_at_rest_and_the_menu_offers_start() {
    let app = app_on_voice("retour-au-repos");
    let mut simulator = Simulator::start();
    start_listening(&app, &mut simulator);
    simulator.play(&tap_right_command());
    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "dictée arrêtée"
    );

    let (description, label) = app.menu(false);

    assert_eq!(description, "MALOREAN_VOX");
    assert_eq!(label, "Démarrer la dictée");
    simulator.finish();
}

// @spec raccourci.partout.arret-depuis-une-autre-application
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn a_tap_in_a_second_target_stops_the_dictation_started_in_the_first() {
    let app = app_on_voice("deux-cibles");
    let mut simulator = Simulator::start();
    let (first, _) = frontmost();
    simulator.play(&tap_right_command());
    assert!(
        app.wait_for(LISTENING_PANEL, true, SCREEN_TIMEOUT_MS),
        "dictée démarrée dans A"
    );
    simulator.play(&[Line::open_target(&["--titre", "Cible B"])]);
    let (second, _) = frontmost();
    assert_ne!(second, first, "l'application cible B est au premier plan");

    simulator.play(&tap_right_command());

    assert!(
        app.wait_for(LISTENING_PANEL, false, SCREEN_TIMEOUT_MS),
        "fenêtre « Panneau d'écoute » disparue"
    );
    assert_eq!(
        frontmost().0,
        second,
        "l'application cible B reste au premier plan"
    );
    simulator.finish();
}

/// L'application d'essai dont le moteur d'essai fixe `text` (aucune voix, aucun micro).
fn app_fixing(text: &str) -> App {
    App::launch(Seams {
        engine: Some(FIXED_TEXT_ENGINE),
        fixed_text: Some(text.to_owned()),
        ..Seams::default()
    })
}

/// Démarre une dictée dans l'application cible au premier plan, l'arrête par le raccourci de dictée simulé, puis
/// laisse `during` agir dès que la frappe a commencé ; rend l'observateur de la frappe, toujours à l'écoute.
fn dictation_written_while(
    app: &App,
    simulator: &mut Simulator,
    during: impl FnOnce(&mut Simulator),
) -> TypingObserver {
    start_listening(app, simulator);
    let observer = TypingObserver::start();
    simulator.play(&tap_right_command());
    observer.wait_typing();
    during(simulator);
    observer
}

/// L'application cible A au premier plan, avec son relevé, et l'application cible B ouverte, avec le sien.
fn targets_a_and_b() -> (Simulator, PathBuf) {
    let mut simulator = Simulator::with_target("texte");
    let b = simulator.open_reported_target("texte", "B");
    simulator.activate_target(0);
    (simulator, b)
}

// @spec dictee.ecrire-vers-la-destination.changement-d-application
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn another_application_in_front_during_the_writing_stops_it_with_the_interrupted_writing_message() {
    let text = long_text();
    let written = format!("{text} ");
    let app = app_fixing(&text);
    let (mut simulator, b) = targets_a_and_b();

    let _observer = dictation_written_while(&app, &mut simulator, |simulator| {
        simulator.activate_target(1);
    });

    assert!(
        app.wait_for(MESSAGE, true, SCREEN_TIMEOUT_MS),
        "message montré"
    );
    let message = app.element(MESSAGE)["valeur"].clone();
    wait_written(&app);
    let in_b = simulator.report_of(b);
    simulator.activate_target(0);
    let in_a = simulator.report();
    simulator.finish();
    record_measure(
        "frappe-sure-quantites.txt",
        &format!(
            "quantité reçue par B (changement d'application, bout en bout) : {} caractères ; A : {} caractères",
            in_b.recues.chars().count(),
            in_a.texte.chars().count()
        ),
    );
    assert_eq!(message, WRITE_INTERRUPTED);
    assert_strict_beginning(&in_a.texte, &written, "A");
    assert_strict_beginning(
        &format!("{}{}", in_a.texte, in_b.texte),
        &written,
        "A puis B",
    );
}

// @spec dictee.ecrire-vers-la-destination.pas-de-reprise
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn an_interrupted_writing_never_resumes_when_its_destination_comes_back_in_front() {
    let text = long_text();
    let app = app_fixing(&text);
    let (mut simulator, b) = targets_a_and_b();
    let observer = dictation_written_while(&app, &mut simulator, |simulator| {
        simulator.activate_target(1);
    });
    assert!(
        app.wait_for(MESSAGE, true, SCREEN_TIMEOUT_MS),
        "écriture interrompue"
    );
    observer.keys_during(AFTER_MESSAGE);
    let b_after_message = simulator.report_of(b.clone()).recues;

    simulator.activate_target(0);
    let a_back = simulator.report().recues;
    // Compte aussi les frappes faites depuis le relevé de B : le retour de A et le relevé de A compris.
    let typed_after = observer.keys_during(AFTER_RETURN);

    let a_later = simulator.report().recues;
    simulator.activate_target(1);
    let b_later = simulator.report_of(b).recues;
    simulator.finish();
    assert_eq!(typed_after, 0, "aucune frappe après le relevé de B");
    assert_eq!(
        a_later.chars().count(),
        a_back.chars().count(),
        "A ne reçoit rien de plus"
    );
    assert_eq!(
        b_later.chars().count(),
        b_after_message.chars().count(),
        "B ne reçoit rien de plus"
    );
    assert!(
        a_back.chars().count() < text.chars().count(),
        "écriture interrompue avant la fin : {} caractères dans A",
        a_back.chars().count()
    );
}

// @spec dictee.ecrire-vers-la-destination.panneau-sans-fausse-interruption
// @rule panneau-d-ecoute.sans-focus
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: application d'essai, autorisations accessibilité et micro du lanceur de tests"]
fn the_listening_panel_never_takes_the_destination_nor_interrupts_the_writing() {
    let text = long_text();
    let app = app_fixing(&text);
    let mut simulator = Simulator::with_target("texte");
    let (before, _) = frontmost();
    start_listening(&app, &mut simulator);
    assert!(
        app.wait_for(LISTENING_PANEL, true, SCREEN_TIMEOUT_MS),
        "panneau d'écoute visible"
    );
    let (listening, _) = frontmost();

    let observer = TypingObserver::start();
    simulator.play(&tap_right_command());
    observer.wait_typing();
    let (during, _) = frontmost();
    wait_written(&app);
    let (after, _) = frontmost();
    let message = app.element(MESSAGE)["trouve"].clone();
    let in_a = simulator.report();
    simulator.finish();

    assert_eq!(in_a.texte, format!("{text} "), "A reçoit le texte entier");
    assert_eq!(message, false, "aucun message d'écriture interrompue");
    assert_eq!(
        [listening, during, after],
        [before; 3],
        "A au premier plan avant, pendant et après l'écriture"
    );
}
