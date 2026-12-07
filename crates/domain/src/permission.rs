//! Autorisations de macOS demandées pour dicter (règle `autorisation.requise-pour-dicter`).

/// État d'une autorisation que macOS sait distinguer : jamais demandée, refusée, accordée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionState {
    /// macOS ne l'a jamais demandée à l'utilisateur.
    NeverAsked,
    /// L'utilisateur l'a refusée.
    Refused,
    /// L'utilisateur l'a accordée.
    Granted,
}

/// État de l'autorisation accessibilité : macOS ne distingue pas jamais demandée et refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessibilityState {
    /// Jamais demandée ou refusée.
    NotGranted,
    /// Accordée.
    Granted,
}

/// Les autorisations dont une dictée a besoin, lues au moment de la demande, jamais gardées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions {
    /// Autorisation micro.
    pub microphone: PermissionState,
    /// Autorisation accessibilité.
    pub accessibility: AccessibilityState,
}

/// Règle `autorisation.requise-pour-dicter` : une dictée ne démarre que si les autorisations
/// micro et accessibilité sont accordées. Seule implémentation de la règle.
#[must_use]
pub fn may_dictate(permissions: &Permissions) -> bool {
    permissions.microphone == PermissionState::Granted
        && permissions.accessibility == AccessibilityState::Granted
}
