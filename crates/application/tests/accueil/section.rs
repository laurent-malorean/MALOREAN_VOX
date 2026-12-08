//! La section « Autorisations » des Réglages (doc/specs/reglages-autorisations.md, `reglages.montrer-les-autorisations`
//! et `reglages.agir-sur-une-autorisation`) : le cas d'usage `Welcome`, seul propriétaire de l'état des autorisations,
//! montre aux Réglages l'état des deux lignes, leurs boutons et le message de nouvelle version ; les boutons de la
//! section postent leurs clics dans la même file que ceux de l'accueil.

use crate::fakes::{MicrophoneReply, permissions};
use crate::faux_dictee::{FakeClock, Shown};
use crate::faux_reglages::{FakeSettingsStore, Mac, Shown as SettingsShown};
use crate::script::ScriptedKeyboard;
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, NOTHING_GRANTED, Rig};
use application::ports::{KeyboardSignal, ShortcutControlState, ShortcutControlView};
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use application::welcome::WelcomeAtLaunch;
use domain::dictation::{EngineEvent, EngineSignal};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{SettingsRead, StoredFields, StoredValue};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{
    NewVersionNotice, PermissionRow, PermissionsSection, RowState, SystemSettingsPage,
    WelcomeButton,
};
use std::sync::Arc;

const GRANTED: PermissionRow = PermissionRow {
    state: RowState::Granted,
    button: None,
};

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

const fn section(
    microphone: PermissionRow,
    accessibility: PermissionRow,
    new_version: NewVersionNotice,
) -> PermissionsSection {
    PermissionsSection {
        microphone,
        accessibility,
        new_version,
    }
}

const MICROPHONE_NEVER_ASKED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
const MICROPHONE_REFUSED: Permissions =
    permissions(PermissionState::Refused, AccessibilityState::Granted);
const BOTH_MISSING_MICROPHONE_REFUSED: Permissions =
    permissions(PermissionState::Refused, AccessibilityState::NotGranted);

/// Un fichier des réglages qui garde « déjà autorisé ».
fn granted_before() -> Mac {
    Mac::new(FakeSettingsStore::readable(StoredFields {
        accessibility_granted_before: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    }))
}

/// Aucune fenêtre n'a été ouverte depuis le lancement : ni l'accueil (hors l'ouverture du lancement elle-même), ni les
/// Réglages.
fn no_window_opened(rig: &Rig) -> bool {
    let opened_at_launch = usize::from(rig.report.opened == WelcomeAtLaunch::Opened);
    rig.bench.display.opens().len() == opened_at_launch
        && rig.dictation_display.welcomes() == 0
        && rig.dictation_display.settings_opened() == 0
}

// @spec reglages.montrer-les-autorisations.tout-accorde
#[test]
fn with_everything_granted_the_settings_show_two_granted_rows_without_button() {
    let mut rig = Bench::new(ALL_GRANTED).launch();

    rig.open_settings();

    assert_eq!(
        rig.section(),
        section(GRANTED, GRANTED, NewVersionNotice::Hidden)
    );
    assert!(no_window_opened(&rig));
}

// @spec reglages.montrer-les-autorisations.micro-jamais-demande
#[test]
fn a_microphone_never_asked_shows_its_not_granted_row_with_the_ask_button() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();

    rig.open_settings();

    assert_eq!(
        rig.section(),
        section(
            not_granted(WelcomeButton::AskMicrophone),
            GRANTED,
            NewVersionNotice::Hidden
        )
    );
}

