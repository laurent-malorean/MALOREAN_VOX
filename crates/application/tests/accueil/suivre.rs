//! Le suivi des autorisations : macOS interrogé chaque seconde tant qu'une autorisation manque, l'accueil mis à jour
//! en 2 s au plus, l'écoute du clavier mise en route une fois (refaite si elle échoue), plus rien une fois tout
//! accordé (doc/specs/accueil.md, `accueil.suivre`).

use crate::clavier::{RunningWatch, Session, tap_right_command};
use crate::fakes::{MicrophoneReply, WelcomeShown, permissions};
use crate::faux_reglages::{FakeSettingsStore, Mac, beeps_field};
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, Rig, shortcut};
use application::adjust_settings::SaveOutcome;
use domain::permission::{AccessibilityState, PermissionState};
use domain::settings::{SettingsRead, StoredValue};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{Conclusion, PermissionRow, RowState, WelcomeButton};

const GRANTED: PermissionRow = PermissionRow {
    state: RowState::Granted,
    button: None,
};

/// L'accessibilité accordée dans les Réglages système 1 ms après l'interrogation de 0 s.
fn grant_accessibility_at_1_ms(rig: &mut Rig) {
    rig.at_ms(1);
    rig.bench.permissions.grant_accessibility();
}

// @spec accueil.suivre.accorde-dans-macos
#[test]
fn an_accessibility_granted_in_macos_is_shown_and_starts_the_keyboard_listening_that_then_dictates()
{
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    let watch = RunningWatch::start(&mut rig, vec![Session::Runs(tap_right_command(5_000))]);
    grant_accessibility_at_1_ms(&mut rig);

    rig.at_ms(1_000);
    watch.wait_until_given_up();
    rig.pump();
    rig.at_ms(2_001);

    assert_eq!(rig.bench.display.shows()[0].accessibility, GRANTED);
    assert_eq!(watch.keyboard.started_at_ms()[0], 1_000, "dans les 2 s");
    assert_eq!(rig.engine.launches(), 1, "le tapotement démarre une dictée");
}

// @spec accueil.suivre.micro-accorde-dans-macos
#[test]
fn a_microphone_granted_in_macos_is_shown_within_two_seconds() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);
    let mut rig = Bench::new(current).launch();
    rig.at_ms(1);
    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);

    rig.at_ms(2_001);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].microphone, GRANTED);
}

// @spec accueil.suivre.micro-accorde-a-la-demande
#[test]
fn a_granted_request_shows_the_microphone_granted_at_once() {
    let bench = Bench::new(permissions(
        PermissionState::NeverAsked,
        AccessibilityState::NotGranted,
    ));
    bench.requester.replies(MicrophoneReply::Grants);
    let mut rig = bench.launch();

    rig.press(WelcomeButton::AskMicrophone);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].microphone, GRANTED);
}

// @spec accueil.suivre.limite-de-deux-secondes
#[test]
fn a_grant_right_after_a_poll_is_shown_two_seconds_later_at_the_latest() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.at_ms(10_001);
    rig.bench.permissions.grant_accessibility();

    rig.at_ms(12_001);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].accessibility, GRANTED);
}

// @spec accueil.suivre.une-ligne-a-la-fois
#[test]
fn a_microphone_granted_changes_its_row_only() {
    let current = permissions(PermissionState::Refused, AccessibilityState::NotGranted);
    let mut rig = Bench::new(current).launch();
    rig.at_ms(1);
    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);

    rig.at_ms(2_001);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].microphone, GRANTED);
    assert_eq!(
        shows[0].accessibility,
        PermissionRow {
            state: RowState::NotGranted,
            button: Some(WelcomeButton::OpenAccessibilitySettings),
        }
    );
    assert_eq!(shows[0].conclusion, Conclusion::Empty);
}

