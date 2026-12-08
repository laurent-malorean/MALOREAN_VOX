//! `SwiftTextWriter`, adaptateur de l'écrivain : confie le texte prêt à être tapé à `vox-clavier`, par le
//! `KeyboardLink` de l'écoute du clavier. Ne bloque jamais : la ligne part sur un fil d'envoi dédié. L'ordre d'arrêt
//! d'une écriture expirée lance un minuteur de `STOP_CONFIRM_TIMEOUT` sur un fil court : sans confirmation à
//! l'échéance, le lancement est terminé de force (règle `ecriture.jamais-apres-expiration`).

use crate::keyboard::link::{KeyboardLink, StopOrder};
use application::ports::{Clock, TextWriter, WriteDone};
use domain::writing::{STOP_CONFIRM_TIMEOUT, TextToWrite};
use std::sync::Arc;
use std::thread;

/// Horloge partagée entre l'écrivain et ses minuteurs.
pub type SharedClock = Arc<dyn Clock + Send + Sync>;

/// Écrivain par `vox-clavier`.
#[derive(Clone)]
pub struct SwiftTextWriter {
    link: KeyboardLink,
    clock: SharedClock,
}

impl std::fmt::Debug for SwiftTextWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SwiftTextWriter")
            .field("link", &self.link)
            .finish_non_exhaustive()
    }
}

impl SwiftTextWriter {
    /// Écrivain qui passe par `link` et compte le délai de confirmation sur `clock`.
    #[must_use]
    pub fn with_link(link: KeyboardLink, clock: SharedClock) -> Self {
        Self { link, clock }
    }
}

impl TextWriter for SwiftTextWriter {
    /// Écrit `text` ; `done` reçoit le résultat, une fois, depuis n'importe quel fil.
    fn write(&self, text: TextToWrite, done: WriteDone) {
        self.link.type_text(text.as_str(), done);
    }

    /// Arrête la dernière écriture si elle n'a pas répondu ; si l'ordre `stop` est parti, termine de force son
    /// lancement `STOP_CONFIRM_TIMEOUT` plus tard, sauf confirmation avant.
    fn stop_expired(&self) {
        if self.link.stop_expired(self.clock.now()) != StopOrder::Sent {
            return;
        }
        let link = self.link.clone();
        let clock = Arc::clone(&self.clock);
        thread::spawn(move || {
            clock.wait(STOP_CONFIRM_TIMEOUT);
            link.end_unconfirmed(clock.now());
        });
    }
}
