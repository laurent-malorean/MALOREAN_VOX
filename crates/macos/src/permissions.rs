//! `SystemPermissions` : l'adaptateur du port de l'état des autorisations. Micro : état de `AVCaptureDevice` pour le
//! son ; accessibilité : `AXIsProcessTrusted`. Rien n'est demandé à l'utilisateur, rien n'est gardé : l'état est lu à
//! chaque appel.
// exception: unsafe_code — lecture d'une constante d'AVFoundation et appel de AXIsProcessTrusted (ApplicationServices), sans argument â revoir: 2027-03-01
#![expect(
    unsafe_code,
    reason = "constante d'AVFoundation et fonction C du système"
)]

use application::ports::PermissionsSource;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    /// Vrai si le processus a l'autorisation accessibilité ; ne demande rien.
    fn AXIsProcessTrusted() -> bool;
}

/// L'état de l'autorisation micro pour l'état que donne macOS. Un micro limité par le Mac (contrôle parental,
/// profil) ne peut pas être accordé par l'utilisateur : il compte comme refusé, comme un état inconnu.
#[must_use]
pub fn microphone_permission(status: AVAuthorizationStatus) -> PermissionState {
    match status {
        AVAuthorizationStatus::NotDetermined => PermissionState::NeverAsked,
        AVAuthorizationStatus::Authorized => PermissionState::Granted,
        _ => PermissionState::Refused,
    }
}

/// L'état de l'autorisation accessibilité pour la réponse de macOS (processus de confiance ou non).
#[must_use]
pub const fn accessibility_permission(trusted: bool) -> AccessibilityState {
    if trusted {
        AccessibilityState::Granted
    } else {
        AccessibilityState::NotGranted
    }
}

/// L'état des autorisations, lu auprès de macOS à chaque appel.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemPermissions;

impl PermissionsSource for SystemPermissions {
    fn current(&self) -> Permissions {
        // SAFETY : constante de chaîne d'AVFoundation, initialisée au chargement du cadre lié. Constante absente : état
        // illisible, lu comme jamais demandé (la dictée est alors refusée, jamais permise).
        let status = unsafe { AVMediaTypeAudio }
            .map_or(AVAuthorizationStatus::NotDetermined, |audio| unsafe {
                AVCaptureDevice::authorizationStatusForMediaType(audio)
            });
        Permissions {
            microphone: microphone_permission(status),
            // SAFETY : fonction du système sans argument ni état partagé.
            accessibility: accessibility_permission(unsafe { AXIsProcessTrusted() }),
        }
    }
}
