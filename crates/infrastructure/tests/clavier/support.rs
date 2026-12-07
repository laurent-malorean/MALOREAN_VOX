//! Appuis des tests de la frappe : entrée de programme en mémoire, résultat d'une écriture reçu par un canal.

use domain::writing::WriteOutcome;
use infrastructure::keyboard::link::TypingDone;
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// Attente maximale d'un résultat ou d'une ligne qui doit arriver.
pub(crate) const ARRIVAL: Duration = Duration::from_secs(5);
/// Attente d'un résultat qui ne doit pas arriver.
pub(crate) const ABSENCE: Duration = Duration::from_millis(200);

/// Entrée de programme qui transmet chaque écriture reçue.
#[derive(Debug)]
pub(crate) struct ChannelInput(pub(crate) Sender<Vec<u8>>);

impl Write for ChannelInput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .send(bytes.to_vec())
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Une entrée en mémoire, et ce qu'elle reçoit.
pub(crate) fn channel_input() -> (ChannelInput, Receiver<Vec<u8>>) {
    let (sender, receiver) = channel();
    (ChannelInput(sender), receiver)
}

/// La prochaine ligne reçue par une entrée en mémoire, fin de ligne comprise.
pub(crate) fn next_line(received: &Receiver<Vec<u8>>) -> String {
    let mut line = Vec::new();
    while line.last() != Some(&b'\n') {
        line.extend(received.recv_timeout(ARRIVAL).expect("une ligne envoyée"));
    }
    String::from_utf8(line).expect("ligne en UTF-8")
}

/// Une fin d'écriture qui transmet son résultat, et ce qu'elle reçoit.
pub(crate) fn done() -> (TypingDone, Receiver<WriteOutcome>) {
    let (sender, receiver) = channel();
    let done: TypingDone = Box::new(move |outcome| {
        sender.send(outcome).expect("le test écoute");
    });
    (done, receiver)
}

/// Le résultat reçu ; échoue s'il n'arrive pas.
pub(crate) fn outcome(receiver: &Receiver<WriteOutcome>) -> WriteOutcome {
    receiver.recv_timeout(ARRIVAL).expect("un résultat")
}

/// Vrai si aucun résultat n'arrive pendant `ABSENCE`.
pub(crate) fn no_outcome(receiver: &Receiver<WriteOutcome>) -> bool {
    receiver.recv_timeout(ABSENCE).is_err()
}
