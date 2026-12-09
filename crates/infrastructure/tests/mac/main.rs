//! Niveau 3 : le vrai programme `vox-clavier`, avec des événements du clavier simulés par `vox-simulateur` vers
//! l'application cible de test (dont Échap pendant une dictée, `echap`) ; la frappe réelle par `vox-clavier` vers
//! l'application cible (`ecriture`) ; le vrai programme `vox-moteur` sur un fichier audio (`moteur`). Niveau 4 :
//! l'application d'essai construite, pilotée de bout en bout (`bout_en_bout`), ses Réglages (`reglages`) et son
//! accueil (`accueil`). Exigent l'autorisation accessibilité ou la reconnaissance vocale du Mac : ces tests sont
//! marqués non exécutés hors du lanceur de tests (`scripts/ci.sh --fonction`), jamais réussis en silence.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod accueil;
mod assemblee;
mod autorisations;
mod bout_en_bout;
mod destination;
mod echap;
mod ecriture;
mod ecriture_arretee;
#[path = "../../../application/tests/regler/fakes.rs"]
// exception: dead_code — faux des réglages du banc d'essai du cas d'usage, repris tels quels : ces tests n'en emploient qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "banc d'essai partagé avec les tests du cas d'usage : seule une partie des faux des réglages sert ici"
)]
mod faux_reglages;
mod marque;
mod menu;
mod micro;
mod moteur;
mod pilote;
mod raccourci_choisi;
mod reglages;
mod support;

use application::ports::{KeyboardEvents, KeyboardSignal};
use application::watch_shortcut::WatchShortcut;
use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyboardEvent, Modifier, Modifiers, NamedKey,
    PressedModifiers, Side, SidedModifier,
};
use domain::shortcut::{
    CombinationKey, DEFAULT_SHORTCUT, DictationShortcut, Recognition, ShortcutDetector, Tap,
};
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::system_clock::SystemClock;
use raccourci_choisi::default_choice;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;
use support::{
    ChannelToggle, Line, SignalingKeyboard, Simulator, collect_events, line, run_listening,
};

/// Les huit touches de modificateur : code, nom de l'indicateur, touche du domaine.
const SIDED: [(u8, &str, Modifier, Side); 8] = [
    (55, "cmd-left", Modifier::Command, Side::Left),
    (54, "cmd-right", Modifier::Command, Side::Right),
    (58, "option-left", Modifier::Option, Side::Left),
    (61, "option-right", Modifier::Option, Side::Right),
    (59, "control-left", Modifier::Control, Side::Left),
    (62, "control-right", Modifier::Control, Side::Right),
    (56, "shift-left", Modifier::Shift, Side::Left),
    (60, "shift-right", Modifier::Shift, Side::Right),
];

fn toggles(shortcut: DictationShortcut, events: &[KeyboardEvent]) -> Vec<KeyboardEvent> {
    let mut detector = ShortcutDetector::new(shortcut);
    events
        .iter()
        .filter(|e| detector.on_event(e) == Recognition::Toggle)
        .copied()
        .collect()
}

/// Lance `vox-clavier`, joue le scénario, rend les événements reçus.
fn events_of(scenario: &[Line]) -> Vec<KeyboardEvent> {
    let mut keyboard = SwiftKeyboard::vox_clavier();
    let signals = keyboard
        .start()
        .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
    let mut simulator = Simulator::start();
    simulator.play(scenario);
    simulator.finish();
    collect_events(&signals)
}

fn tap(code: u8, flag: &str) -> Vec<Line> {
    vec![
        line("presser", code, &[flag]),
        Line::wait(100),
        line("relacher", code, &[]),
    ]
}

/// Les événements simulés sont communs à tout le Mac : aucune autre instance de MALOREAN_VOX (l'application installée,
/// une application d'essai d'un autre dossier de travail) ne doit les entendre pendant les tests, sinon elle dicte sur
/// le vrai micro et écrit ses mots dans l'application cible (`doc/changes/tests-mac-stables`).
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn no_other_instance_of_the_application_hears_the_simulated_events() {
    assert_eq!(
        support::foreign_instances(),
        Vec::<(u32, String)>::new(),
        "quitter les autres instances de MALOREAN_VOX avant les tests du Mac"
    );
}