// @spec reglages.montrer-les-autorisations.micro-refuse
#[test]
fn a_refused_microphone_shows_the_button_to_its_settings_page_and_not_the_ask_button() {
    let mut rig = Bench::new(MICROPHONE_REFUSED).launch();

    rig.open_settings();

    let shown = rig.section();
    assert_eq!(
        shown.microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    assert_eq!(shown.accessibility, GRANTED);
    assert!(
        !rig.sections()
            .iter()
            .any(|s| s.shows(WelcomeButton::AskMicrophone))
    );
}

// @spec reglages.montrer-les-autorisations.accessibilite-non-accordee
#[test]
fn a_missing_accessibility_shows_its_not_granted_row_with_its_settings_button() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();

    rig.open_settings();

    assert_eq!(
        rig.section(),
        section(
            GRANTED,
            not_granted(WelcomeButton::OpenAccessibilitySettings),
            NewVersionNotice::Hidden
        )
    );
}

// @spec reglages.montrer-les-autorisations.les-deux-manquantes
#[test]
fn with_both_missing_the_two_buttons_are_shown_each_on_its_own_row() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();

    rig.open_settings();

    assert_eq!(
        rig.section(),
        section(
            not_granted(WelcomeButton::AskMicrophone),
            not_granted(WelcomeButton::OpenAccessibilitySettings),
            NewVersionNotice::Hidden
        )
    );
}

// @spec reglages.montrer-les-autorisations.nouvelle-version
#[test]
fn a_granted_before_file_and_a_missing_accessibility_show_the_new_version_message() {
    let mut rig = Bench::on(granted_before(), MICROPHONE_ONLY).launch();

    rig.open_settings();

    assert_eq!(
        rig.section(),
        section(
            GRANTED,
            not_granted(WelcomeButton::OpenAccessibilitySettings),
            NewVersionNotice::Shown
        )
    );
}

// @spec reglages.montrer-les-autorisations.sans-nouvelle-version
#[test]
fn a_first_install_or_a_granted_accessibility_shows_no_new_version_message() {
    let mut first_install = Bench::new(MICROPHONE_ONLY).launch();
    first_install.open_settings();
    assert_eq!(
        first_install.section().new_version,
        NewVersionNotice::Hidden
    );

    let mut granted = Bench::on(granted_before(), ALL_GRANTED).launch();
    granted.open_settings();
    assert_eq!(granted.section().new_version, NewVersionNotice::Hidden);
}

// @spec reglages.montrer-les-autorisations.etat-a-la-reouverture
#[test]
fn the_settings_reopened_after_a_grant_made_while_closed_show_the_moment_state() {
    let mut rig = Bench::new(MICROPHONE_REFUSED).launch();
    rig.open_settings();
    assert_eq!(
        rig.section().microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);
    rig.bench.clock.set_ms(1_000);
    let reads_before = rig.reads();

    rig.open_settings();

    assert_eq!(rig.section().microphone, GRANTED);
    assert_eq!(rig.reads(), reads_before + 1, "une lecture à l'ouverture");
    assert_eq!(rig.dictation_display.settings_opened(), 0);
}

// @spec reglages.montrer-les-autorisations.suivi-micro
#[test]
fn a_microphone_granted_while_the_settings_are_open_is_followed_within_two_seconds() {
    let mut rig = Bench::new(MICROPHONE_REFUSED).launch();
    rig.open_settings();

    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);
    rig.at_ms(2_000);

    assert_eq!(
        rig.section(),
        section(GRANTED, GRANTED, NewVersionNotice::Hidden)
    );
    assert!(no_window_opened(&rig), "aucune fenêtre n'est ouverte");
}

// @spec reglages.montrer-les-autorisations.suivi-accessibilite
#[test]
fn an_accessibility_granted_while_the_settings_are_open_is_followed_and_starts_the_keyboard_once() {
    let mut rig = Bench::on(granted_before(), MICROPHONE_ONLY).launch();
    rig.open_settings();
    assert_eq!(rig.section().new_version, NewVersionNotice::Shown);
    assert!(rig.keyboard_starts_ms.is_empty());

    rig.bench.permissions.grant_accessibility();
    rig.at_ms(2_000);

    assert_eq!(
        rig.section(),
        section(GRANTED, GRANTED, NewVersionNotice::Hidden)
    );
    assert_eq!(rig.keyboard_starts_ms.len(), 1);
}

