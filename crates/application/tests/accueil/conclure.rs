//! La ligne de conclusion : « Tout est prêt » avec le raccourci de dictée en vigueur dès que les deux autorisations
//! sont accordées, vide sinon, à jour quand le raccourci change (doc/specs/accueil.md, `accueil.conclure`).

use crate::fakes::{WelcomeShown, permissions};
use crate::faux_dictee::FakeClock;
use crate::faux_reglages::{FakeSettingsStore, FakeSystemShortcuts, Mac, Shown};
use crate::script::{Script, ScriptedKeyboard};
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, NOTHING_GRANTED, Rig, shortcut};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::keyboard::{FunctionKey, Key, Modifier, Modifiers, NamedKey};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{StoredFields, StoredValue};
use domain::shortcut::{DEFAULT_SHORTCUT, SystemShortcut};
use domain::welcome::{Conclusion, NewVersionNotice};
use std::sync::Arc;

/// Un Mac dont le fichier des réglages garde le raccourci de dictée écrit `text`.
fn with_shortcut(text: &str) -> Mac {
    Mac::new(FakeSettingsStore::readable(StoredFields {
        dictation_shortcut: Some(StoredValue::Text(text.to_owned())),
        ..StoredFields::default()
    }))
}

/// L'accueil ouvert au lancement, l'accessibilité accordée ensuite, l'horloge avancée de 2 s : la conclusion.
fn conclusion_once_granted(mac: Mac) -> Conclusion {
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();
    rig.at_ms(1);
    rig.bench.permissions.grant_accessibility();
    rig.at_ms(2_001);
    assert_eq!(rig.bench.display.shows().len(), 1);
    rig.view().conclusion
}

/// Les Réglages choisissent `script` par la surveillance du raccourci réelle, sur sa propre file ; puis les files du
/// banc sont vidées.
fn choose_in_settings(rig: &mut Rig, script: Script) {
    let (requests, inputs) = ShortcutRequests::channel();
    let keyboard = ScriptedKeyboard::new(script.steps, requests.clone());
    let choice = ShortcutChoice {
        settings: Arc::clone(&rig.settings),
        system_shortcuts: Box::new(rig.bench.mac.system_shortcuts.clone()),
        display: Box::new(rig.bench.mac.display.clone()),
        requests,
        inputs,
    };
    let watch = WatchShortcut::choosing(
        choice,
        keyboard,
        rig.dictation_requests.clone(),
        FakeClock::default(),
    );
    watch.requests().start_listening(Box::new(|outcome| {
        assert_eq!(outcome, Ok(()), "écoute du clavier mise en route");
    }));
    watch.run();
    rig.pump();
}

// @spec accueil.conclure.pret
#[test]
fn the_second_grant_says_all_set_with_right_command() {
    assert_eq!(
        conclusion_once_granted(Mac::without_file()),
        Conclusion::Tap(DEFAULT_SHORTCUT)
    );
}

// @spec accueil.conclure.reste-ouvert
#[test]
fn the_welcome_stays_as_it_is_sixty_seconds_after_all_set() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.at_ms(1);
    rig.bench.permissions.grant_accessibility();
    rig.at_ms(2_001);
    let ready = rig.bench.display.log();

    rig.at_ms(62_001);

    assert_eq!(
        rig.bench.display.log(),
        ready,
        "rien ne ferme ni ne change l'accueil"
    );
    assert_eq!(rig.view().conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
}

// @spec accueil.conclure.raccourci-choisi
#[test]
fn the_conclusion_says_press_f5_with_f5_chosen() {
    assert_eq!(
        conclusion_once_granted(with_shortcut("F5")),
        Conclusion::Press(shortcut("F5"))
    );
}

// @spec accueil.conclure.combinaison
#[test]
fn the_conclusion_says_press_the_combination() {
    assert_eq!(
        conclusion_once_granted(with_shortcut("Ctrl+Shift+D")),
        Conclusion::Press(shortcut("Ctrl+Shift+D"))
    );
}