/// Une copie de l'application d'essai lancée depuis un autre chemin est vue comme une autre instance, avec son pid, puis
/// ne l'est plus une fois arrêtée : la détection qui fonde le refus des tests du Mac ne rend pas une liste vide d'office.
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_copy_of_the_application_launched_from_another_path_is_seen_as_another_instance() {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let copy = target.join("autre-instance/MALOREAN_VOX.app");
    if copy.exists() {
        std::fs::remove_dir_all(&copy).expect("ancienne copie retirée");
    }
    let copied = Command::new("ditto")
        .arg(target.join("app-essais/MALOREAN_VOX.app"))
        .arg(&copy)
        .status()
        .expect("ditto lancé");
    assert!(
        copied.success(),
        "copie de l'application d'essai : {copied}"
    );
    // Comme tout lancement de l'application d'essai : un dossier des réglages neuf, jamais celui de l'utilisateur, et
    // la langue imposée (`pilote::App::launch`).
    let mut other = support::KilledOnDrop(
        Command::new(copy.join("Contents/MacOS/malorean-vox"))
            .args(["-AppleLanguages", "(fr)"])
            .env(
                "MALOREAN_VOX_DOSSIER_REGLAGES",
                pilote::fresh_settings_dir("autre-instance"),
            )
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("copie lancée"),
    );
    let pid = other.0.id();
    let seen = pilote::within(Duration::from_secs(5), || {
        support::foreign_instances()
            .iter()
            .any(|(found, _)| *found == pid)
    });
    other.0.kill().expect("copie arrêtée");
    other.0.wait().expect("fin de la copie");
    assert!(
        seen,
        "la copie lancée (pid {pid}) n'est pas vue comme une autre instance"
    );
    assert!(
        support::foreign_instances()
            .iter()
            .all(|(found, _)| *found != pid),
        "la copie arrêtée (pid {pid}) est encore vue"
    );
}

#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn vox_clavier_gets_ready() {
    let mut keyboard = SwiftKeyboard::vox_clavier();
    let signals = keyboard.start().expect("vox-clavier prêt");
    drop(keyboard);
    assert_eq!(
        signals.recv_timeout(Duration::from_secs(5)),
        Ok(KeyboardSignal::Stopped)
    );
}

/// Un événement simulé et ce que l'application doit en recevoir.
type Expected = (Line, Key, KeyAction, PressedModifiers);

fn sided_modifier_events() -> Vec<Expected> {
    let mut expected = Vec::new();
    for (code, flag, modifier, side) in SIDED {
        let sided = SidedModifier { modifier, side };
        let pressed = PressedModifiers::NONE.with(sided);
        expected.push((
            line("presser", code, &[flag]),
            Key::Modifier(sided),
            KeyAction::Press,
            pressed,
        ));
        let none = PressedModifiers::NONE;
        expected.push((
            line("relacher", code, &[]),
            Key::Modifier(sided),
            KeyAction::Release,
            none,
        ));
    }
    expected
}

fn combination_events() -> Vec<Expected> {
    let control = SidedModifier {
        modifier: Modifier::Control,
        side: Side::Left,
    };
    let shift = SidedModifier {
        modifier: Modifier::Shift,
        side: Side::Left,
    };
    let only_control = PressedModifiers::NONE.with(control);
    let both = only_control.with(shift);
    let flags = ["control-left", "shift-left"];
    let d = Key::Character(KeyCharacter::new('d'));
    vec![
        (
            line("presser", 59, &["control-left"]),
            Key::Modifier(control),
            KeyAction::Press,
            only_control,
        ),
        (
            line("presser", 56, &flags),
            Key::Modifier(shift),
            KeyAction::Press,
            both,
        ),
        (
            Line::character("presser", 'd', &flags),
            d,
            KeyAction::Press,
            both,
        ),
        (
            Line::character("repeter", 'd', &flags),
            d,
            KeyAction::Repeat,
            both,
        ),
        (
            Line::character("relacher", 'd', &flags),
            d,
            KeyAction::Release,
            both,
        ),
        (
            line("relacher", 56, &["control-left"]),
            Key::Modifier(shift),
            KeyAction::Release,
            only_control,
        ),
        (
            line("relacher", 59, &[]),
            Key::Modifier(control),
            KeyAction::Release,
            PressedModifiers::NONE,
        ),
    ]
}

fn function_key_events() -> Vec<Expected> {
    [(122, 1), (111, 12), (105, 13)]
        .into_iter()
        .map(|(code, number)| {
            let key = Key::Function(FunctionKey::new(number).expect("F"));
            (
                line("presser", code, &[]),
                key,
                KeyAction::Press,
                PressedModifiers::NONE,
            )
        })
        .collect()
}

