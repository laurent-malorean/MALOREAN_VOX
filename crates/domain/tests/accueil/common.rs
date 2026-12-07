//! Appui des tests de l'accueil : autorisations, instants et raccourcis de dictée, écrits brièvement.

use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::shortcut::DictationShortcut;
use domain::time::Moment;

pub(crate) const fn permissions(
    microphone: PermissionState,
    accessibility: AccessibilityState,
) -> Permissions {
    Permissions {
        microphone,
        accessibility,
    }
}

/// Les deux autorisations accordées.
pub(crate) const ALL_GRANTED: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::Granted);

/// Micro jamais demandé, accessibilité non accordée : première installation.
pub(crate) const NOTHING_GRANTED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted);

/// Micro accordé, accessibilité non accordée.
pub(crate) const MICROPHONE_ONLY: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::NotGranted);

/// L'instant `seconds` s de l'horloge de test.
pub(crate) const fn second(seconds: u64) -> Moment {
    Moment::from_millis(seconds * 1000)
}

/// L'instant `millis` ms de l'horloge de test.
pub(crate) const fn millis(millis: u64) -> Moment {
    Moment::from_millis(millis)
}

/// Le raccourci de dictée écrit `text` comme dans le fichier des réglages.
pub(crate) fn shortcut(text: &str) -> DictationShortcut {
    DictationShortcut::from_stored(text).expect(text)
}