// @spec accueil.conclure.touche-seule
#[test]
fn the_conclusion_says_tap_a_single_key() {
    assert_eq!(
        conclusion_once_granted(with_shortcut("Option gauche")),
        Conclusion::Tap(shortcut("Option gauche"))
    );
}

// @spec accueil.conclure.deja-pret
#[test]
fn the_welcome_opened_from_the_settings_with_all_granted_says_all_set_at_once() {
    let mut rig = Bench::new(ALL_GRANTED).launch();

    rig.open_from_settings();

    assert_eq!(
        rig.bench.display.log(),
        vec![WelcomeShown::Open(rig.view())]
    );
    assert_eq!(rig.view().conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
}

// @spec accueil.conclure.vide-tant-qu-il-manque
#[test]
fn the_conclusion_is_empty_while_a_permission_is_missing() {
    let cases: [Permissions; 3] = [
        NOTHING_GRANTED,
        MICROPHONE_ONLY,
        permissions(PermissionState::Refused, AccessibilityState::Granted),
    ];
    for current in cases {
        let rig = Bench::new(current).launch();

        assert_eq!(rig.bench.display.opens().len(), 1, "{current:?}");
        assert_eq!(rig.view().conclusion, Conclusion::Empty, "{current:?}");
    }
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn f5_chosen_in_the_settings_updates_the_open_welcome_without_reopening() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.open_from_settings();
    let f5 = Key::Function(FunctionKey::new(5).expect("F5"));

    choose_in_settings(&mut rig, Script::new().begin(1_000).key(f5, 2_000));

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].conclusion, Conclusion::Press(shortcut("F5")));
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec accueil.conclure.raccourci-le-plus-long
#[test]
fn the_conclusion_says_press_the_longest_shortcut() {
    let mut rig = Bench::on(with_shortcut("Ctrl+Option+Shift+Cmd+F5"), ALL_GRANTED).launch();

    rig.open_from_settings();

    assert_eq!(
        rig.view().conclusion,
        Conclusion::Press(shortcut("Ctrl+Option+Shift+Cmd+F5"))
    );
}

// @spec accueil.conclure.raccourci-du-fichier-refuse
#[test]
fn the_conclusion_shows_right_command_when_macos_takes_the_shortcut_of_the_file() {
    let mut mac = with_shortcut("Cmd+Space");
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![SystemShortcut {
        key: Key::Named(NamedKey::Space),
        modifiers: Modifiers::NONE.with(Modifier::Command),
        enabled: true,
    }]));
    let mut rig = Bench::on(mac, ALL_GRANTED).launch();

    rig.open_from_settings();

    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.view().conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
}

// @spec accueil.conclure.raccourci-en-attente
#[test]
fn waiting_for_a_gesture_does_not_change_the_shortcut_of_the_conclusion() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    choose_in_settings(&mut rig, Script::new().begin(1_000));
    assert_eq!(
        rig.bench.mac.display.shown().last(),
        Some(&Shown::ShortcutControl(ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Waiting,
            notice: None,
        })),
        "le contrôle « Raccourci » attend un geste"
    );

    rig.requests.open();
    rig.pump();

    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.view().conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
}

// @spec accueil.conclure.ferme-par-l-utilisateur
#[test]
fn a_welcome_closed_after_all_set_stays_closed() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.open_from_settings();
    rig.close();

    rig.wait_ms(60_000);

    assert_eq!(rig.bench.display.since_closed(), Vec::new());
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue
#[test]
fn all_set_does_not_wait_for_a_keyboard_listening_that_fails_twice() {
    let mut rig = Bench::new(MICROPHONE_ONLY).keyboard_failing(2).launch();
    rig.at_ms(1);
    rig.bench.permissions.grant_accessibility();

    rig.at_ms(5_000);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1, "aucun message");
    assert_eq!(shows[0].conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
    assert_eq!(shows[0].new_version, NewVersionNotice::Hidden);
    assert_eq!(rig.keyboard_starts_ms, vec![1_000, 2_000, 3_000]);
}
