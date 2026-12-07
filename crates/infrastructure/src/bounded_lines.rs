//! Lecture ligne à ligne bornée de la sortie d'un programme Swift : une ligne trop longue n'est jamais gardée en
//! entier en mémoire, et la lecture continue après elle ; chaque ligne lisible est un objet JSON.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::io::{BufRead, Read};

/// Une ligne lue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// Les octets de la ligne, fin de ligne comprise s'il y en a une.
    Bytes(Vec<u8>),
    /// Une ligne plus longue que la limite : sautée jusqu'à sa fin de ligne.
    TooLong,
}

/// La ligne suivante, d'au plus `max_bytes` octets hors fin de ligne : `None` à la fin du flux (ou à une erreur de
/// lecture, qui finit le flux).
pub fn next_line(input: &mut impl BufRead, max_bytes: usize) -> Option<Line> {
    // La limite, la fin de ligne, et un octet de plus pour voir qu'elle est dépassée.
    let read_bound = u64::try_from(max_bytes).map_or(u64::MAX, |max| max.saturating_add(2));
    let mut bytes = Vec::new();
    match input
        .by_ref()
        .take(read_bound)
        .read_until(b'\n', &mut bytes)
    {
        Ok(0) | Err(_) => None,
        Ok(_) if bytes.len() > max_bytes + 1 => {
            if bytes.last() != Some(&b'\n') {
                skip_line(input);
            }
            Some(Line::TooLong)
        }
        Ok(_) => Some(Line::Bytes(bytes)),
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

/// Le message d'une ligne JSON, qui doit être un objet : la forme en liste, que `serde` accepte aussi pour un
/// message à étiquette (`["listening"]`), est hors contrat. `None` pour une ligne illisible.
#[must_use]
pub fn json_message<T: DeserializeOwned>(line: &[u8]) -> Option<T> {
    let object: Map<String, Value> = serde_json::from_slice(line).ok()?;
    serde_json::from_value(Value::Object(object)).ok()
}