/// Touches avec ⌘. Tab et Espace en dernier : avec ⌘, macOS peut en faire un geste (changer d'application,
/// Spotlight) ; le simulateur s'arrête si l'application cible quitte le premier plan.
fn command_key_events() -> Vec<Expected> {
    let cmd = SidedModifier {
        modifier: Modifier::Command,
        side: Side::Left,
    };
    let with_cmd = PressedModifiers::NONE.with(cmd);
    let comma = Key::Character(KeyCharacter::new(','));
    let mut expected = vec![(
        line("presser", 55, &["cmd-left"]),
        Key::Modifier(cmd),
        KeyAction::Press,
        with_cmd,
    )];
    for (code, key) in [
        (36, NamedKey::Return),
        (53, NamedKey::Escape),
        (123, NamedKey::LeftArrow),
    ] {
        expected.push((
            line("presser", code, &["cmd-left"]),
            Key::Named(key),
            KeyAction::Press,
            with_cmd,
        ));
    }
    expected.push((
        Line::character("presser", ',', &["cmd-left"]),
        comma,
        KeyAction::Press,
        with_cmd,
    ));
    for (code, key) in [
        (51, NamedKey::Delete),
        (48, NamedKey::Tab),
        (49, NamedKey::Space),
    ] {
        expected.push((
            line("presser", code, &["cmd-left"]),
            Key::Named(key),
            KeyAction::Press,
            with_cmd,
        ));
    }
    let none = PressedModifiers::NONE;
    expected.push((
        line("relacher", 55, &[]),
        Key::Modifier(cmd),
        KeyAction::Release,
        none,
    ));
    expected
}

/// Relâche, une fois le relevé fini, les touches (hors modificateurs, que le simulateur relâche seul) que le scénario a
/// pressées sans les relâcher : le système les croit encore enfoncées, et la touche Tab des tests suivants n'agit plus
/// dans la fenêtre ouverte ensuite. Faite après le relevé, elle n'ajoute aucun événement à ce que l'application reçoit.
fn release_keys_left_down(expected: &[Expected]) {
    let mut down: Vec<(&Line, Key)> = Vec::new();
    for (line, key, action, _) in expected {
        if matches!(key, Key::Modifier(_)) {
            continue;
        }
        match action {
            KeyAction::Press => down.push((line, *key)),
            KeyAction::Release => down.retain(|(_, pressed)| pressed != key),
            KeyAction::Repeat => {}
        }
    }
    let releases: Vec<Line> = down.iter().map(|(line, _)| line.released()).collect();
    let mut simulator = Simulator::start();
    simulator.play(&releases);
    simulator.finish();
}

// @spec raccourci.reconnaitre-exactement.evenements-transmis
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn every_simulated_event_is_transmitted_once_in_order_with_its_time() {
    const GAP_MS: u64 = 40;
    let mut expected = sided_modifier_events();
    expected.extend(combination_events());
    expected.extend(function_key_events());
    expected.extend(command_key_events());
    let scenario: Vec<Line> = expected
        .iter()
        .flat_map(|(l, ..)| [Line::wait(GAP_MS), l.clone()])
        .collect();
    let received = events_of(&scenario);
    release_keys_left_down(&expected);
    let got: Vec<_> = received
        .iter()
        .map(|e| (e.key, e.action, e.modifiers))
        .collect();
    let want: Vec<_> = expected.iter().map(|(_, k, a, m)| (*k, *a, *m)).collect();
    assert_eq!(
        got, want,
        "un message par événement simulé, dans l'ordre, rien en plus"
    );
    for pair in received.windows(2) {
        let gap = pair[1].at.since(pair[0].at).expect("heure croissante");
        let gap_ms = gap.as_secs_f64() * 1_000.0;
        assert!(
            (gap_ms - GAP_MS as f64).abs() <= 10.0,
            "écart de {gap_ms:.1} ms pour {GAP_MS} ms simulées"
        );
    }
}

// @spec raccourci.tapoter.rapide
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_simulated_tap_of_right_command_toggles_through_the_use_case() {
    let (started, starts) = channel();
    let (toggle, toggles) = ChannelToggle::new();
    let keyboard = SignalingKeyboard::new(SwiftKeyboard::vox_clavier(), started);
    thread::spawn(move || {
        run_listening(WatchShortcut::choosing(
            default_choice(),
            keyboard,
            toggle,
            SystemClock::new(),
        ))
    });
    starts
        .recv_timeout(Duration::from_secs(10))
        .expect("écoute du clavier démarrée");
    let mut simulator = Simulator::start();
    simulator.play(&tap(54, "cmd-right"));
    assert_eq!(toggles.recv_timeout(Duration::from_secs(2)), Ok(()));
    simulator.finish();
    assert!(
        toggles.recv_timeout(Duration::from_millis(500)).is_err(),
        "une seule demande de bascule"
    );
}

