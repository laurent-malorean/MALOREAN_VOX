//! « Ouvrir l'accueil » dans les Réglages : les Réglages, puis la dictée, puis l'accueil, qui s'ouvre avec la vue du
//! moment, sans rien demander à macOS et sans toucher la dictée (doc/specs/reglages.md, `reglages.rouvrir-l-accueil`).

use crate::fakes::WelcomeShown;
use crate::faux_dictee::FakeClock;
use crate::faux_dictee::Shown;
use crate::faux_reglages::{FakeSettingsStore, Mac, Shown as SettingsShown};
use crate::script::{Script, ScriptedKeyboard};
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, NOTHING_GRANTED};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::dictation::{EngineEvent, EngineSignal};
use domain::settings::{StoredFields, StoredValue};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{NewVersionNotice, PermissionRow, RowState, WelcomeButton};
use std::sync::Arc;

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

// @spec reglages.rouvrir-l-accueil.bouton
#[test]
fn open_the_welcome_in_the_settings_opens_it_through_the_dictation() {
    let mut rig = Bench::new(ALL_GRANTED).launch();

    rig.open_from_settings();

    assert_eq!(rig.dictation_display.welcomes(), 1);
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec reglages.rouvrir-l-accueil.pendant-la-dictee
#[test]
fn opening_the_welcome_during_a_dictation_leaves_it_listening() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.tap();
    rig.engine.send(EngineSignal::Event(EngineEvent::Listening));
    rig.pump();

    rig.open_from_settings();

    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.engine.stops_ms(0), Vec::<u64>::new());
    assert_eq!(rig.writer.texts(), Vec::<String>::new());
    assert!(
        !rig.dictation_display
            .log()
            .contains(&Shown::Icon(domain::dictation::IconState::Idle)),
        "la dictée reste en cours"
    );
}

// @spec reglages.rouvrir-l-accueil.pendant-l-attente-d-un-geste
#[test]
fn opening_the_welcome_ends_the_wait_for_a_gesture_and_keeps_right_command() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    let (requests, inputs) = ShortcutRequests::channel();
    let keyboard =
        ScriptedKeyboard::new(Script::new().begin(1_000).cancel().steps, requests.clone());
    let watch = WatchShortcut::choosing(
        ShortcutChoice {
            settings: Arc::clone(&rig.settings),
            system_shortcuts: Box::new(rig.bench.mac.system_shortcuts.clone()),
            display: Box::new(rig.bench.mac.display.clone()),
            requests,
            inputs,
        },
        keyboard,
        rig.dictation_requests.clone(),
        FakeClock::default(),
    );
    watch.requests().start_listening(Box::new(|_| {}));
    watch.run();

    rig.open_from_settings();

    assert_eq!(
        rig.bench.mac.display.shown().last(),
        Some(&SettingsShown::ShortcutControl(ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        }))
    );
    assert_eq!(rig.settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec reglages.rouvrir-l-accueil.sans-autorisation
#[test]
fn the_welcome_reopened_without_permissions_offers_both_buttons_and_asks_nothing() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();
    rig.close();

    rig.open_from_settings();

    let reopened = rig.bench.display.since_closed();
    assert_eq!(reopened.len(), 1);
    let WelcomeShown::Open(view) = reopened[0] else {
        panic!("une ouverture attendue : {reopened:?}");
    };
    assert_eq!(view.microphone, not_granted(WelcomeButton::AskMicrophone));
    assert_eq!(
        view.accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
    assert_eq!(rig.bench.requester.asks(), 0);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
}

// @spec reglages.rouvrir-l-accueil.nouvelle-version-rouverte
#[test]
fn the_welcome_reopened_shows_the_new_version_message_again() {
    let mac = Mac::new(FakeSettingsStore::readable(StoredFields {
        accessibility_granted_before: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    }));
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();
    rig.close();

    rig.open_from_settings();

    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[1].new_version, NewVersionNotice::Shown);
}
