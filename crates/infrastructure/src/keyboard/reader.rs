//! Lecture des lignes de `vox-clavier` : une ligne donne un message ou rien ; une ligne illisible est ignorée.

use crate::keyboard::contract::KeyMessage;
use crate::keyboard::translate::event_of;
use application::ports::KeyboardSignal;
use std::io::{BufRead, Read};
use std::sync::mpsc::Sender;

/// Longueur maximale d'une ligne lisible, en octets.
const MAX_LINE_BYTES: usize = 1_024;
/// Octets lus au plus d'une ligne : la limite, la fin de ligne, et un octet de plus pour voir qu'elle est dépassée.
const READ_BOUND: u64 = MAX_LINE_BYTES as u64 + 2;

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

/// La ligne suivante : `None` à la fin du flux, `Some(None)` pour une ligne illisible. Une ligne trop longue n'est
/// jamais gardée en entier en mémoire : au-delà de `MAX_LINE_BYTES`, le reste est sauté jusqu'à la fin de ligne.
fn next_line(input: &mut impl BufRead) -> Option<Option<KeyMessage>> {
    let mut bytes = Vec::new();
    match input
        .by_ref()
        .take(READ_BOUND)
        .read_until(b'\n', &mut bytes)
    {
        Ok(0) | Err(_) => None,
        Ok(_) if bytes.len() > MAX_LINE_BYTES + 1 => {
            if bytes.last() != Some(&b'\n') {
                skip_line(input);
            }
            Some(None)
        }
        Ok(_) => Some(serde_json::from_slice(&bytes).ok()),
    }
}

/// Saute le flux jusqu'après la prochaine fin de ligne, sans rien garder. Une erreur de lecture finit le saut : la
/// lecture suivante la retrouvera et finira le flux.
fn skip_line(input: &mut impl BufRead) {
    loop {
        let (consumed, found) = match input.fill_buf() {
            Ok([]) | Err(_) => return,
            Ok(buffer) => buffer
                .iter()
                .position(|b| *b == b'\n')
                .map_or((buffer.len(), false), |end| (end + 1, true)),
        };
        input.consume(consumed);
        if found {
            return;
        }
    }
}
