//! Réglages de l'utilisateur (partiel : la fonction Réglages complétera ce module).

/// Identifiant d'un micro, donné par macOS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MicrophoneId(pub String);

/// Réglage des bips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Beeps {
    /// Un bip au début de l'écoute et à chaque fin de dictée.
    On,
    /// Aucun bip (réglage par défaut).
    #[default]
    Off,
}

/// Micro choisi dans les Réglages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum MicrophoneChoice {
    /// Le micro par défaut de macOS, ouvert par le moteur de dictée sans identifiant.
    #[default]
    MacDefault,
    /// Un micro choisi, gardé même débranché.
    Chosen(MicrophoneId),
}

/// Langue de dictée (code de langue, par exemple `fr-FR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictationLanguage(pub String);

/// Les choix de l'utilisateur.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// Bips de début et de fin.
    pub beeps: Beeps,
    /// Micro choisi.
    pub microphone: MicrophoneChoice,
    /// Langue de dictée ; `None` : celle du Mac, résolue par le moteur de dictée.
    pub dictation_language: Option<DictationLanguage>,
}

/// Le micro à donner au moteur de dictée : le micro choisi s'il est branché ; sinon `None`,
/// et le moteur de dictée ouvre le micro de macOS. Seule implémentation de ce remplacement.
#[must_use]
pub fn microphone_to_open(
    choice: &MicrophoneChoice,
    connected: &[MicrophoneId],
) -> Option<MicrophoneId> {
    match choice {
        MicrophoneChoice::Chosen(chosen) if connected.contains(chosen) => Some(chosen.clone()),
        MicrophoneChoice::Chosen(_) | MicrophoneChoice::MacDefault => None,
    }
}
