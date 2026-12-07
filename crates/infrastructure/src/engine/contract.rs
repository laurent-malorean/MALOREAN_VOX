//! Messages de `vox-moteur` (sortie standard, une ligne JSON par message, UTF-8) : source unique du contrat, que le
//! programme Swift suit. Les champs inconnus sont tolérés ; tout le reste doit avoir le bon type.

use crate::bounded_lines::json_message;
use domain::dictation::{EngineEvent, MicLevel};
use domain::settings::{DictationLanguage, Microphone, MicrophoneId, TranscribableLanguage};
use serde::{Deserialize, Serialize};

/// Un message de `vox-moteur`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum EngineMessage {
    /// Le modèle de la langue de dictée se télécharge.
    Preparing,
    /// Téléchargement du modèle impossible.
    PreparationFailed,
    /// Aucun micro à ouvrir au démarrage.
    NoMicrophone,
    /// Le micro ouvert.
    MicrophoneOpened {
        /// Identifiant du micro, donné par macOS.
        id: String,
    },
    /// Début de l'écoute.
    Listening,
    /// Texte provisoire : remplace le précédent, vide compris.
    Provisional {
        /// Le texte, point de code pour point de code.
        text: String,
    },
    /// Texte fixé.
    Fixed {
        /// Le texte, point de code pour point de code.
        text: String,
    },
    /// Niveau du micro, environ dix fois par seconde.
    Level {
        /// De 0 à 1 ; ramené à la borne la plus proche au-delà.
        value: f32,
    },
    /// Toute autre panne.
    Failed {
        /// Raison, pour le journal de développement seulement ; jamais montrée.
        reason: String,
    },
    /// Fin : toujours le dernier message.
    Ended,
}

impl From<EngineMessage> for EngineEvent {
    fn from(message: EngineMessage) -> Self {
        match message {
            EngineMessage::Preparing => Self::Preparing,
            EngineMessage::PreparationFailed => Self::PreparationFailed,
            EngineMessage::NoMicrophone => Self::NoMicrophone,
            EngineMessage::MicrophoneOpened { id } => Self::MicrophoneOpened(MicrophoneId(id)),
            EngineMessage::Listening => Self::Listening,
            EngineMessage::Provisional { text } => Self::Provisional(text),
            EngineMessage::Fixed { text } => Self::Fixed(text),
            EngineMessage::Level { value } => Self::Level(MicLevel::new(value)),
            EngineMessage::Failed { reason: _ } => Self::Failed,
            EngineMessage::Ended => Self::Ended,
        }
    }
}

/// Le message d'une ligne, traduit en événement du moteur de dictée ; `None` pour une ligne illisible.
#[must_use]
pub fn parse_line(line: &str) -> Option<EngineEvent> {
    parse_bytes(line.as_bytes())
}

/// Comme `parse_line`, pour une ligne lue telle quelle : une ligne qui n'est pas en UTF-8 est illisible.
#[must_use]
pub fn parse_bytes(line: &[u8]) -> Option<EngineEvent> {
    json_message::<EngineMessage>(line).map(EngineEvent::from)
}

/// Réponse de `vox-moteur microphones` : une ligne, puis fin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrophonesReply {
    /// Les micros branchés.
    pub microphones: Vec<MicrophoneEntry>,
}

/// Un micro branché, dans la réponse de `vox-moteur microphones`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicrophoneEntry {
    /// Identifiant du micro, donné par macOS.
    pub id: String,
    /// Nom du micro, pour les Réglages ; vide s'il manque.
    #[serde(default)]
    pub name: String,
}

/// Les micros (identifiant et nom) d'une réponse de `vox-moteur microphones` ; `None` pour une réponse illisible.
#[must_use]
pub fn parse_microphones(line: &[u8]) -> Option<Vec<Microphone>> {
    let reply = json_message::<MicrophonesReply>(line)?;
    Some(
        reply
            .microphones
            .into_iter()
            .map(|entry| Microphone {
                id: MicrophoneId(entry.id),
                name: entry.name,
            })
            .collect(),
    )
}

/// Réponse de `vox-moteur languages` : une ligne, puis fin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesReply {
    /// Les langues que macOS sait transcrire.
    pub languages: Vec<LanguageEntry>,
}

/// Une langue que macOS sait transcrire, dans la réponse de `vox-moteur languages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageEntry {
    /// Identifiant BCP 47 de la langue (`fr-FR`).
    pub id: String,
    /// Nom de la langue dans sa propre langue, première lettre en capitale (« Français (France) »).
    pub name: String,
}

/// Les langues d'une réponse de `vox-moteur languages` ; `None` pour une réponse illisible.
#[must_use]
pub fn parse_languages(line: &[u8]) -> Option<Vec<TranscribableLanguage>> {
    let reply = json_message::<LanguagesReply>(line)?;
    Some(
        reply
            .languages
            .into_iter()
            .map(|entry| TranscribableLanguage {
                language: DictationLanguage(entry.id),
                name: entry.name,
            })
            .collect(),
    )
}
