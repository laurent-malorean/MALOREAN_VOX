//! Le lancement : l'accueil s'ouvre si une autorisation manque, une seule fois ; rien n'est demandé à macOS ; l'écoute
//! du clavier n'est mise en route que si l'accessibilité est accordée ; une demande de dictée refusée rouvre l'accueil
//! (doc/specs/accueil.md, `accueil.montrer-au-lancement`).

use crate::fakes::{WelcomeShown, permissions};
use crate::faux_reglages::{FakeSettingsStore, Mac};
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, NOTHING_GRANTED};
use application::welcome::{LaunchReport, WelcomeAtLaunch};
use domain::dictation::IconState;
use domain::permission::{AccessibilityState, PermissionState};
use domain::settings::SettingsRead;
use domain::welcome::{
    Conclusion, NewVersionNotice, PermissionRow, RowState, WelcomeButton, WelcomeView,
};

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

// @spec accueil.montrer-au-lancement.autorisation-manquante
#[test]
fn the_welcome_opens_at_launch_without_accessibility() {
    let rig = Bench::new(MICROPHONE_ONLY).launch();

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec accueil.montrer-au-lancement.micro-manquant
#[test]
fn the_welcome_opens_at_launch_without_the_microphone() {
    let current = permissions(PermissionState::NeverAsked, AccessibilityState::Granted);

    let rig = Bench::new(current).launch();

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec accueil.montrer-au-lancement.tout-accorde
#[test]
fn the_welcome_does_not_open_at_launch_when_all_is_granted() {
    let rig = Bench::new(ALL_GRANTED).launch();

    assert_eq!(
        rig.report,
        LaunchReport {
            opened: WelcomeAtLaunch::NotOpened,
            keyboard_requested: true,
        }
    );
    assert_eq!(rig.bench.display.log(), Vec::new());
}

// @spec accueil.montrer-au-lancement.les-deux-manquantes
// @spec accueil.guider.sans-bouton-par-defaut
#[test]
fn at_first_install_one_opening_shows_both_buttons_and_an_empty_conclusion() {
    let rig = Bench::new(NOTHING_GRANTED).launch();

    assert_eq!(
        rig.bench.display.log(),
        vec![WelcomeShown::Open(WelcomeView {
            microphone: not_granted(WelcomeButton::AskMicrophone),
            accessibility: not_granted(WelcomeButton::OpenAccessibilitySettings),
            new_version: NewVersionNotice::Hidden,
            conclusion: Conclusion::Empty,
        })],
        "la vue écrite en entier ne désigne ni bouton par défaut ni focus"
    );
    assert_eq!(rig.bench.requester.asks(), 0);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
}

// @spec accueil.montrer-au-lancement.aucune-demande-au-lancement
#[test]
fn sixty_seconds_without_a_click_ask_macos_for_nothing_and_start_no_dictation() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();

    rig.at_ms(60_000);

    assert_eq!(rig.bench.requester.asks(), 0);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(
        rig.reads(),
        61,
        "le lancement, puis une interrogation par seconde"
    );
}

// @spec accueil.montrer-au-lancement.sans-ecoute-du-clavier
#[test]
fn without_accessibility_the_keyboard_listening_is_not_started_and_the_application_stays_idle() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.at_ms(5_000);

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert!(!rig.report.keyboard_requested);
    assert_eq!(rig.keyboard_starts_ms, Vec::<u64>::new());
    assert_eq!(rig.dictation_display.icon(), IconState::Idle);
    assert_eq!(rig.dictation_display.menu_item(), "Démarrer la dictée");
}

// @spec accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee
#[test]
fn with_accessibility_the_keyboard_listening_is_started_once_at_launch() {
    let current = permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
    let mut rig = Bench::new(current).launch();

    rig.at_ms(60_000);

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert!(rig.report.keyboard_requested);
    assert_eq!(rig.keyboard_starts_ms, vec![0]);
}

// @spec accueil.montrer-au-lancement.fichier-illisible
#[test]
fn an_unreadable_file_is_set_aside_and_the_welcome_opens_without_the_new_version_message() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));

    let rig = Bench::on(mac, MICROPHONE_ONLY).launch();

    assert_eq!(rig.bench.mac.store.set_asides().len(), 1);
    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 1);
    assert_eq!(opens[0].new_version, NewVersionNotice::Hidden);
    assert_eq!(
        opens[0].accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
}

// @spec accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert
#[test]
fn a_refused_dictation_request_brings_the_open_welcome_back_each_time() {
    let current = permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
    let mut rig = Bench::new(current).launch();

    rig.tap();
    rig.menu_start();

    assert_eq!(rig.engine.launches(), 0);
    let opens = rig.bench.display.opens();
    assert_eq!(
        opens.len(),
        3,
        "le lancement, puis une ouverture par demande"
    );
    assert!(opens.iter().all(|view| *view == opens[0]), "mêmes états");
    assert_eq!(opens[0].conclusion, Conclusion::Empty);
}
