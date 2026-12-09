//! Appuis des tests de niveau 3 : le simulateur d'événements et le relevé de l'application cible, une écoute du clavier
//! qui signale chaque démarrage, un port de la dictée qui transmet chaque demande de bascule, la frappe réelle par
//! `vox-clavier`, la saisie sécurisée tenue par un programme d'aide.

use application::ports::{
    Clock, DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable, TextWriter,
};
use application::watch_shortcut::{WatchEnded, WatchShortcut};
use domain::keyboard::{Key, KeyboardEvent};
use domain::writing::{TextToWrite, WriteOutcome};
use infrastructure::keyboard::swift_keyboard::{SwiftKeyboard, tag_arguments};
use infrastructure::keyboard::swift_text_writer::SwiftTextWriter;
use infrastructure::system_clock::SystemClock;
use serde::Deserialize;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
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

/// Les instances de MALOREAN_VOX en cours qui ne sont pas l'application d'essai de ce dossier de travail (pid et
/// chemin), par exemple l'application installée dans `/Applications`. Une telle instance entend elle aussi le
/// raccourci de dictée simulé (événements communs à tout le Mac) : elle démarre une dictée sur le vrai micro et écrit
/// ce qu'elle reconnaît dans l'application cible, ce qui fausse les relevés des tests.
pub(crate) fn foreign_instances() -> Vec<(u32, String)> {
    let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/app-essais/MALOREAN_VOX.app/Contents/MacOS/malorean-vox");
    let own = fs::canonicalize(&own).unwrap_or(own);
    let listed = Command::new("ps")
        .args(["-axo", "pid=,comm="])
        .output()
        .expect("ps lancé");
    assert!(listed.status.success(), "ps : {}", listed.status);
    String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|row| {
            let (pid, path) = row.trim_start().split_once(' ')?;
            let path = path.trim();
            if !path.ends_with("/Contents/MacOS/malorean-vox")
                || fs::canonicalize(path).is_ok_and(|path| path == own)
            {
                return None;
            }
            Some((pid.parse().ok()?, path.to_owned()))
        })
        .collect()
}

/// Un processus lancé par un test, arrêté si le test échoue avant de l'arrêter lui-même.
pub(crate) struct KilledOnDrop(pub(crate) Child);

impl Drop for KilledOnDrop {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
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
    /// Le contenu de chaque champ ordinaire de la forme « deux-textes », dans l'ordre (vide pour les autres formes).
    #[serde(default)]
    pub(crate) champs: Vec<String>,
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

