//! Appuis des tests de niveau 3 : le simulateur d'événements et le relevé de l'application cible, une écoute du clavier
//! qui signale chaque démarrage, un port de la dictée qui transmet chaque demande de bascule, la frappe réelle par
//! `vox-clavier`, la saisie sécurisée tenue par un programme d'aide.

use application::ports::{
    Clock, DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable, TextWriter,
};
use application::watch_shortcut::{WatchEnded, WatchShortcut};
use domain::keyboard::KeyboardEvent;
use domain::writing::{TextToWrite, WriteOutcome};
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::keyboard::swift_text_writer::SwiftTextWriter;
use serde::Deserialize;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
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
    /// Le relâchement, sans indicateur, de la touche qu'une ligne « presser » ou « repeter » presse.
    pub(crate) fn released(&self) -> Self {
        let mut words = self.0.split(' ');
        let verb = words.next().unwrap_or_default();
        assert!(
            matches!(verb, "presser" | "repeter"),
            "ligne de pression attendue : {}",
            self.0
        );
        Self(format!("relacher {}", words.next().unwrap_or_default()))
    }
}

impl Line {
    /// Les frappes suivantes ne partent que si le processus `pid` est au premier plan (aucun : l'application cible) ;
    /// le simulateur attend d'abord qu'il y soit.
    pub(crate) fn expect_front(pid: Option<u32>) -> Self {
        Self(format!(
            "premier-plan-attendu {}",
            pid.map_or_else(|| "cible".to_owned(), |pid| pid.to_string())
        ))
    }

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
    report: Option<PathBuf>,
    /// Les relevés des instances de la cible ouvertes ensuite (`open_reported_target`).
    other_reports: Vec<PathBuf>,
}

/// Ce que l'application cible a relevé.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Report {
    /// Le contenu du champ de plusieurs lignes (vide pour les autres formes).
    pub(crate) texte: String,
    /// Le contenu du champ de mot de passe (vide pour les autres formes).
    pub(crate) mot_de_passe: String,
    /// Les caractères de toutes les frappes reçues par la fenêtre, dans l'ordre.
    pub(crate) recues: String,
    /// Le nombre de frappes de la touche Entrée.
    pub(crate) entree: u32,
    /// Les frappes reçues avec ⌘, ⌃ ou ⌥.
    pub(crate) raccourcis: Vec<String>,
    /// La marque de la source de chaque frappe reçue, dans l'ordre (0 sans marque).
    pub(crate) marques: Vec<i64>,
}

/// Chemin unique d'un fifo de relevé, dans le dossier temporaire des tests (dans le projet).
fn fifo_path() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("releve-{}-{n}", std::process::id()));
    fs::remove_file(&path).ok();
    let made = Command::new("mkfifo").arg(&path).status().expect("mkfifo");
    assert!(made.success(), "fifo de relevé créé");
    path
}

impl Simulator {
    pub(crate) fn start() -> Self {
        Self::launch(&[], None)
    }

    /// Comme `start`, l'application cible lancée avec `args` (`--plein-ecran`, `--titre <titre>`).
    pub(crate) fn start_with(args: &[&str]) -> Self {
        Self::launch(args, None)
    }

    /// L'application cible de forme `forme` (voir `cible.swift`), avec son relevé.
    pub(crate) fn with_target(forme: &str) -> Self {
        let fifo = fifo_path();
        let releve = fifo.to_str().expect("chemin UTF-8").to_owned();
        Self::launch(&["--forme", forme, "--releve", &releve], Some(fifo))
    }