// @spec accueil.suivre.ferme-pendant-le-suivi
#[test]
fn a_grant_seen_after_closing_starts_the_keyboard_listening_and_remembers_without_reopening() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.close();
    grant_accessibility_at_1_ms(&mut rig);

    rig.at_ms(2_001);

    assert_eq!(rig.keyboard_starts_ms, vec![1_000]);
    match rig.bench.mac.store.content() {
        SettingsRead::Readable(fields) => assert_eq!(
            fields.accessibility_granted_before,
            Some(StoredValue::Bool(true))
        ),
        other => panic!("fichier écrit attendu : {other:?}"),
    }
    assert!(
        rig.bench
            .display
            .since_closed()
            .iter()
            .all(|shown| !matches!(shown, WelcomeShown::Open(_)))
    );
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec accueil.suivre.rouvert-a-jour
#[test]
fn the_welcome_reopened_one_second_after_a_grant_shows_it_at_once() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);
    let mut rig = Bench::new(current).launch();
    rig.close();
    rig.at_ms(1_500);
    rig.bench
        .permissions
        .set_microphone(PermissionState::Granted);
    rig.at_ms(2_500);

    rig.open_from_settings();

    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[1].microphone, GRANTED);
}

// @spec accueil.suivre.rouvert-a-jour
#[test]
fn opening_reads_the_permissions_of_the_moment_even_between_two_polls() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.close();
    rig.at_ms(1_500);
    rig.bench.permissions.grant_accessibility();

    rig.open_from_settings();

    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[1].accessibility, GRANTED);
    assert_eq!(opens[1].conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
    assert_eq!(
        rig.keyboard_starts_ms,
        vec![1_500],
        "l'accord vu à l'ouverture compte"
    );
    assert!(
        rig.bench
            .display
            .since_closed()
            .iter()
            .all(|shown| !matches!(shown, WelcomeShown::Show(_))),
        "l'ouverture montre la vue du moment, sans mise à jour à part"
    );
}

// @spec accueil.suivre.ecoute-du-clavier-une-seule-fois
#[test]
fn the_keyboard_listening_is_started_once_through_sixty_seconds_and_a_reopening() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    grant_accessibility_at_1_ms(&mut rig);

    rig.at_ms(61_000);
    rig.close();
    rig.open_from_settings();

    assert_eq!(rig.keyboard_starts_ms, vec![1_000]);
}

// @spec accueil.suivre.ecoute-du-clavier-reessayee
#[test]
fn a_failed_keyboard_listening_start_is_retried_each_second_without_polling_and_then_dictates() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    let watch = RunningWatch::start(
        &mut rig,
        vec![
            Session::Unavailable,
            Session::Runs(tap_right_command(5_000)),
        ],
    );
    grant_accessibility_at_1_ms(&mut rig);

    rig.at_ms(1_000);
    rig.wait_for_deadline();
    rig.at_ms(2_000);
    watch.wait_until_given_up();
    rig.pump();
    rig.at_ms(60_000);

    assert_eq!(
        watch.keyboard.started_at_ms(),
        vec![1_000, 2_000, 2_000, 2_000, 2_000],
        "échec, réussite 1 s plus tard, puis les relances de la surveillance après l'arrêt"
    );
    assert_eq!(
        rig.reads(),
        2,
        "le lancement et l'interrogation qui voit tout accordé"
    );
    assert_eq!(rig.welcome.deadline(), None);
    assert_eq!(rig.engine.launches(), 1, "le tapotement démarre une dictée");
}

// @spec accueil.suivre.arrete-quand-tout-est-accorde
#[test]
fn macos_is_no_longer_polled_once_a_poll_sees_both_granted() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    grant_accessibility_at_1_ms(&mut rig);

    rig.at_ms(61_000);

    assert_eq!(rig.reads(), 2);
}

// @spec accueil.suivre.sans-interrogation-si-tout-accorde
#[test]
fn with_all_granted_at_launch_macos_is_read_once() {
    let mut rig = Bench::new(ALL_GRANTED).launch();

    rig.at_ms(60_000);

    assert_eq!(rig.reads(), 1);
    assert_eq!(rig.welcome.deadline(), None);
    assert_eq!(rig.keyboard_starts_ms, vec![0]);
}

// @spec accueil.suivre.mise-a-jour-sans-premier-plan
#[test]
fn a_grant_then_a_new_shortcut_update_the_welcome_twice_without_any_opening() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(false)));
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();
    grant_accessibility_at_1_ms(&mut rig);
    rig.at_ms(2_001);

    assert_eq!(
        rig.settings.shortcut_chosen(shortcut("F5")),
        SaveOutcome::Saved
    );
    rig.pump();

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 2);
    assert_eq!(shows[0].accessibility, GRANTED);
    assert_eq!(shows[1].conclusion, Conclusion::Press(shortcut("F5")));
    assert_eq!(
        rig.bench.display.opens().len(),
        1,
        "la seule ouverture du lancement"
    );
}
