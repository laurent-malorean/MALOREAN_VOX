//! `WelcomeRequests` : la file d'entrée du cas d'usage `Welcome`. Les demandes qui touchent l'accueil (ouverture,
//! clics sur ses boutons, raccourci de dictée changé) et les réponses qui lui reviennent (demande d'accès au micro,
//! mise en route de l'écoute du clavier) y arrivent dans l'ordre, et un seul fil les traite.

use crate::ports::KeyboardUnavailable;
use domain::permission::PermissionState;
use domain::welcome::WelcomeButton;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Weak};

/// Une entrée du cas d'usage `Welcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeInput {
    /// Ouvrir l'accueil (demande de dictée refusée, entrée « Accueil » du menu de l'icône).
    Open,
    /// Le raccourci de dictée en vigueur a changé : remettre à jour la conclusion de l'accueil.
    Refresh,
    /// Un clic sur un bouton de l'accueil ou de la section « Autorisations » des Réglages.
    Press(WelcomeButton),
    /// Les Réglages viennent de s'ouvrir : relire macOS une fois, même quand tout est accordé.
    SettingsOpened,
    /// La réponse de macOS à la demande d'accès au micro.
    MicrophoneAnswered(PermissionState),
    /// La réponse à la demande de mise en route de l'écoute du clavier.
    KeyboardOutcome(Result<(), KeyboardUnavailable>),
    /// L'heure avance (échéance du suivi des autorisations).
    Tick,
}

/// Envoie les demandes dans la file de l'accueil. Ne bloque jamais. La file se ferme quand la dernière copie
/// disparaît.
#[derive(Debug, Clone)]
pub struct WelcomeRequests {
    sender: Arc<Sender<WelcomeInput>>,
}

impl WelcomeRequests {
    /// Une file neuve : l'envoyeur des demandes, et la file que lit le cas d'usage `Welcome`.
    #[must_use]
    pub fn channel() -> (Self, Receiver<WelcomeInput>) {
        let (sender, receiver) = channel();
        (
            Self {
                sender: Arc::new(sender),
            },
            receiver,
        )
    }

    /// Ouvrir l'accueil.
    pub fn open(&self) {
        post(&self.sender, WelcomeInput::Open);
    }

    /// Un clic sur `button` dans l'accueil.
    pub fn press(&self, button: WelcomeButton) {
        post(&self.sender, WelcomeInput::Press(button));
    }

    /// Le retour vers la file, qui ne la garde pas ouverte (donné aux réglages, que `Welcome` garde lui-même, et aux
    /// réponses attendues par `Welcome`).
    #[must_use]
    pub fn feedback(&self) -> WelcomeFeedback {
        WelcomeFeedback {
            sender: Arc::downgrade(&self.sender),
        }
    }
}

/// Retour vers la file de l'accueil, qui ne la garde pas ouverte : une fois toutes les copies de `WelcomeRequests`
/// disparues, il ne pose plus rien.
#[derive(Debug, Clone)]
pub struct WelcomeFeedback {
    sender: Weak<Sender<WelcomeInput>>,
}

impl WelcomeFeedback {
    /// Le raccourci de dictée en vigueur a changé, tant qu'une copie de `WelcomeRequests` existe.
    pub fn refresh(&self) {
        self.post(WelcomeInput::Refresh);
    }

    /// Les Réglages viennent de s'ouvrir, tant qu'une copie de `WelcomeRequests` existe.
    pub fn settings_opened(&self) {
        self.post(WelcomeInput::SettingsOpened);
    }

    /// Pose `input` dans la file, tant qu'une copie de `WelcomeRequests` existe.
    pub(crate) fn post(&self, input: WelcomeInput) {
        if let Some(sender) = self.sender.upgrade() {
            post(&sender, input);
        }
    }
}

/// Pose `input` dans la file. Une file fermée veut dire que le fil de l'accueil est terminé (application qui quitte) :
/// l'entrée n'a plus personne pour la traiter, elle est abandonnée volontairement.
fn post(sender: &Sender<WelcomeInput>, input: WelcomeInput) {
    match sender.send(input) {
        Ok(()) | Err(_) => {}
    }
}