    fn launch(target_args: &[&str], report: Option<PathBuf>) -> Self {
        let mut child = Command::new(env!("VOX_SIMULATEUR"))
            .arg(env!("VOX_CIBLE"))
            .args(target_args)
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
            report,
            other_reports: Vec::new(),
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

    /// Le relevé de l'application cible, une fois reçus tous les événements postés avant cet appel.
    pub(crate) fn report(&mut self) -> Report {
        let fifo = self.report.clone().expect("cible lancée avec son relevé");
        self.report_of(fifo)
    }

    /// Le relevé écrit dans `fifo` par l'instance de la cible au premier plan, une fois reçus tous les événements
    /// postés avant cet appel.
    pub(crate) fn report_of(&mut self, fifo: PathBuf) -> Report {
        let (sender, received) = channel();
        thread::spawn(move || {
            let mut text = String::new();
            let read = fs::File::open(&fifo).and_then(|mut f| f.read_to_string(&mut text));
            sender.send(read.map(|_| text)).ok();
        });
        self.play(&[Line("releve".to_owned())]);
        let line = received
            .recv_timeout(Duration::from_secs(10))
            .expect("relevé de la cible reçu")
            .expect("relevé lu");
        serde_json::from_str(line.trim_end()).expect("relevé lisible")
    }

    /// Ouvre une seconde instance de la cible, de forme `forme` et de titre `title`, avec son propre relevé, et attend
    /// qu'elle passe au premier plan ; rend le fifo de son relevé (`report_of`).
    pub(crate) fn open_reported_target(&mut self, forme: &str, title: &str) -> PathBuf {
        let fifo = fifo_path();
        let releve = fifo.to_str().expect("chemin UTF-8").to_owned();
        self.play(&[Line(format!(
            "ouvrir-cible --forme {forme} --releve {releve} --titre {title}"
        ))]);
        self.other_reports.push(fifo.clone());
        fifo
    }

    /// Remet au premier plan l'instance `index` de la cible (0 : la première ouverte) et attend qu'elle y soit.
    pub(crate) fn activate_target(&mut self, index: usize) {
        self.play(&[Line(format!("activer-cible {index}"))]);
    }

    /// Met `text` seul dans le presse-papiers.
    pub(crate) fn set_clipboard_text(&mut self, text: &str) {
        self.play(&[Line(format!("presse-papiers-texte {text}"))]);
    }

    /// Vide le presse-papiers.
    pub(crate) fn clear_clipboard(&mut self) {
        self.play(&[Line("presse-papiers-vide".to_owned())]);
    }

    /// Met dans le presse-papiers une image PNG et le texte riche « avant ».
    pub(crate) fn set_rich_clipboard(&mut self) {
        self.play(&[Line("presse-papiers-riche".to_owned())]);
    }

    /// Le presse-papiers : compteur de changements, puis chaque type dans l'ordre avec ses octets.
    pub(crate) fn clipboard(&mut self) -> String {
        writeln!(self.input, "presse-papiers-releve").expect("écriture");
        let line = self.next_line();
        line.strip_prefix("pp ")
            .expect("relevé du presse-papiers")
            .to_owned()
    }

    /// Choisit la disposition du clavier `identifier` ; celle d'origine est remise à la fin du simulateur.
    pub(crate) fn select_layout(&mut self, identifier: &str) {
        self.play(&[Line(format!("disposition {identifier}"))]);
    }

    /// Ferme le scénario : le simulateur relâche ce qui reste enfoncé, remet le presse-papiers et la disposition du
    /// clavier, ferme la cible et se termine.
    pub(crate) fn finish(self) {
        let Self {
            mut child,
            input,
            report,
            other_reports,
            ..
        } = self;
        for fifo in report.into_iter().chain(other_reports) {
            fs::remove_file(fifo).ok();
        }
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

/// Fait tourner `watch`, écoute du clavier mise en route d'abord. La réponse à la mise en route n'est pas lue ici :
/// le test voit la réussite au premier démarrage signalé par `SignalingKeyboard`, et l'échec à l'absence de ce
/// démarrage dans son attente bornée.
pub(crate) fn run_listening<T: DictationToggle, C: Clock>(
    watch: WatchShortcut<SignalingKeyboard, T, C>,
) -> WatchEnded {
    watch
        .requests()
        .start_listening(Box::new(|_outcome_seen_by_the_signaling_keyboard| {}));
    watch.run()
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

/// Attente maximale d'une frappe réelle (délai de l'écriture du cas d'usage).
const TYPING_LIMIT: Duration = Duration::from_secs(30);

/// La frappe réelle : `vox-clavier` lancé (écoute du clavier et frappe), son écrivain.
#[derive(Debug)]
pub(crate) struct Typist {
    keyboard: SwiftKeyboard,
    /// Gardé ouvert : la lecture de `vox-clavier` (réponses des frappes comprises) continue tant qu'on l'écoute.
    _signals: Receiver<KeyboardSignal>,
    writer: SwiftTextWriter,
}

impl Typist {
    pub(crate) fn start() -> Self {
        let mut keyboard = SwiftKeyboard::vox_clavier();
        let writer = keyboard.text_writer();
        let signals = keyboard
            .start()
            .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
        Self {
            keyboard,
            _signals: signals,
            writer,
        }
    }

    /// Confie le texte reconnu `recognized`, prêt à être tapé, à `vox-clavier` ; le résultat arrive sur le canal rendu.
    pub(crate) fn write(&self, recognized: &str) -> Receiver<WriteOutcome> {
        let text = TextToWrite::from_recognized(recognized).expect("texte non vide");
        let (sender, outcome) = channel();
        self.writer.write(
            text,
            Box::new(move |result| {
                sender.send(result).ok();
            }),
        );
        outcome
    }

    /// Écrit le texte reconnu `recognized` et rend le résultat de la frappe.
    pub(crate) fn type_text(&self, recognized: &str) -> WriteOutcome {
        self.write(recognized)
            .recv_timeout(TYPING_LIMIT)
            .expect("réponse de vox-clavier")
    }

    /// L'identifiant du programme `vox-clavier` en cours.
    pub(crate) fn process_id(&self) -> u32 {
        self.keyboard.process_id().expect("programme lancé")
    }
}

/// Une écoute du clavier sans marque : les frappes de `vox-clavier`, que l'écoute de l'application tait, y apparaissent.
/// Elle dit quand une frappe commence.
#[derive(Debug)]
pub(crate) struct TypingObserver {
    _keyboard: SwiftKeyboard,
    signals: Receiver<KeyboardSignal>,
}

impl TypingObserver {
    pub(crate) fn start() -> Self {
        let mut keyboard = SwiftKeyboard::with_program(env!("VOX_CLAVIER"), Vec::<String>::new());
        let signals = keyboard
            .start()
            .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
        Self {
            _keyboard: keyboard,
            signals,
        }
    }

    /// Attend une première touche (la frappe a commencé).
    pub(crate) fn wait_first_key(&self) {
        let signal = self
            .signals
            .recv_timeout(Duration::from_secs(5))
            .expect("une touche vue");
        assert!(
            matches!(signal, KeyboardSignal::Event(_)),
            "touche attendue : {signal:?}"
        );
    }
}

/// Programme d'aide qui tient la saisie sécurisée active sans être au premier plan ; il la relâche à sa fin, même si
/// le test échoue (fin de son entrée, puis programme tué).
#[derive(Debug)]
pub(crate) struct SecureInputHolder {
    child: Child,
    input: Option<ChildStdin>,
}

impl SecureInputHolder {
    pub(crate) fn start() -> Self {
        let mut child = Command::new(env!("VOX_SAISIE_SECURISEE"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("vox-saisie-securisee lancé");
        let input = child.stdin.take();
        let mut output = BufReader::new(child.stdout.take().expect("sortie"));
        let mut line = String::new();
        output.read_line(&mut line).expect("lecture");
        assert_eq!(line.trim_end(), "pret", "saisie sécurisée active");
        Self { child, input }
    }
}

impl Drop for SecureInputHolder {
    fn drop(&mut self) {
        drop(self.input.take());
        // Fin de l'entrée : le programme relâche la saisie sécurisée et se termine ; tué s'il est encore là.
        self.child.kill().ok();
        self.child.wait().ok();
    }
}
