//! L'état de la case « Lancer à l'ouverture de session » à l'ouverture des Réglages : macOS seul le dit, relu à chaque
//! ouverture ; l'approbation demandée compte comme non inscrite ; le fichier des réglages n'y est pour rien.

use crate::Bench;
use crate::fakes::FakeLaunchAtLogin;
use crate::reglages::{FakeSettingsStore, Mac, Shown, beeps_field};
use application::ports::LaunchAtLoginView;
use domain::settings::{Beeps, LaunchAtLogin, LoginItemStatus};

const CHECKED: LaunchAtLoginView = LaunchAtLoginView {
    state: LaunchAtLogin::On,
    notice: None,
};
const UNCHECKED: LaunchAtLoginView = LaunchAtLoginView {
    state: LaunchAtLogin::Off,
    notice: None,
};

// @spec reglages.lancer-a-l-ouverture-de-session.defaut
#[test]
fn without_a_file_and_not_registered_the_box_opens_unchecked_without_any_request() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let bench = Bench::new(Mac::without_file(), service.clone());
    let display = bench.mac.display.clone();
    let (settings, _) = bench.mac.launch();

    settings.opened();
    drop(settings);

    assert_eq!(bench.finish(), vec![UNCHECKED]);
    let shown = display.shown();
    assert_eq!(shown.len(), 2);
    match &shown[0] {
        Shown::Settings(view) => assert_eq!(view.launch_at_login, UNCHECKED),
        other => panic!("le contenu des Réglages d'abord, pas {other:?}"),
    }
    assert_eq!(shown[1], Shown::LaunchAtLogin(UNCHECKED));
    assert_eq!(service.calls(), vec![]);
}

// @spec reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture
#[test]
fn approval_asked_by_macos_shows_the_box_unchecked_without_a_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::RequiresApproval);
    let bench = Bench::new(Mac::without_file(), service.clone());
    let (settings, _) = bench.mac.launch();

    settings.opened();
    drop(settings);

    assert_eq!(bench.finish(), vec![UNCHECKED]);
    assert_eq!(service.calls(), vec![]);
}

// @spec reglages.lancer-a-l-ouverture-de-session.etat-reel
#[test]
fn a_registration_removed_in_the_system_settings_shows_unchecked_at_the_next_opening() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let mut bench = Bench::new(Mac::without_file(), service.clone());
    let (settings, _) = bench.mac.launch();
    bench.start();
    bench.requests.set(LaunchAtLogin::On);
    assert_eq!(bench.next_shown(), CHECKED);

    service.set_status(LoginItemStatus::NotRegistered);
    settings.opened();

    assert_eq!(bench.next_shown(), UNCHECKED);
    assert_eq!(settings.settings_view().launch_at_login, UNCHECKED);
    drop(settings);
    assert_eq!(bench.finish(), vec![]);
}

#[test]
fn the_content_of_the_settings_shows_the_last_state_said_by_macos() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let mut bench = Bench::new(Mac::without_file(), service);
    let (settings, _) = bench.mac.launch();
    assert_eq!(settings.settings_view().launch_at_login, UNCHECKED);
    bench.start();

    bench.requests.set(LaunchAtLogin::On);
    assert_eq!(bench.next_shown(), CHECKED);

    // Le contenu montré à l'ouverture, avant la réponse de macOS, est le dernier état lu, sans message.
    assert_eq!(settings.settings_view().launch_at_login, CHECKED);
    drop(settings);
    assert_eq!(bench.finish(), vec![]);
}

// @spec reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet
#[test]
fn the_settings_file_never_says_whether_the_application_launches_at_login() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    let bench = Bench::new(mac, service.clone());
    let display = bench.mac.display.clone();
    let (settings, _) = bench.mac.launch();

    settings.opened();
    settings.set_beeps(Beeps::Off);
    settings.set_beeps(Beeps::On);
    let view = settings.settings_view();
    drop(settings);

    assert_eq!(view.launch_at_login, UNCHECKED);
    assert_eq!(display.last_settings().launch_at_login, UNCHECKED);
    assert_eq!(bench.finish(), vec![UNCHECKED]);
    assert_eq!(service.calls(), vec![]);
}
