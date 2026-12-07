//! Lecture des lignes de `vox-clavier` : une ligne donne un message ou rien ; une ligne illisible est ignorée.

use crate::keyboard::contract::KeyMessage;
use crate::keyboard::translate::event_of;
use application::ports::KeyboardSignal;
use std::io::BufRead;
use std::sync::mpsc::Sender;

/// Longueur maximale d'une ligne lisible, en octets.
const MAX_LINE_BYTES: usize = 1_024;

/// Lit les lignes jusqu'au message « prêt » : vrai s'il arrive, faux si le flux finit avant.
pub fn wait_ready(input: &mut impl BufRead) -> bool {
    while let Some(line) = next_line(input) {
        if matches!(line, Some(KeyMessage::Ready)) {
            return true;
        }
    }
    false
}

/// Transmet chaque événement lu, dans l'ordre, puis `Stopped` à la fin du flux. S'arrête aussi si personne n'écoute.
pub fn read_signals(mut input: impl BufRead, signals: &Sender<KeyboardSignal>) {
    while let Some(line) = next_line(&mut input) {
        if let Some(event) = line.as_ref().and_then(event_of)
            && signals.send(KeyboardSignal::Event(event)).is_err()
        {
            return;
        }
    }
    // Personne n'écoute plus : l'arrêt n'a plus de destinataire, rien à faire.
    signals.send(KeyboardSignal::Stopped).ok();
}

/// La ligne suivante : `None` à la fin du flux, `Some(None)` pour une ligne illisible.
fn next_line(input: &mut impl BufRead) -> Option<Option<KeyMessage>> {
    let mut bytes = Vec::new();
    match input.read_until(b'\n', &mut bytes) {
        Ok(0) | Err(_) => None,
        Ok(_) if bytes.len() > MAX_LINE_BYTES + 1 => Some(None),
        Ok(_) => Some(serde_json::from_slice(&bytes).ok()),
    }
}