// @spec reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres
#[test]
fn a_grant_is_seen_by_the_settings_section_and_by_the_open_welcome() {
    let mut rig = Bench::new(MICROPHONE_REFUSED).launch();
    rig.open_settings();
    assert_eq!(
        rig.bench.display.opens().len(),
        1,
        "accueil ouvert au lancement"
    );

    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);
    rig.at_ms(2_000);

    assert_eq!(rig.section().microphone, GRANTED);
    assert_eq!(rig.view().microphone, GRANTED);
}

// @spec reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde
#[test]
fn with_everything_granted_the_open_settings_cause_no_regular_reading() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    let at_launch = rig.reads();

    rig.open_settings();
    assert_eq!(rig.reads(), at_launch + 1, "une lecture pour l'ouverture");
    rig.at_ms(60_000);

    assert_eq!(rig.reads(), at_launch + 1, "aucun suivi régulier");
}

// @spec reglages.montrer-les-autorisations.retrait-pendant-l-ouverture
#[test]
fn a_revocation_while_open_is_seen_only_when_the_settings_are_reopened() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.open_settings();

    rig.bench.permissions.set(permissions(
        PermissionState::Granted,
        AccessibilityState::NotGranted,
    ));
    rig.at_ms(60_000);

    assert_eq!(
        rig.section(),
        section(GRANTED, GRANTED, NewVersionNotice::Hidden)
    );
    rig.open_settings();
    assert_eq!(
        rig.section().accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
}

// @spec reglages.montrer-les-autorisations.reponse-tardive
#[test]
fn a_late_microphone_answer_after_closing_opens_nothing_and_the_reopening_shows_it() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.open_settings();
    rig.press(WelcomeButton::AskMicrophone);
    assert_eq!(rig.bench.requester.asks(), 1);

    rig.bench.requester.answer(PermissionState::Granted);
    rig.pump();

    assert!(no_window_opened(&rig));
    rig.open_settings();
    assert_eq!(rig.section().microphone, GRANTED);
}

// @spec reglages.agir-sur-une-autorisation.autoriser-le-micro
#[test]
fn ask_the_microphone_in_the_settings_asks_once_and_touches_neither_page_nor_file() {
    let mac = Mac::without_file();
    let mut rig = Bench::on(mac.clone(), MICROPHONE_NEVER_ASKED).launch();
    rig.open_settings();
    let before = mac.store.content();
    let attempts_before = mac.store.write_attempts();

    rig.press(WelcomeButton::AskMicrophone);

    assert_eq!(rig.bench.requester.asks(), 1);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
    assert!(no_window_opened(&rig));
    assert_eq!(mac.store.content(), before, "fichier inchangé");
    assert_eq!(
        mac.store.write_attempts(),
        attempts_before,
        "aucune écriture"
    );
}

// @spec reglages.agir-sur-une-autorisation.micro-refuse
#[test]
fn the_refused_microphone_button_opens_the_microphone_page_and_asks_nothing() {
    let mut rig = Bench::new(MICROPHONE_REFUSED).launch();
    rig.open_settings();

    rig.press(WelcomeButton::OpenMicrophoneSettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Microphone]
    );
    assert_eq!(rig.bench.requester.asks(), 0);
    assert!(no_window_opened(&rig));
}

// @spec reglages.agir-sur-une-autorisation.accessibilite
#[test]
fn the_accessibility_button_makes_one_request_for_the_accessibility_page() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.open_settings();

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility]
    );
    assert_eq!(rig.bench.requester.asks(), 0);
    assert!(no_window_opened(&rig));
}

