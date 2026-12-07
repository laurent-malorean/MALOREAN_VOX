//! `WelcomeRequests` : la file d'entrée du cas d'usage `Welcome`. Les demandes qui touchent l'accueil y arrivent dans
//! l'ordre, et un seul fil les traite.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Weak};

/// Une entrée du cas d'usage `Welcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeInput {
    /// Le raccourci de dictée en vigueur a changé : remettre à jour la conclusion de l'accueil.
    Refresh,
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

    /// Le retour vers la file, qui ne la garde pas ouverte (donné aux réglages, que `Welcome` garde lui-même).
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
        if let Some(sender) = self.sender.upgrade() {
            post(&sender, WelcomeInput::Refresh);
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
