//! Cas d'usage `SwitchLaunchAtLogin` : inscrit ou retire l'application auprès de macOS pour qu'elle démarre à
//! l'ouverture de session, et montre l'état que macOS dit. Il tourne sur son propre fil : un service de macOS lent ne
//! gèle jamais la fenêtre. Les demandes (case cochée ou décochée, Réglages ouverts) arrivent dans une seule file et
//! sont traitées dans l'ordre.

use crate::ports::{
    LaunchAtLoginNotice, LaunchAtLoginRefused, LaunchAtLoginService, LaunchAtLoginView,
    SettingsDisplay,
};
use domain::settings::LaunchAtLogin;
use std::fmt;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

/// Une demande au cas d'usage `SwitchLaunchAtLogin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchAtLoginRequest {
    /// La case a été cochée (`On`) ou décochée (`Off`).
    Set(LaunchAtLogin),
    /// Les Réglages s'ouvrent : relire l'état que dit macOS.
    Refresh,
}

/// Le dernier état du lancement à l'ouverture de session dit par macOS, partagé entre le fil du lancement qui l'écrit
/// et le contenu des Réglages qui le lit.
type LastState = Arc<Mutex<LaunchAtLogin>>;

/// Envoie les demandes dans la file du lancement à l'ouverture de session. Ne bloque jamais.
#[derive(Debug, Clone)]
pub struct LaunchAtLoginRequests {
    sender: Sender<LaunchAtLoginRequest>,
    last: LastState,
}

/// La file que lit `SwitchLaunchAtLogin`.
#[derive(Debug)]
pub struct LaunchAtLoginQueue {
    receiver: Receiver<LaunchAtLoginRequest>,
    last: LastState,
}

impl LaunchAtLoginRequests {
    /// Une file neuve : l'envoyeur des demandes, et la file que lit `SwitchLaunchAtLogin`.
    #[must_use]
    pub fn channel() -> (Self, LaunchAtLoginQueue) {
        let (sender, receiver) = channel();
        let last = LastState::default();
        let queue = LaunchAtLoginQueue {
            receiver,
            last: Arc::clone(&last),
        };
        (Self { sender, last }, queue)
    }

    /// La case « Lancer à l'ouverture de session » cochée (`On`) ou décochée (`Off`).
    pub fn set(&self, wanted: LaunchAtLogin) {
        self.post(LaunchAtLoginRequest::Set(wanted));
    }

    /// Les Réglages s'ouvrent : relire l'état que dit macOS.
    pub fn refresh(&self) {
        self.post(LaunchAtLoginRequest::Refresh);
    }

    /// Le dernier état dit par macOS (non inscrite tant que rien n'a été lu).
    #[must_use]
    pub fn last_state(&self) -> LaunchAtLogin {
        *self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Pose `request` dans la file. Une file fermée veut dire que le fil du lancement est terminé (application qui
    /// quitte) : la demande n'a plus personne pour la traiter, elle est abandonnée volontairement.
    fn post(&self, request: LaunchAtLoginRequest) {
        match self.sender.send(request) {
            Ok(()) | Err(_) => {}
        }
    }
}

/// Le cas d'usage du lancement à l'ouverture de session.
pub struct SwitchLaunchAtLogin {
    service: Box<dyn LaunchAtLoginService + Send>,
    display: Box<dyn SettingsDisplay + Send>,
    queue: LaunchAtLoginQueue,
}

impl fmt::Debug for SwitchLaunchAtLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SwitchLaunchAtLogin")
            .field("queue", &self.queue)
            .finish_non_exhaustive()
    }
}

impl SwitchLaunchAtLogin {
    /// Le cas d'usage, avec le service de macOS, l'affichage des Réglages et la file de ses demandes.
    #[must_use]
    pub fn new(
        service: Box<dyn LaunchAtLoginService + Send>,
        display: Box<dyn SettingsDisplay + Send>,
        queue: LaunchAtLoginQueue,
    ) -> Self {
        Self {
            service,
            display,
            queue,
        }
    }

    /// Traite les demandes dans l'ordre, jusqu'à ce que plus personne ne puisse en poser. L'état de la case n'est
    /// montré que lorsque la file est vide après une demande traitée : deux clics rapides font les deux appels à
    /// macOS, dans l'ordre, et un seul affichage, le dernier.
    pub fn run(self) {
        let mut next = self.queue.receiver.recv().ok();
        while let Some(request) = next {
            let view = self.handle(request);
            next = self.queue.receiver.try_recv().ok();
            if next.is_none() {
                self.display.show_launch_at_login(view);
                next = self.queue.receiver.recv().ok();
            }
        }
    }

    /// Fait la demande auprès de macOS, puis relit l'état qu'il dit : il devient l'état de la case. Un état final
    /// contraire à la demande (refus, ou approbation demandée, qui compte comme non inscrite) donne le message
    /// d'activation ou de désactivation. Un refus alors que macOS dit déjà l'état voulu n'est pas un échec : aucun
    /// message (décision de la session principale).
    fn handle(&self, request: LaunchAtLoginRequest) -> LaunchAtLoginView {
        let (state, notice) = match request {
            LaunchAtLoginRequest::Refresh => (self.state_said_by_macos(), None),
            LaunchAtLoginRequest::Set(wanted) => {
                let outcome = match wanted {
                    LaunchAtLogin::On => self.service.register(),
                    LaunchAtLogin::Off => self.service.unregister(),
                };
                // Le refus lui-même ne décide de rien : seul l'état relu ensuite compte.
                match outcome {
                    Ok(()) | Err(LaunchAtLoginRefused) => {}
                }
                let state = self.state_said_by_macos();
                let failed = state != wanted;
                (state, failed.then_some(failure_notice(wanted)))
            }
        };
        *self
            .queue
            .last
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = state;
        LaunchAtLoginView { state, notice }
    }

    fn state_said_by_macos(&self) -> LaunchAtLogin {
        LaunchAtLogin::from_status(self.service.status())
    }
}

/// Le message d'une demande qui n'a pas abouti.
const fn failure_notice(wanted: LaunchAtLogin) -> LaunchAtLoginNotice {
    match wanted {
        LaunchAtLogin::On => LaunchAtLoginNotice::EnableFailed,
        LaunchAtLogin::Off => LaunchAtLoginNotice::DisableFailed,
    }
}