// @spec reglages.agir-sur-une-autorisation.aucune-fenetre-empilee
#[test]
fn none_of_the_three_buttons_asks_the_display_port_for_a_window() {
    for (permissions, button) in [
        (MICROPHONE_NEVER_ASKED, WelcomeButton::AskMicrophone),
        (MICROPHONE_REFUSED, WelcomeButton::OpenMicrophoneSettings),
        (MICROPHONE_ONLY, WelcomeButton::OpenAccessibilitySettings),
    ] {
        let mut rig = Bench::new(permissions).launch();
        rig.close();
        rig.open_settings();

        rig.press(button);

        assert!(no_window_opened(&rig), "{button:?}");
    }
}

// @spec reglages.agir-sur-une-autorisation.double-clic
#[test]
fn two_clicks_100_ms_apart_on_a_page_button_open_that_page_once() {
    let mut rig = Bench::new(BOTH_MISSING_MICROPHONE_REFUSED).launch();
    rig.open_settings();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.at_ms(100);
    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.at_ms(200);
    rig.press(WelcomeButton::OpenMicrophoneSettings);
    rig.at_ms(300);
    rig.press(WelcomeButton::OpenMicrophoneSettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![
            SystemSettingsPage::Accessibility,
            SystemSettingsPage::Microphone
        ]
    );
}

// @spec reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro
#[test]
fn two_clicks_100_ms_apart_on_ask_the_microphone_make_one_request() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.open_settings();

    rig.press(WelcomeButton::AskMicrophone);
    rig.at_ms(100);
    rig.press(WelcomeButton::AskMicrophone);

    assert_eq!(rig.bench.requester.asks(), 1);
}

// @spec reglages.agir-sur-une-autorisation.second-clic-plus-tard
#[test]
fn a_second_click_five_seconds_later_opens_the_page_again() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.open_settings();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.at_ms(5_000);
    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility; 2]
    );
}

// @spec reglages.agir-sur-une-autorisation.demande-micro-sans-reponse
#[test]
fn a_microphone_request_without_answer_stays_alone_and_the_row_stays_not_granted() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.bench.requester.replies(MicrophoneReply::Held);
    rig.open_settings();

    rig.press(WelcomeButton::AskMicrophone);
    rig.at_ms(5_000);
    rig.press(WelcomeButton::AskMicrophone);

    assert_eq!(rig.bench.requester.asks(), 1);
    assert_eq!(
        rig.section().microphone,
        not_granted(WelcomeButton::AskMicrophone)
    );
}

// @spec reglages.agir-sur-une-autorisation.reponse-micro-accordee
#[test]
fn a_granted_answer_turns_the_microphone_row_granted_without_button() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.bench.requester.replies(MicrophoneReply::Grants);
    rig.open_settings();

    rig.press(WelcomeButton::AskMicrophone);
    rig.at_ms(2_000);

    assert_eq!(rig.section().microphone, GRANTED);
}

// @spec reglages.agir-sur-une-autorisation.reponse-micro-refusee
#[test]
fn a_refused_answer_turns_the_button_into_the_page_button_without_message_nor_page() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.bench.requester.replies(MicrophoneReply::Refuses);
    rig.open_settings();

    rig.press(WelcomeButton::AskMicrophone);

    assert_eq!(
        rig.section(),
        section(
            not_granted(WelcomeButton::OpenMicrophoneSettings),
            GRANTED,
            NewVersionNotice::Hidden
        )
    );
    assert_eq!(rig.bench.opener.pages(), Vec::new());
}

// @spec reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec
#[test]
fn a_failing_page_opening_changes_nothing_and_a_later_click_asks_again() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.bench.opener.fails();
    rig.open_settings();
    let before = rig.section();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    assert_eq!(rig.section(), before);
    rig.at_ms(5_000);
    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(rig.section(), before);
    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility; 2]
    );
}

// @spec reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire
#[test]
fn a_click_on_a_button_the_section_has_removed_asks_for_nothing() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.open_settings();
    rig.bench.permissions.grant_accessibility();
    rig.at_ms(1_000);
    assert_eq!(rig.section().accessibility, GRANTED);

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(rig.bench.opener.pages(), Vec::new());
    assert_eq!(rig.bench.requester.asks(), 0);
    assert_eq!(rig.section().new_version, NewVersionNotice::Hidden);
}

