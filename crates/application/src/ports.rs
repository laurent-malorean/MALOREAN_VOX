//! Ports vers le système, implémentés par les adaptateurs.

use domain::keyboard::KeyboardEvent;
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Ce que transmet l'écoute du clavier : un événement, ou son arrêt. Un seul canal garde l'ordre entre les derniers
/// événements et l'arrêt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardSignal {
    /// Un événement du clavier.
    Event(KeyboardEvent),
    /// L'écoute du clavier s'est arrêtée.
    Stopped,
}

/// L'écoute du clavier n'a pas pu démarrer (programme absent, autorisation accessibilité absente, arrêt avant d'être
/// prêt).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardUnavailable;

/// Port de l'écoute du clavier : les événements du clavier de tout le Mac.
pub trait KeyboardEvents {
    /// Démarre l'écoute du clavier et rend le canal de ses signaux.
    ///
    /// # Errors
    /// `KeyboardUnavailable` si l'écoute du clavier ne démarre pas.
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable>;
}

/// Port de la dictée : reçoit les demandes de bascule. Ne doit pas bloquer.
pub trait DictationToggle {
    /// Demande de bascule de la dictée.
    fn toggle(&self);
}

pub use domain::time::Moment;

/// Port de l'horloge : seul moyen de lire l'heure et d'attendre.
pub trait Clock {
    /// L'instant présent.
    fn now(&self) -> Moment;
    /// Attend `duration`.
    fn wait(&self, duration: Duration);
}