// @spec raccourci.tapoter.chaque-touche-seule
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn each_sided_modifier_toggles_on_its_own_tap_only() {
    // Tour à tour, chaque touche comme raccourci : une écoute et un scénario par touche. Tous les tapotements dans un
    // seul scénario taperaient chaque touche deux fois (comme touche propre, puis comme « autre côté » de sa voisine).
    for (i, (code, flag, modifier, side)) in SIDED.into_iter().enumerate() {
        let (other_code, other_flag, ..) = SIDED[i ^ 1];
        let mut scenario = tap(code, flag);
        scenario.push(Line::wait(150));
        scenario.extend(tap(other_code, other_flag));
        scenario.push(Line::wait(600));
        let events = events_of(&scenario);
        let sided = SidedModifier { modifier, side };
        let toggled = toggles(DictationShortcut::Tap(Tap(sided)), &events);
        assert_eq!(toggled.len(), 1, "touche {code}");
        let first_release = events
            .iter()
            .position(|e| e.key == Key::Modifier(sided) && e.action == KeyAction::Release);
        let toggle_at = events.iter().position(|e| *e == toggled[0]);
        assert_eq!(
            toggle_at, first_release,
            "sur le premier tapotement de la touche {code}"
        );
    }
}

// @spec raccourci.tapoter.verrouillage-majuscules
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_tap_with_caps_lock_on_toggles() {
    let events = events_of(&[
        line("presser", 54, &["cmd-right", "caps-lock"]),
        Line::wait(100),
        line("relacher", 54, &["caps-lock"]),
    ]);
    assert_eq!(toggles(DEFAULT_SHORTCUT, &events).len(), 1, "{events:?}");
}

// @spec raccourci.reconnaitre-exactement.verrouillage-majuscules
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn control_d_with_caps_lock_on_toggles() {
    let control_d = DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE.with(Modifier::Control),
    };
    let events = events_of(&[
        line("presser", 59, &["control-left", "caps-lock"]),
        Line::character("presser", 'd', &["control-left", "caps-lock"]),
        Line::character("relacher", 'd', &["control-left", "caps-lock"]),
        line("relacher", 59, &["caps-lock"]),
    ]);
    assert_eq!(toggles(control_d, &events).len(), 1, "{events:?}");
}

// @spec raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn f5_with_the_fn_flag_toggles() {
    let f5 = DictationShortcut::FunctionKey {
        key: FunctionKey::new(5).expect("F5"),
        modifiers: Modifiers::NONE,
    };
    let events = events_of(&[
        line("presser", 96, &["fn"]),
        Line::wait(50),
        line("relacher", 96, &["fn"]),
    ]);
    assert_eq!(toggles(f5, &events).len(), 1, "{events:?}");
}

// @spec raccourci.ignorer-la-repetition.combinaison
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn holding_control_shift_d_toggles_once() {
    let control_shift_d = DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE
            .with(Modifier::Control)
            .with(Modifier::Shift),
    };
    let both = ["control-left", "shift-left"];
    let mut scenario = vec![
        line("presser", 59, &["control-left"]),
        line("presser", 56, &both),
        Line::character("presser", 'd', &both),
        Line::wait(500),
    ];
    for _ in 0..30 {
        scenario.push(Line::character("repeter", 'd', &both));
        scenario.push(Line::wait(50));
    }
    scenario.extend([
        Line::character("relacher", 'd', &both),
        line("relacher", 56, &["control-left"]),
        line("relacher", 59, &[]),
    ]);
    let events = events_of(&scenario);
    assert_eq!(
        events
            .iter()
            .filter(|e| e.action == KeyAction::Repeat)
            .count(),
        30,
        "répétitions transmises"
    );
    assert_eq!(toggles(control_shift_d, &events).len(), 1);
}

// @spec raccourci.tapoter.ecoute-relancee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_press_seen_before_vox_clavier_stopped_is_forgotten_after_the_restart() {
    let (started, starts) = channel();
    let (toggle, toggles) = ChannelToggle::new();
    let keyboard = SignalingKeyboard::new(SwiftKeyboard::vox_clavier(), started);
    thread::spawn(move || {
        run_listening(WatchShortcut::choosing(
            default_choice(),
            keyboard,
            toggle,
            SystemClock::new(),
        ))
    });
    let first = starts
        .recv_timeout(Duration::from_secs(10))
        .expect("écoute du clavier démarrée");
    let mut simulator = Simulator::start();
    simulator.play(&[line("presser", 54, &["cmd-right"])]);
    let killed = Command::new("kill")
        .args(["-9", &first.to_string()])
        .status()
        .expect("kill");
    assert!(killed.success());
    let second = starts
        .recv_timeout(Duration::from_secs(10))
        .expect("écoute du clavier relancée");
    assert_ne!(second, first);
    simulator.play(&[line("relacher", 54, &[]), Line::wait(200)]);
    simulator.play(&tap(54, "cmd-right"));
    assert_eq!(toggles.recv_timeout(Duration::from_secs(2)), Ok(()));
    assert!(
        toggles.recv_timeout(Duration::from_millis(500)).is_err(),
        "le relâchement seul n'a rien déclenché"
    );
    simulator.finish();
}
