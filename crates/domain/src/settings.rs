//! Réglages de l'utilisateur (partiel : la fonction Réglages complétera ce module).

/// Identifiant d'un micro, donné par macOS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MicrophoneId(pub String);
