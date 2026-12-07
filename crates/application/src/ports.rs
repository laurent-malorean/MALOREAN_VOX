//! Ports vers le système, implémentés par les adaptateurs.

use domain::keyboard::KeyboardEvent;

/// Ce que transmet l'écoute du clavier : un événement, ou son arrêt. Un seul canal garde l'ordre entre les derniers
/// événements et l'arrêt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardSignal {
    /// Un événement du clavier.
    Event(KeyboardEvent),
    /// L'écoute du clavier s'est arrêtée.
    Stopped,
}
