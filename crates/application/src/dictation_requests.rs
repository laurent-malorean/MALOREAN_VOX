//! `DictationRequests` : la file d'entrée du cas d'usage `Dictate`. Les demandes de l'utilisateur (raccourci de
//! dictée, menu de l'icône), les signaux du moteur de dictée et la fin de l'écriture y arrivent dans l'ordre, et un
//! seul fil les traite.

use crate::ports::DictationToggle;
use domain::dictation::{EngineSignal, Request, SessionId};
use domain::writing::WriteOutcome;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Weak};

/// Une entrée du cas d'usage `Dictate`.
#[derive(Debug, Clone, PartialEq)]
pub enum DictationInput {
    /// Une demande de l'utilisateur.
    Request(Request),
    /// Un signal du moteur de dictée de cette dictée.
    Engine(SessionId, EngineSignal),
    /// L'écriture du texte reconnu de cette dictée est finie, avec ce résultat.
    Written(SessionId, WriteOutcome),
    /// L'heure avance (délais échus).
    Tick,
}

/// Envoie les demandes de l'utilisateur dans la file de la dictée. Ne bloque jamais. Le même objet (ou ses copies)
/// sert au raccourci de dictée et au menu de l'icône ; la file se ferme quand la dernière copie disparaît et que plus
/// rien n'est en cours (application qui quitte).
#[derive(Debug, Clone)]
pub struct DictationRequests {
    sender: Arc<Sender<DictationInput>>,
}

impl DictationRequests {
    /// Une file neuve : l'envoyeur des demandes, et la file que lit `Dictate::run`.
    #[must_use]
    pub fn channel() -> (Self, Receiver<DictationInput>) {
        let (sender, receiver) = channel();
        (
            Self {
                sender: Arc::new(sender),
            },
            receiver,
        )
    }

    /// « Démarrer la dictée » dans le menu de l'icône.
    pub fn start(&self) {
        post(&self.sender, DictationInput::Request(Request::Start));
    }

    /// « Arrêter la dictée » dans le menu de l'icône.
    pub fn stop(&self) {
        post(&self.sender, DictationInput::Request(Request::Stop));
    }

    /// « Réglages… » dans le menu de l'icône.
    pub fn open_settings(&self) {
        post(&self.sender, DictationInput::Request(Request::OpenSettings));
    }

    /// « Accueil » dans le menu de l'icône.
    pub fn open_welcome(&self) {
        post(&self.sender, DictationInput::Request(Request::OpenWelcome));
    }

    /// « Quitter » dans le menu de l'icône.
    pub fn quit(&self) {
        post(&self.sender, DictationInput::Request(Request::Quit));
    }

    /// Le retour vers la file, donné à `Dictate` pour les signaux du moteur de dictée et la fin de l'écriture. Il ne
    /// garde pas la file ouverte.
    #[must_use]
    pub fn feedback(&self) -> Feedback {
        Feedback {
            sender: Arc::downgrade(&self.sender),
        }
    }
}

impl DictationToggle for DictationRequests {
    fn toggle(&self) {
        post(&self.sender, DictationInput::Request(Request::Toggle));
    }
}

/// Retour vers la file de la dictée, qui ne la garde pas ouverte : une fois toutes les copies de
/// `DictationRequests` disparues, il ne donne plus d'envoyeur.
#[derive(Debug, Clone)]
pub struct Feedback {
    sender: Weak<Sender<DictationInput>>,
}

impl Feedback {
    /// Un envoyeur vers la file, tant qu'une copie de `DictationRequests` existe.
    #[must_use]
    pub fn sender(&self) -> Option<Sender<DictationInput>> {
        self.sender.upgrade().map(|sender| Sender::clone(&sender))
    }
}

/// Pose `input` dans la file. Une file fermée veut dire que le fil de la dictée est terminé (application qui quitte) :
/// l'entrée n'a plus personne pour la traiter, elle est abandonnée volontairement.
pub(crate) fn post(sender: &Sender<DictationInput>, input: DictationInput) {
    match sender.send(input) {
        Ok(()) | Err(_) => {}
    }
}
