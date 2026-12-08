//! `KeyboardLink` : envoi des commandes `type` au lancement en cours, réponses rangées par lancement.

use crate::support::{channel_input, done, next_line, no_outcome, outcome};
use domain::writing::WriteOutcome;
use infrastructure::keyboard::link::{KeyboardLink, MAX_COMMAND_BYTES};
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender, channel};

#[test]
fn the_type_command_is_sent_with_the_text_as_is_and_numbers_from_one() {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    link.attach(input, crate::support::no_ending());
    let (first, _) = done();
    let (second, _) = done();
    link.type_text("Ça « va » 🎉 \"oui\" ", first);
    link.type_text("Merci. ", second);
    assert_eq!(
        next_line(&received),
        "{\"type\":\"type\",\"id\":1,\"text\":\"Ça « va » 🎉 \\\"oui\\\" \"}\n"
    );
    assert_eq!(
        next_line(&received),
        "{\"type\":\"type\",\"id\":2,\"text\":\"Merci. \"}\n"
    );
}

#[test]
fn the_reply_of_the_program_gives_the_outcome_once() {
    let link = KeyboardLink::default();
    let (input, _received) = channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (first, first_outcome) = done();
    let (second, second_outcome) = done();
    link.type_text("Bonjour. ", first);
    link.type_text("Merci. ", second);
    link.complete(generation, 2, WriteOutcome::SecureInput);
    link.complete(generation, 1, WriteOutcome::Written);
    link.complete(generation, 1, WriteOutcome::Failed);
    assert_eq!(outcome(&first_outcome), WriteOutcome::Written);
    assert_eq!(outcome(&second_outcome), WriteOutcome::SecureInput);
    assert!(no_outcome(&first_outcome), "une seule réponse par écriture");
}

#[test]
fn a_reply_to_an_unknown_number_changes_nothing() {
    let link = KeyboardLink::default();
    let (input, _received) = channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (pending, pending_outcome) = done();
    link.type_text("Bonjour. ", pending);
    link.complete(generation, 2, WriteOutcome::Written);
    assert!(no_outcome(&pending_outcome));
    link.complete(generation, 1, WriteOutcome::Written);
    assert_eq!(outcome(&pending_outcome), WriteOutcome::Written);
}

#[test]
fn writing_without_a_program_fails_at_once() {
    let link = KeyboardLink::default();
    let (writing, writing_outcome) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(writing_outcome.try_recv(), Ok(WriteOutcome::Failed));
}

#[test]
fn writing_after_detach_fails_and_sends_nothing() {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    link.attach(input, crate::support::no_ending());
    link.detach();
    let (writing, writing_outcome) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(writing_outcome.try_recv(), Ok(WriteOutcome::Failed));
    assert!(
        received.recv_timeout(crate::support::ARRIVAL).is_err(),
        "rien n'est envoyé, et l'entrée est fermée"
    );
}

#[test]
fn the_end_of_the_program_fails_its_pending_writes_and_the_next_ones() {
    let link = KeyboardLink::default();
    let (input, _received) = channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (pending, pending_outcome) = done();
    link.type_text("Bonjour. ", pending);
    link.fail_generation(generation);
    assert_eq!(outcome(&pending_outcome), WriteOutcome::Failed);
    let (next, next_outcome) = done();
    link.type_text("Merci. ", next);
    assert_eq!(next_outcome.try_recv(), Ok(WriteOutcome::Failed));
}

#[test]
fn the_end_or_a_reply_of_a_previous_program_does_not_touch_the_new_one() {
    let link = KeyboardLink::default();
    let (old_input, old_received) = channel_input();
    let old = link.attach(old_input, crate::support::no_ending());
    let (new_input, new_received) = channel_input();
    let new = link.attach(new_input, crate::support::no_ending());
    assert_ne!(old, new);
    let (writing, writing_outcome) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(
        next_line(&new_received),
        "{\"type\":\"type\",\"id\":1,\"text\":\"Bonjour. \"}\n"
    );
    assert!(
        old_received.try_recv().is_err(),
        "rien n'est envoyé à l'ancien programme"
    );
    link.complete(old, 1, WriteOutcome::Failed);
    link.fail_generation(old);
    assert!(no_outcome(&writing_outcome));
    let (next, next_outcome) = done();
    link.type_text("Merci. ", next);
    assert!(
        no_outcome(&next_outcome),
        "le nouveau programme reste attaché"
    );
    link.complete(new, 1, WriteOutcome::Written);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Written);
}

/// Texte dont la commande `type` (numéro 1) fait exactement `bytes` octets, fin de ligne non comprise.
fn text_for_a_command_of(bytes: usize) -> String {
    let envelope = r#"{"type":"type","id":1,"text":""}"#.len();
    "a".repeat(bytes - envelope)
}

#[test]
fn a_command_of_the_limit_is_sent_and_one_byte_more_fails_without_sending() {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (too_long, too_long_outcome) = done();
    link.type_text(&text_for_a_command_of(MAX_COMMAND_BYTES + 1), too_long);
    assert_eq!(too_long_outcome.try_recv(), Ok(WriteOutcome::Failed));
    let (at_limit, at_limit_outcome) = done();
    link.type_text(&text_for_a_command_of(MAX_COMMAND_BYTES), at_limit);
    let line = next_line(&received);
    assert_eq!(
        line.len(),
        MAX_COMMAND_BYTES + 1,
        "seule la commande à la limite est envoyée"
    );
    assert!(
        line.starts_with(r#"{"type":"type","id":1,"#),
        "le numéro refusé n'est pas compté"
    );
    link.complete(generation, 1, WriteOutcome::Written);
    assert_eq!(outcome(&at_limit_outcome), WriteOutcome::Written);
}

/// Entrée de programme qui n'accepte une écriture qu'une fois autorisée par le test.
#[derive(Debug)]
struct HeldInput(Receiver<()>);

impl Write for HeldInput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .recv()
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn writing_returns_before_the_program_accepts_the_line() {
    let link = KeyboardLink::default();
    let (release, held): (Sender<()>, Receiver<()>) = channel();
    let generation = link.attach(HeldInput(held), crate::support::no_ending());
    let (writing, writing_outcome) = done();
    link.type_text("Bonjour. ", writing);
    assert!(
        writing_outcome.try_recv().is_err(),
        "rien n'est encore rendu"
    );
    release.send(()).expect("l'envoi attend");
    link.complete(generation, 1, WriteOutcome::Written);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Written);
}

/// Entrée d'un programme qui a fermé la sienne.
#[derive(Debug)]
struct ClosedInput;

impl Write for ClosedInput {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_command_the_pipe_refuses_fails() {
    let link = KeyboardLink::default();
    link.attach(ClosedInput, crate::support::no_ending());
    let (first, first_outcome) = done();
    let (second, second_outcome) = done();
    link.type_text("Bonjour. ", first);
    link.type_text("Merci. ", second);
    assert_eq!(outcome(&first_outcome), WriteOutcome::Failed);
    assert_eq!(outcome(&second_outcome), WriteOutcome::Failed);
}

#[test]
fn the_debug_view_counts_the_pending_writings_and_never_shows_the_text() {
    let link = KeyboardLink::default();
    let (input, _received) = channel_input();
    link.attach(input, crate::support::no_ending());
    let (writing, _writing_outcome) = done();
    link.type_text("Mot secret dicté. ", writing);
    let view = format!("{link:?}");
    assert!(view.contains("pending: 1"), "{view}");
    assert!(view.contains("last_id: 1"), "{view}");
    assert!(
        !view.contains("secret"),
        "le texte n'apparaît jamais : {view}"
    );
}