// @spec reglages.agir-sur-une-autorisation.pendant-la-dictee
#[test]
fn a_section_button_during_a_dictation_opens_its_page_and_leaves_the_dictation_listening() {
    for (revoked, button, page) in [
        (
            permissions(PermissionState::Granted, AccessibilityState::NotGranted),
            WelcomeButton::OpenAccessibilitySettings,
            SystemSettingsPage::Accessibility,
        ),
        (
            permissions(PermissionState::Refused, AccessibilityState::Granted),
            WelcomeButton::OpenMicrophoneSettings,
            SystemSettingsPage::Microphone,
        ),
    ] {
        let mut rig = Bench::new(ALL_GRANTED).launch();
        rig.tap();
        rig.engine.send(EngineSignal::Event(EngineEvent::Listening));
        rig.engine.send(EngineSignal::Event(EngineEvent::Fixed(
            "Bonjour.".to_owned(),
        )));
        rig.pump();
        rig.bench.permissions.set(revoked);
        rig.open_settings();

        rig.press(button);

        assert_eq!(rig.bench.opener.pages(), vec![page]);
        assert_eq!(rig.engine.launches(), 1);
        assert!(rig.engine.stops_ms(0).is_empty(), "aucun ordre d'arrêt");
        assert!(rig.writer.texts().is_empty(), "rien n'est écrit");
        assert!(
            !rig.dictation_display
                .log()
                .contains(&Shown::Icon(domain::dictation::IconState::Idle)),
            "la dictée reste en cours"
        );
    }
}

// @spec reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste
#[test]
fn a_section_button_ends_the_wait_for_a_gesture_and_opens_its_page() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.open_settings();
    let inputs = rig.take_shortcut_inputs();
    let requests = rig.shortcut.clone();
    let watch = WatchShortcut::choosing(
        ShortcutChoice {
            settings: Arc::clone(&rig.settings),
            system_shortcuts: Box::new(rig.bench.mac.system_shortcuts.clone()),
            display: Box::new(rig.bench.mac.display.clone()),
            requests: requests.clone(),
            inputs,
        },
        ScriptedKeyboard::new(Vec::new(), requests.clone()),
        rig.dictation_requests.clone(),
        FakeClock::default(),
    );
    requests.begin_capture(crate::script::at(1_000));

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    requests.keyboard(KeyboardSignal::Stopped);
    watch.run();

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility]
    );
    assert_eq!(
        rig.bench
            .mac
            .display
            .shown()
            .iter()
            .rev()
            .find_map(|shown| match shown {
                SettingsShown::ShortcutControl(view) => Some(*view),
                _ => None,
            }),
        Some(ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        })
    );
    assert_eq!(rig.settings.effective_shortcut(), DEFAULT_SHORTCUT);
}

// @spec reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse
#[test]
fn a_refusal_arriving_after_the_settings_closed_opens_nothing_and_the_reopening_shows_it() {
    let mut rig = Bench::new(MICROPHONE_NEVER_ASKED).launch();
    rig.open_settings();
    rig.press(WelcomeButton::AskMicrophone);
    rig.bench.requester.answer(PermissionState::Refused);
    rig.pump();

    assert!(no_window_opened(&rig));
    rig.open_settings();

    assert_eq!(
        rig.section().microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    assert!(no_window_opened(&rig));
}

// Le fichier des réglages d'un essai n'est jamais écrit par la section (octets comparés avant et après).
#[test]
fn the_section_never_writes_the_settings_file_whatever_the_click() {
    let mac = Mac::new(FakeSettingsStore::readable(StoredFields::default()));
    let mut rig = Bench::on(mac.clone(), NOTHING_GRANTED).launch();
    rig.open_settings();

    rig.press(WelcomeButton::AskMicrophone);
    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(StoredFields::default())
    );
}
