//! Lecture des lignes de `vox-moteur` : une ligne donne un événement ou rien ; une ligne illisible est ignorée.

use crate::bounded_lines::{Line, next_line};
use crate::engine::contract::parse_bytes;
use application::ports::EngineSink;
use domain::dictation::EngineSignal;
use std::io::BufRead;

/// Longueur maximale d'une ligne lisible, en octets ; au-delà, la ligne est ignorée.
pub const MAX_LINE_BYTES: usize = 64 * 1_024;

/// Transmet chaque événement lu, dans l'ordre, puis `EngineSignal::Closed` une fois, à la fin du flux.
pub fn read_engine(mut input: impl BufRead, mut sink: EngineSink) {
    while let Some(line) = next_line(&mut input, MAX_LINE_BYTES) {
        if let Line::Bytes(bytes) = line
            && let Some(event) = parse_bytes(&bytes)
        {
            sink(EngineSignal::Event(event));
        }
    }
    sink(EngineSignal::Closed);
}
