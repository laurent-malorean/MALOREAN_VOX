//! `SystemPermissions` : l'adaptateur du port de l'état des autorisations. Micro : état de `AVCaptureDevice` pour le
//! son ; accessibilité : `AXIsProcessTrusted`. Rien n'est demandé à l'utilisateur, rien n'est gardé : l'état est lu à
//! chaque appel.
//!
//! `SystemPermissionRequester` : l'adaptateur du port de la demande d'accès au micro
//! (`AVCaptureDevice.requestAccess`), appelé seulement par le bouton « Autoriser le micro » de l'accueil.
// exception: unsafe_code — lecture d'une constante d'AVFoundation, appel de AXIsProcessTrusted (ApplicationServices), sans argument, et demande d'accès au micro par AVCaptureDevice — revoir: 2027-03-01
#![expect(
    unsafe_code,
    reason = "constante d'AVFoundation et fonction C du système"
)]

use application::ports::{MicrophoneAnswer, PermissionRequester, PermissionsSource};
use block2::RcBlock;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use objc2::runtime::Bool;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use std::sync::{Mutex, PoisonError};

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

/// L'état de l'autorisation micro pour la réponse de macOS à la demande d'accès (vrai : accordée).
#[must_use]
pub const fn microphone_answer(granted: bool) -> PermissionState {
    if granted {
        PermissionState::Granted
    } else {
        PermissionState::Refused
    }
}

/// La demande d'accès au micro, faite à macOS. macOS ne montre sa demande que si l'autorisation n'a jamais été
/// demandée ; sinon il répond aussitôt avec l'état présent.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemPermissionRequester;

impl PermissionRequester for SystemPermissionRequester {
    fn ask_microphone(&self, done: MicrophoneAnswer) {
        // SAFETY : constante de chaîne d'AVFoundation, initialisée au chargement du cadre lié.
        let Some(audio) = (unsafe { AVMediaTypeAudio }) else {
            // Constante absente : la demande ne peut pas être faite ; l'accès compte comme refusé (bouton « Ouvrir
            // les réglages du micro »), jamais comme accordé.
            done(PermissionState::Refused);
            return;
        };
        // Le bloc peut être appelé depuis n'importe quel fil ; `done` n'est appelé qu'une fois.
        let done = Mutex::new(Some(done));
        let handler = RcBlock::new(move |granted: Bool| {
            let answer = done.lock().unwrap_or_else(PoisonError::into_inner).take();
            if let Some(answer) = answer {
                answer(microphone_answer(granted.as_bool()));
            }
        });
        // SAFETY : type de média valide ; le bloc est copié par AVFoundation, qui le garde jusqu'à la réponse.
        unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &handler) };
    }
}
