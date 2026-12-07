//! Refuser sans autorisation (`dictee.refuser-sans-autorisation`, règle `autorisation.requise-pour-dicter`).

use crate::fakes::Shown;
use crate::support::Rig;
use domain::dictation::IconState;
use domain::permission::{AccessibilityState, PermissionState};

// @spec dictee.refuser-sans-autorisation.micro
#[test]
fn without_microphone_permission_the_shortcut_opens_the_welcome() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::Granted);

    rig.tap();

    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.display.welcomes(), 1);
}

// @spec dictee.refuser-sans-autorisation.accessibilite
#[test]
fn without_accessibility_permission_the_menu_opens_the_welcome() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Granted, AccessibilityState::NotGranted);

    rig.menu_start();

    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.display.welcomes(), 1);
}

// @spec dictee.refuser-sans-autorisation.les-deux
// @rule autorisation.requise-pour-dicter
#[test]
fn without_both_permissions_nothing_shows_nothing_beeps_and_the_welcome_opens() {
    let mut rig = Rig::new().with_beeps();
    rig.permissions
        .set(PermissionState::NeverAsked, AccessibilityState::NotGranted);

    rig.menu_start();

    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(
        rig.display.log(),
        vec![Shown::Welcome],
        "aucun panneau d'écoute"
    );
    assert_eq!(rig.beeps.attempts(), 0);
}

// @spec dictee.refuser-sans-autorisation.rien-ne-change
#[test]
fn a_refused_start_changes_nothing() {
    let mut rig = Rig::new().with_beeps();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::Granted);

    rig.tap();

    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.beeps.attempts(), 0);
    assert!(rig.writer.texts().is_empty());
    assert!(rig.display.icons().is_empty());
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.menu_item(), "Démarrer la dictée");
    assert_eq!(rig.dictate.deadline(), None, "aucune dictée en cours");
}

// @spec dictee.refuser-sans-autorisation.accordee-ensuite
#[test]
fn once_the_permission_is_granted_the_next_tap_starts_a_dictation() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::Granted);
    rig.tap();
    rig.permissions
        .set(PermissionState::Granted, AccessibilityState::Granted);

    rig.tap();

    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.display.welcomes(), 1, "l'accueil n'est pas rouvert");
}

#[test]
fn permissions_are_not_read_to_stop_a_dictation() {
    let mut rig = Rig::new();
    rig.listening();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::NotGranted);

    rig.tap();

    assert_eq!(rig.engine.stops_ms(0), vec![0]);
    assert_eq!(rig.display.welcomes(), 0);
}
