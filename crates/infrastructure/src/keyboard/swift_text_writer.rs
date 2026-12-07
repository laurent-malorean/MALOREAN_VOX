//! `SwiftTextWriter`, adaptateur de l'écrivain : confie le texte prêt à être tapé à `vox-clavier`, par le
//! `KeyboardLink` de l'écoute du clavier. Ne bloque jamais : la ligne part sur un fil d'envoi dédié.

use crate::keyboard::link::KeyboardLink;
use application::ports::{TextWriter, WriteDone};
use domain::writing::TextToWrite;

/// Écrivain par `vox-clavier`.
#[derive(Debug, Clone)]
pub struct SwiftTextWriter {
    link: KeyboardLink,
}

impl SwiftTextWriter {
    /// Écrivain qui passe par `link`.
    #[must_use]
    pub fn with_link(link: KeyboardLink) -> Self {
        Self { link }
    }
}

impl TextWriter for SwiftTextWriter {
    /// Écrit `text` ; `done` reçoit le résultat, une fois, depuis n'importe quel fil.
    fn write(&self, text: TextToWrite, done: WriteDone) {
        self.link.type_text(text.as_str(), done);
    }
}
