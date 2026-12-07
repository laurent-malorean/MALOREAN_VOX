//! Cocher ou décocher « Lancer à l'ouverture de session » : inscription ou retrait auprès de macOS, sur le fil du
//! lancement ; la case montre ensuite l'état que macOS dit, avec un message si la demande n'a pas abouti.

use crate::Bench;
use crate::fakes::{FakeLaunchAtLogin, LoginCall};
use crate::reglages::Mac;
use application::ports::{LaunchAtLoginNotice, LaunchAtLoginView};
use domain::settings::{LaunchAtLogin, LoginItemStatus};

const CHECKED: LaunchAtLoginView = LaunchAtLoginView {
    state: LaunchAtLogin::On,
    notice: None,
};
const UNCHECKED: LaunchAtLoginView = LaunchAtLoginView {
    state: LaunchAtLogin::Off,
    notice: None,
};

fn bench(service: FakeLaunchAtLogin) -> Bench {
    Bench::new(Mac::without_file(), service)
}

// @spec reglages.lancer-a-l-ouverture-de-session.activer
#[test]
fn checking_the_box_registers_the_application_with_macos() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::On);

    assert_eq!(bench.finish(), vec![CHECKED]);
    assert_eq!(service.calls(), vec![LoginCall::Register]);
    assert_eq!(service.status_now(), LoginItemStatus::Registered);
}

// @spec reglages.lancer-a-l-ouverture-de-session.desactiver
#[test]
fn unchecking_the_box_removes_the_registration() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::Registered);
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::Off);

    assert_eq!(bench.finish(), vec![UNCHECKED]);
    assert_eq!(service.calls(), vec![LoginCall::Unregister]);
    assert_eq!(service.status_now(), LoginItemStatus::NotRegistered);
}

// @spec reglages.lancer-a-l-ouverture-de-session.echec
#[test]
fn a_registration_refused_by_macos_unchecks_the_box_with_the_enable_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered).refusing_registration();
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::On);

    assert_eq!(
        bench.finish(),
        vec![LaunchAtLoginView {
            state: LaunchAtLogin::Off,
            notice: Some(LaunchAtLoginNotice::EnableFailed),
        }]
    );
    assert_eq!(service.status_now(), LoginItemStatus::NotRegistered);
}

// @spec reglages.lancer-a-l-ouverture-de-session.approbation-requise
#[test]
fn a_registration_that_ends_waiting_for_approval_is_a_refusal_and_opens_nothing() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered)
        .asking_approval_after_registration();
    let bench = bench(service.clone());
    let display = bench.mac.display.clone();

    bench.requests.set(LaunchAtLogin::On);

    let refused = LaunchAtLoginView {
        state: LaunchAtLogin::Off,
        notice: Some(LaunchAtLoginNotice::EnableFailed),
    };
    assert_eq!(bench.finish(), vec![refused]);
    assert_eq!(service.calls(), vec![LoginCall::Register]);
    // Rien d'autre n'est montré ni ouvert : le seul appel à l'affichage est l'état de la case.
    assert_eq!(
        display.shown(),
        vec![crate::reglages::Shown::LaunchAtLogin(refused)]
    );
}

// @spec reglages.lancer-a-l-ouverture-de-session.echec-de-la-desactivation
#[test]
fn a_removal_refused_by_macos_checks_the_box_again_with_the_disable_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::Registered).refusing_removal();
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::Off);

    assert_eq!(
        bench.finish(),
        vec![LaunchAtLoginView {
            state: LaunchAtLogin::On,
            notice: Some(LaunchAtLoginNotice::DisableFailed),
        }]
    );
    assert_eq!(service.status_now(), LoginItemStatus::Registered);
}

// @spec reglages.lancer-a-l-ouverture-de-session.message-efface
#[test]
fn checking_again_once_macos_accepts_removes_the_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered).refusing_registration();
    let mut bench = bench(service.clone());
    bench.start();
    bench.requests.set(LaunchAtLogin::On);
    assert_eq!(
        bench.next_shown().notice,
        Some(LaunchAtLoginNotice::EnableFailed)
    );

    service.accept_registration();
    bench.requests.set(LaunchAtLogin::On);

    assert_eq!(bench.next_shown(), CHECKED);
    assert_eq!(service.status_now(), LoginItemStatus::Registered);
    assert_eq!(bench.finish(), vec![]);
}

// @spec reglages.lancer-a-l-ouverture-de-session.deux-clics-rapides
#[test]
fn checking_then_unchecking_quickly_registers_then_removes_and_shows_only_the_end() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let mut bench = bench(service.clone());
    bench.requests.set(LaunchAtLogin::On);
    bench.requests.set(LaunchAtLogin::Off);

    bench.start();

    assert_eq!(bench.next_shown(), UNCHECKED);
    assert_eq!(bench.finish(), vec![]);
    assert_eq!(
        service.calls(),
        vec![LoginCall::Register, LoginCall::Unregister]
    );
    assert_eq!(service.status_now(), LoginItemStatus::NotRegistered);
}

// @spec reglages.lancer-a-l-ouverture-de-session.reponse-tardive
#[test]
fn an_answer_arriving_while_the_settings_are_closed_shows_at_the_next_opening() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered);
    let late = service.answering_late();
    let mut bench = bench(service.clone());
    let (settings, _) = bench.mac.launch();
    bench.start();

    bench.requests.set(LaunchAtLogin::On);
    bench.window.close();
    late.answer();
    bench.window.reopen();
    settings.opened();

    assert_eq!(bench.next_shown(), CHECKED);
    drop(settings);
    assert!(bench.finish().iter().all(|view| *view == CHECKED));
    assert_eq!(service.calls(), vec![LoginCall::Register]);
}

/// Décision de la session principale (plan technique, « Décision prise pendant le développement ») : un refus de macOS
/// alors que l'état relu est déjà celui voulu n'est pas un échec.
#[test]
fn a_registration_refused_while_macos_already_says_registered_shows_checked_without_a_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::Registered).refusing_registration();
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::On);

    assert_eq!(bench.finish(), vec![CHECKED]);
    assert_eq!(service.calls(), vec![LoginCall::Register]);
}

/// Même décision pour le retrait : refusé, mais macOS dit déjà non inscrite.
#[test]
fn a_removal_refused_while_macos_already_says_not_registered_shows_unchecked_without_a_message() {
    let service = FakeLaunchAtLogin::saying(LoginItemStatus::NotRegistered).refusing_removal();
    let bench = bench(service.clone());

    bench.requests.set(LaunchAtLogin::Off);

    assert_eq!(bench.finish(), vec![UNCHECKED]);
    assert_eq!(service.calls(), vec![LoginCall::Unregister]);
}
