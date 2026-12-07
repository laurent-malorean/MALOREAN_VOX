//! `ShortcutRequests` : la file d'entrée du cas d'usage `WatchShortcut`. Les événements du clavier et les demandes du
//! contrôle « Raccourci » des Réglages (attendre un geste, annuler l'attente, rétablir le raccourci par défaut) et
//! les demandes de mise en route de l'écoute du clavier y arrivent dans l'ordre, et un seul fil les traite.

use crate::ports::{KeyboardSignal, KeyboardUnavailable};
use domain::keyboard::KeyTime;
use std::fmt;
use std::sync::mpsc::{Receiver, Sender, channel};

/// La réponse à une demande de mise en route de l'écoute du clavier, appelée une seule fois : `Ok(())` si l'écoute du
/// clavier tourne après la demande, `Err(KeyboardUnavailable)` sinon.
pub type ListeningDone = Box<dyn FnOnce(Result<(), KeyboardUnavailable>) + Send>;

/// Une entrée du cas d'usage `WatchShortcut`.
pub enum ShortcutInput {
    /// Mettre en route l'écoute du clavier si elle ne tourne pas ; la réponse passe par `ListeningDone`.
    StartListening(ListeningDone),
    /// Un signal de l'écoute du clavier.
    Keyboard(KeyboardSignal),
    /// Le contrôle « Raccourci » attend un geste, commencé à l'heure `since` (heure de l'événement qui l'a demandé,
    /// même base de temps que l'écoute du clavier).
    BeginCapture {
        /// L'heure du début de l'attente : les événements jusqu'à elle ne font pas de geste.
        since: KeyTime,
    },
    /// Fin de l'attente sans choix : second clic, clic ailleurs, perte du premier plan, fermeture des Réglages.
    CancelCapture,
    /// « Rétablir le raccourci par défaut ».
    RestoreDefault,
}

impl fmt::Debug for ShortcutInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StartListening(_) => f.write_str("StartListening"),
            Self::Keyboard(signal) => f.debug_tuple("Keyboard").field(signal).finish(),
            Self::BeginCapture { since } => f
                .debug_struct("BeginCapture")
                .field("since", since)
                .finish(),
            Self::CancelCapture => f.write_str("CancelCapture"),
            Self::RestoreDefault => f.write_str("RestoreDefault"),
        }
    }
}

/// Envoie les entrées dans la file du raccourci. Ne bloque jamais.
#[derive(Debug, Clone)]
pub struct ShortcutRequests {
    sender: Sender<ShortcutInput>,
}

impl ShortcutRequests {
    /// Une file neuve : l'envoyeur des entrées, et la file que lit `WatchShortcut`.
    #[must_use]
    pub fn channel() -> (Self, Receiver<ShortcutInput>) {
        let (sender, receiver) = channel();
        (Self { sender }, receiver)
    }

    /// Clic ou Espace sur le contrôle « Raccourci » : attendre un geste depuis l'heure `since`.
    pub fn begin_capture(&self, since: KeyTime) {
        self.post(ShortcutInput::BeginCapture { since });
    }

    /// Fin de l'attente sans choix.
    pub fn cancel_capture(&self) {
        self.post(ShortcutInput::CancelCapture);
    }

    /// « Rétablir le raccourci par défaut ».
    pub fn restore_default(&self) {
        self.post(ShortcutInput::RestoreDefault);
    }

    /// Mettre en route l'écoute du clavier si elle ne tourne pas ; `done` reçoit la réponse, une seule fois.
    pub fn start_listening(&self, done: ListeningDone) {
        self.post(ShortcutInput::StartListening(done));
    }

    /// Un signal de l'écoute du clavier, transmis dans l'ordre de son arrivée.
    pub fn keyboard(&self, signal: KeyboardSignal) {
        self.post(ShortcutInput::Keyboard(signal));
    }

    /// Pose `input` dans la file. Une file fermée veut dire que le fil du raccourci est terminé (application qui
    /// quitte, ou écoute du clavier abandonnée) : l'entrée n'a plus personne pour la traiter, elle est abandonnée
    /// volontairement.
    fn post(&self, input: ShortcutInput) {
        match self.sender.send(input) {
            Ok(()) | Err(_) => {}
        }
    }
}
