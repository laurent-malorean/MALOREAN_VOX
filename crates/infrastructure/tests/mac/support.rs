//! Appuis des tests de niveau 3 : le simulateur d'événements, une écoute du clavier qui signale chaque démarrage, un
//! port de la dictée qui transmet chaque demande de bascule.

use application::ports::{DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use domain::keyboard::KeyboardEvent;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// Une ligne du scénario de `vox-simulateur`.
#[derive(Debug, Clone)]
pub(crate) struct Line(String);

impl Line {
    pub(crate) fn wait(ms: u64) -> Self {
        Self(format!("attendre {ms}"))
    }

    /// Touche désignée par le caractère qu'elle donne dans la disposition du clavier en cours.
    pub(crate) fn character(verb: &str, character: char, flags: &[&str]) -> Self {
        Self(
            format!("{verb} car:{character} {}", flags.join(" "))
                .trim_end()
                .to_owned(),
        )
    }
}

impl Line {
    /// Ouvre une seconde instance de l'application cible, lancée avec `args`, et attend qu'elle passe au premier plan.
    pub(crate) fn open_target(args: &[&str]) -> Self {
        Self(
            format!("ouvrir-cible {}", args.join(" "))
                .trim_end()
                .to_owned(),
        )
    }
}

pub(crate) fn line(verb: &str, code: u8, flags: &[&str]) -> Line {
    Line(
        format!("{verb} {code} {}", flags.join(" "))
            .trim_end()
            .to_owned(),
    )
}

/// `vox-simulateur`, l'application cible au premier plan.
pub(crate) struct Simulator {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Simulator {
    pub(crate) fn start() -> Self {
        Self::start_with(&[])
    }

    /// Comme `start`, l'application cible lancée avec `args` (`--plein-ecran`, `--titre <titre>`).
    pub(crate) fn start_with(args: &[&str]) -> Self {
        let mut child = Command::new(env!("VOX_SIMULATEUR"))
            .arg(env!("VOX_CIBLE"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("vox-simulateur lancé");
        let input = child.stdin.take().expect("entrée");
        let output = BufReader::new(child.stdout.take().expect("sortie"));
        let mut simulator = Self {
            child,
            input,
            output,
        };
        assert_eq!(
            simulator.next_line(),
            "pret",
            "l'application cible est au premier plan"
        );
        simulator
    }

    fn next_line(&mut self) -> String {
        let mut text = String::new();
        self.output.read_line(&mut text).expect("lecture");
        text.trim_end().to_owned()
    }

    /// Joue les lignes, puis attend qu'elles soient toutes envoyées.
    pub(crate) fn play(&mut self, lines: &[Line]) {
        for Line(text) in lines {
            writeln!(self.input, "{text}").expect("écriture");
        }
        writeln!(self.input, "synchro").expect("écriture");
        assert_eq!(self.next_line(), "fait", "scénario joué sans refus");
    }

    /// Ferme le scénario : le simulateur relâche ce qui reste enfoncé, ferme la cible et se termine.
    pub(crate) fn finish(self) {
        let Self {
            mut child, input, ..
        } = self;
        drop(input);
        assert!(
            child.wait().expect("fin").success(),
            "vox-simulateur sans refus"
        );
    }
}

/// Les événements reçus jusqu'à 1 s sans rien.
pub(crate) fn collect_events(signals: &Receiver<KeyboardSignal>) -> Vec<KeyboardEvent> {
    let mut events = Vec::new();
    while let Ok(KeyboardSignal::Event(event)) = signals.recv_timeout(Duration::from_secs(1)) {
        events.push(event);
    }
    events
}

/// Écoute du clavier réelle qui transmet l'identifiant du programme à chaque démarrage réussi.
#[derive(Debug)]
pub(crate) struct SignalingKeyboard {
    inner: SwiftKeyboard,
    started: Sender<u32>,
}

impl SignalingKeyboard {
    pub(crate) const fn new(inner: SwiftKeyboard, started: Sender<u32>) -> Self {
        Self { inner, started }
    }
}

impl KeyboardEvents for SignalingKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        let signals = self.inner.start()?;
        self.started
            .send(self.inner.process_id().expect("programme lancé"))
            .expect("test à l'écoute");
        Ok(signals)
    }
}

/// Port de la dictée qui transmet chaque demande de bascule au test.
#[derive(Debug)]
pub(crate) struct ChannelToggle(Sender<()>);

impl ChannelToggle {
    pub(crate) fn new() -> (Self, Receiver<()>) {
        let (sender, receiver) = channel();
        (Self(sender), receiver)
    }
}

impl DictationToggle for ChannelToggle {
    fn toggle(&self) {
        self.0.send(()).ok();
    }
}