    /// Refuse de simuler tant qu'une autre instance de MALOREAN_VOX tourne (`foreign_instances`) : elle entendrait le
    /// raccourci de dictée simulé et écrirait dans l'application cible.
    fn launch(target_args: &[&str], report: Option<PathBuf>) -> Self {
        let foreign = foreign_instances();
        assert!(
            foreign.is_empty(),
            "quitter les autres instances de MALOREAN_VOX avant les tests du Mac : {foreign:?}"
        );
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

    /// Termine de force l'instance `index` de la cible (0 : la première ouverte) et attend sa fin.
    pub(crate) fn terminate_target(&mut self, index: usize) {
        self.play(&[Line(format!("terminer-cible {index}"))]);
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
    signals: Receiver<KeyboardSignal>,
    writer: SwiftTextWriter,
}

impl Typist {
    pub(crate) fn start() -> Self {
        Self::launched(SwiftKeyboard::vox_clavier())
    }

    fn launched(mut keyboard: SwiftKeyboard) -> Self {
        let writer = keyboard.text_writer();
        let signals = keyboard
            .start()
            .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
        Self {
            keyboard,
            signals,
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

    /// Arrête la dernière écriture confiée, comme à son expiration (ordre `stop`, puis fin forcée sans
    /// confirmation à 2 s).
    pub(crate) fn stop_expired(&self) {
        self.writer.stop_expired();
    }

    /// Les signaux de l'écoute du clavier de ce `vox-clavier`.
    pub(crate) const fn signals(&self) -> &Receiver<KeyboardSignal> {
        &self.signals
    }
}

/// Ajoute `line` au relevé `file` de `tmp/mesures/` du projet (mesures sans seuil, copiées dans le plan de test).
pub(crate) fn record_measure(file: &str, line: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/mesures");
    fs::create_dir_all(&dir).expect("dossier des mesures");
    let mut out = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(file))
        .expect("relevé des mesures");
    writeln!(out, "{line}").expect("mesure écrite");
}

/// L'écoute du clavier par le `vox-clavier` construit, avec sa marque puis les arguments de test `extra`.
pub(crate) fn keyboard_with(extra: &[&str]) -> SwiftKeyboard {
    let mut args: Vec<std::ffi::OsString> = tag_arguments().into();
    args.extend(extra.iter().map(Into::into));
    SwiftKeyboard::with_program(env!("VOX_CLAVIER"), args)
}

/// `vox-clavier` piloté ligne par ligne, sans le lien de l'application : le test écrit les commandes brutes du contrat
/// (y compris mal formées) et lit chaque réponse. Ses frappes portent la marque de l'application. Terminé à la fin du
/// test, même après un échec.
#[derive(Debug)]
pub(crate) struct RawTypist {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<serde_json::Value>,
}

/// Attente maximale d'une réponse de `vox-clavier` piloté.
pub(crate) const REPLY_LIMIT: Duration = Duration::from_secs(30);

impl RawTypist {
    pub(crate) fn start() -> Self {
        let mut child = Command::new(env!("VOX_CLAVIER"))
            .args(tag_arguments())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("vox-clavier lancé");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("sortie"));
        let (sender, lines) = channel();
        thread::spawn(move || {
            for line in output.lines() {
                let Ok(line) = line else { return };
                let value = serde_json::from_str(&line).expect("ligne JSON de vox-clavier");
                if sender.send(value).is_err() {
                    return;
                }
            }
        });
        let ready = lines
            .recv_timeout(Duration::from_secs(5))
            .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
        assert_eq!(ready, serde_json::json!({"type": "ready"}));
        Self {
            child,
            input,
            lines,
        }
    }

    /// Écrit une ligne brute sur l'entrée de `vox-clavier`.
    pub(crate) fn send(&mut self, line: &str) {
        let input = self.input.as_mut().expect("entrée encore ouverte");
        writeln!(input, "{line}").expect("écriture");
        input.flush().expect("envoi");
    }

    /// Confie l'écriture n° `id` du texte reconnu `recognized`, prêt à être tapé (espace finale comprise).
    pub(crate) fn send_type(&mut self, id: u64, recognized: &str) {
        let text = TextToWrite::from_recognized(recognized).expect("texte non vide");
        let line = serde_json::json!({"type": "type", "id": id, "text": text.as_str()});
        self.send(&line.to_string());
    }

    /// Ordre d'arrêt de l'écriture n° `id`.
    pub(crate) fn send_stop(&mut self, id: u64) {
        self.send(&serde_json::json!({"type": "stop", "id": id}).to_string());
    }

    /// La prochaine réponse sur une écriture (`typed` ou `stopped`) dans `limit`, sans les événements du clavier.
    pub(crate) fn reply_within(&self, limit: Duration) -> Option<serde_json::Value> {
        let clock = SystemClock::new();
        let started = clock.now();
        loop {
            let left = limit.saturating_sub(clock.now().since(started));
            let value = self.lines.recv_timeout(left).ok()?;
            if value["type"] != "key" {
                return Some(value);
            }
        }
    }

    /// La prochaine réponse sur une écriture.
    pub(crate) fn reply(&self) -> serde_json::Value {
        self.reply_within(REPLY_LIMIT)
            .expect("réponse de vox-clavier")
    }

    /// Ferme l'entrée, comme la fermeture de l'application, et rend la durée jusqu'à la fin du programme (au plus
    /// `limit` : au-delà, `None`).
    pub(crate) fn close_and_wait_exit(&mut self, limit: Duration) -> Option<Duration> {
        let clock = SystemClock::new();
        let started = clock.now();
        drop(self.input.take());
        while clock.now().since(started) < limit {
            if self.child.try_wait().expect("état du programme").is_some() {
                return Some(clock.now().since(started));
            }
            // Attente bornée de la fin d'un processus : aucune notification n'existe sans bloquer.
            let _line_read_while_waiting = self.lines.recv_timeout(Duration::from_millis(10));
        }
        None
    }

    /// Termine le programme de force et attend sa fin.
    pub(crate) fn kill(&mut self) {
        self.child.kill().expect("programme terminé de force");
        self.child.wait().expect("fin");
    }
}

impl Drop for RawTypist {
    fn drop(&mut self) {
        drop(self.input.take());
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

/// Attente maximale de la première touche tapée.
const TYPING_TIMEOUT: Duration = Duration::from_secs(5);

/// Une touche tapée par `vox-clavier` : ni un modificateur (tapotement du raccourci de dictée simulé), ni une touche
/// de fonction (F19 du relevé de l'application cible), frappes du test.
fn typed(event: &KeyboardEvent) -> bool {
    !matches!(event.key, Key::Modifier(_) | Key::Function(_))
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

    /// Attend la première touche tapée (la frappe a commencé), 5 s au plus ; les touches de modificateur et de
    /// fonction vues avant (tapotement du raccourci de dictée simulé, relevé de la cible) ne comptent pas.
    pub(crate) fn wait_typing(&self) {
        let clock = SystemClock::new();
        let started = clock.now();
        loop {
            let left = TYPING_TIMEOUT.saturating_sub(clock.now().since(started));
            match self.signals.recv_timeout(left) {
                Ok(KeyboardSignal::Event(event)) if typed(&event) => return,
                Ok(KeyboardSignal::Event(_)) => {}
                other => panic!("une touche tapée vue : {other:?}"),
            }
        }
    }

    /// Écoute pendant `limit` et rend le nombre de touches tapées vues (`typed`). Garde la durée entière, même sans
    /// rien.
    pub(crate) fn keys_during(&self, limit: Duration) -> usize {
        let clock = SystemClock::new();
        let started = clock.now();
        let mut keys = 0;
        loop {
            let elapsed = clock.now().since(started);
            if elapsed >= limit {
                return keys;
            }
            match self.signals.recv_timeout(limit - elapsed) {
                Ok(KeyboardSignal::Event(event)) if typed(&event) => {
                    keys += 1;
                }
                Ok(KeyboardSignal::Event(_)) | Err(RecvTimeoutError::Timeout) => {}
                Ok(KeyboardSignal::Stopped) | Err(RecvTimeoutError::Disconnected) => {
                    panic!("écoute du clavier de l'observateur arrêtée")
                }
            }
        }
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
