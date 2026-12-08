//! Lecture des lignes de `vox-clavier` : une ligne donne un message ou rien ; une ligne illisible est ignorée.

use crate::bounded_lines::{self, Line};
use crate::keyboard::contract::KeyMessage;
use crate::keyboard::link::{Generation, KeyboardLink};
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

/// Transmet chaque événement lu, dans l'ordre, puis `Stopped` à la fin du flux. Une réponse `typed` finit
/// l'écriture qu'elle désigne, une réponse `stopped` confirme son arrêt, dans le lancement `generation` ; ni l'une ni
/// l'autre n'est jamais un événement. À la fin du flux, les
/// écritures en attente du lancement échouent avant `Stopped`. S'arrête aussi si personne n'écoute : ses écritures en
/// attente échouent alors aussi, car plus rien ne lira leur réponse.
pub fn read_signals(
    mut input: impl BufRead,
    signals: &Sender<KeyboardSignal>,
    link: &KeyboardLink,
    generation: Generation,
) {
    while let Some(line) = next_line(&mut input) {
        match line {
            Some(KeyMessage::Typed { id, outcome }) => {
                link.complete(generation, id, outcome.into())
            }
            Some(KeyMessage::Stopped { id }) => link.stopped(generation, id),
            Some(message) => {
                if let Some(event) = event_of(&message)
                    && signals.send(KeyboardSignal::Event(event)).is_err()
                {
                    link.fail_generation(generation);
                    return;
                }
            }
            None => {}
        }
    }
    link.fail_generation(generation);
    // Personne n'écoute plus : l'arrêt n'a plus de destinataire, rien à faire.
    signals.send(KeyboardSignal::Stopped).ok();
}

/// La ligne suivante : `None` à la fin du flux, `Some(None)` pour une ligne illisible.
fn next_line(input: &mut impl BufRead) -> Option<Option<KeyMessage>> {
    match bounded_lines::next_line(input, MAX_LINE_BYTES)? {
        Line::TooLong => Some(None),
        Line::Bytes(bytes) => Some(bounded_lines::json_message(&bytes)),
    }
}
