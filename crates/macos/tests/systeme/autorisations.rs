//! `SystemPermissions` : l'état des autorisations lu par macOS, traduit dans les mots du domaine. La lecture ne
//! demande rien à l'utilisateur.

use application::ports::PermissionsSource;
use domain::permission::{AccessibilityState, PermissionState};
use macos::permissions::{SystemPermissions, accessibility_permission, microphone_permission};
use objc2_av_foundation::AVAuthorizationStatus;

#[test]
fn the_microphone_status_of_macos_is_read_as_the_permission_state() {
    assert_eq!(
        microphone_permission(AVAuthorizationStatus::NotDetermined),
        PermissionState::NeverAsked
    );
    assert_eq!(
        microphone_permission(AVAuthorizationStatus::Denied),
        PermissionState::Refused
    );
    assert_eq!(
        microphone_permission(AVAuthorizationStatus::Authorized),
        PermissionState::Granted
    );
}

#[test]
fn a_microphone_restricted_by_the_mac_is_refused() {
    assert_eq!(
        microphone_permission(AVAuthorizationStatus::Restricted),
        PermissionState::Refused
    );
}

#[test]
fn an_unknown_microphone_status_is_refused() {
    assert_eq!(
        microphone_permission(AVAuthorizationStatus(42)),
        PermissionState::Refused
    );
}

#[test]
fn a_trusted_process_has_the_accessibility_permission() {
    assert_eq!(accessibility_permission(true), AccessibilityState::Granted);
    assert_eq!(
        accessibility_permission(false),
        AccessibilityState::NotGranted
    );
}

/// La lecture réelle auprès de macOS : elle répond sans rien demander et sans rien garder, deux lectures de suite
/// donnent le même état. L'état lu dépend des autorisations du Mac qui fait tourner le test : sa justesse est prouvée
/// par les traductions ci-dessus et, de bout en bout, au niveau 4 (dictée permise au lanceur de tests autorisé).
#[test]
fn the_permissions_are_read_from_macos_without_asking_and_without_keeping_them() {
    let first = SystemPermissions.current();
    let second = SystemPermissions.current();

    assert_eq!(first, second);
}
