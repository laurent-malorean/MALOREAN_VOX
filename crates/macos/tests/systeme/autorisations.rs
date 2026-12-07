//! `SystemPermissions` : l'état des autorisations lu par macOS, traduit dans les mots du domaine. La lecture ne
//! demande rien à l'utilisateur.

use application::ports::PermissionsSource;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use macos::permissions::{SystemPermissions, accessibility_permission, microphone_permission};
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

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

/// La lecture réelle auprès de macOS : elle rend l'état que le test lit lui-même, sans passer par l'adaptateur
/// (`AVCaptureDevice` pour le micro, `AXIsProcessTrusted` pour l'accessibilité), sans rien demander et sans rien
/// garder. Une lecture qui rendrait un état fixe échoue sur tout Mac où cet état n'est pas celui du lanceur.
#[test]
fn the_permissions_are_read_from_macos_without_asking_and_without_keeping_them() {
    let read = SystemPermissions.current();

    assert_eq!(read, permissions_read_by_the_test());
    assert_eq!(SystemPermissions.current(), read);
}

// exception: unsafe_code — lecture témoin, faite par le test lui-même, de la constante d'AVFoundation et de AXIsProcessTrusted â revoir: 2027-03-01
#[expect(
    unsafe_code,
    reason = "lecture témoin de l'état réel des autorisations"
)]
fn permissions_read_by_the_test() -> Permissions {
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    // SAFETY : constante de chaîne d'AVFoundation, initialisée au chargement du cadre lié.
    let audio = unsafe { AVMediaTypeAudio }.expect("type de média audio d'AVFoundation");
    // SAFETY : méthode de classe sans état partagé ; fonction du système sans argument.
    let (status, trusted) = unsafe {
        (
            AVCaptureDevice::authorizationStatusForMediaType(audio),
            AXIsProcessTrusted(),
        )
    };
    Permissions {
        microphone: microphone_permission(status),
        accessibility: accessibility_permission(trusted),
    }
}
