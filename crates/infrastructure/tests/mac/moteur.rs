//! Niveau 3 : le vrai programme `vox-moteur`, alimenté par un fichier audio produit par `say` (jamais le micro,
//! jamais la voix d'une personne). Exige la langue de dictée française déjà prête sur le Mac de test : ces tests
//! sont marqués non exécutés hors du lanceur de tests (`scripts/ci.sh --fonction`), jamais réussis en silence.

use application::ports::{Clock, EngineRequest, EngineSession, Transcriber};
use domain::dictation::{EngineEvent, EngineSignal, SessionId};
use domain::settings::DictationLanguage;
use infrastructure::engine::contract::{EngineMessage, parse_line};
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::system_clock::SystemClock;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, SystemTime};

/// Langue de dictée des tests, explicite : le résultat ne dépend pas de la langue du Mac.
const LANGUAGE: &str = "fr-FR";
/// Voix française de `say`, et ce qu'elle dit (environ 3 s, avec accents).
const VOICE: &str = "Thomas";
pub(crate) const SPEECH: &str = "Bonjour. Ça va à l'école ? Déjà là, merci.";
/// Ce que dit la voix pendant environ 6 s : le dernier mot est « douze » (`dictee.finir-la-transcription`).
pub(crate) const COUNTING: &str = "un deux trois quatre cinq six sept huit neuf dix onze douze";
/// Attente maximale du début de l'écoute (lancement, langue, analyseur).
const LISTENING_TIMEOUT: Duration = Duration::from_secs(30);
/// Attente maximale d'un premier texte reconnu, puis d'un signal quelconque.
const TEXT_TIMEOUT: Duration = Duration::from_secs(15);
const SIGNAL_TIMEOUT: Duration = Duration::from_secs(5);
/// Le programme est terminé au plus 2 s après l'ordre d'arrêt (`dictee.arreter.moteur-arrete`).
const STOP_LIMIT_MS: u64 = 2_000;
const FINISH_POLL: Duration = Duration::from_millis(5);
/// Dossier où l'application garde ses réglages, sous le dossier personnel (confirmé par la fonction Réglages :
/// `JsonSettingsFile::user`). Le test du moteur seul n'en lit que la liste des fichiers et leur date, jamais le contenu.
pub(crate) const SETTINGS_DIR: &str = "Library/Application Support/MALOREAN_VOX";

/// Le fichier audio des tests, produit par `say` dans `tmp/` du projet (jamais suivi par Git).
pub(crate) fn voice_file(name: &str) -> PathBuf {
    voice_file_saying(name, SPEECH)
}

/// Comme `voice_file`, la voix disant `speech`.
pub(crate) fn voice_file_saying(name: &str, speech: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/tests-moteur");
    std::fs::create_dir_all(&dir).expect("dossier des fichiers audio");
    let path = dir.join(format!("{name}-{}.aiff", std::process::id()));
    let status = Command::new("say")
        .args(["-v", VOICE, "-o"])
        .arg(&path)
        .arg(speech)
        .status()
        .expect("say lancé");
    assert!(status.success(), "say -v {VOICE} : {status}");
    path
}

fn request() -> EngineRequest {
    EngineRequest {
        session: SessionId(1),
        language: Some(DictationLanguage(LANGUAGE.to_owned())),
        microphone: None,
    }
}

/// `vox-moteur listen` sur le fichier audio, par l'adaptateur ; ses signaux arrivent dans le récepteur rendu.
fn start_on(file: &Path) -> (Box<dyn EngineSession + Send>, Receiver<EngineSignal>) {
    let mut transcriber = SwiftTranscriber::vox_moteur().with_audio_file(file);
    let (sender, signals) = channel();
    let session = transcriber
        .start(
            request(),
            Box::new(move |signal| sender.send(signal).expect("le test écoute")),
        )
        .expect("vox-moteur lancé");
    (session, signals)
}

/// Attend le premier signal qui remplit `wanted` ; rend ceux reçus avant lui, lui compris.
fn wait_for(
    signals: &Receiver<EngineSignal>,
    timeout: Duration,
    what: &str,
    wanted: impl Fn(&EngineSignal) -> bool,
) -> Vec<EngineSignal> {
    let mut received = Vec::new();
    loop {
        let signal = signals
            .recv_timeout(timeout)
            .unwrap_or_else(|_| panic!("{what} attendu après {received:?}"));
        let found = wanted(&signal);
        received.push(signal);
        if found {
            return received;
        }
    }
}

fn is_text(signal: &EngineSignal) -> bool {
    matches!(
        signal,
        EngineSignal::Event(EngineEvent::Fixed(text) | EngineEvent::Provisional(text)) if !text.trim().is_empty()
    )
}

/// Une dictée en écoute sur le fichier audio, qui a déjà reconnu un premier texte.
fn listening_with_text(file: &Path) -> (Box<dyn EngineSession + Send>, Receiver<EngineSignal>) {
    let (session, signals) = start_on(file);
    wait_for(&signals, LISTENING_TIMEOUT, "début de l'écoute", |s| {
        *s == EngineSignal::Event(EngineEvent::Listening)
    });
    wait_for(&signals, TEXT_TIMEOUT, "un texte reconnu", is_text);
    (session, signals)
}

// @spec dictee.arreter.moteur-arrete
#[test]
#[ignore = "mac: reconnaissance vocale du Mac, langue fr-FR prête, par le lanceur de tests"]
fn the_engine_program_ends_within_2_s_after_the_stop_order() {
    let file = voice_file("arret");
    let (session, signals) = listening_with_text(&file);
    let clock = SystemClock::new();

    session.stop();
    let finished_at = loop {
        if session.is_finished() {
            break clock.now().as_millis();
        }
        assert!(
            clock.now().as_millis() <= STOP_LIMIT_MS,
            "programme toujours en cours 2 s après l'ordre d'arrêt"
        );
        std::thread::park_timeout(FINISH_POLL);
    };

    assert!(finished_at <= STOP_LIMIT_MS, "fini à {finished_at} ms");
    let rest = wait_for(&signals, SIGNAL_TIMEOUT, "fin du flux", |s| {
        *s == EngineSignal::Closed
    });
    assert_eq!(
        rest[rest.len().saturating_sub(2)..],
        [
            EngineSignal::Event(EngineEvent::Ended),
            EngineSignal::Closed
        ],
        "le programme dit sa fin, puis ferme sa sortie : {rest:?}"
    );
}

// @spec dictee.finir-la-transcription.moteur-finit-apres-l-ordre
// @rule dictee.arret-attend-la-transcription
#[test]
#[ignore = "mac: reconnaissance vocale du Mac, langue fr-FR prête, par le lanceur de tests"]
fn the_engine_program_sends_the_end_event_within_2_s_after_the_stop_order_and_a_text_before_it() {
    let file = voice_file_saying("fin-apres-l-ordre", COUNTING);
    let (session, signals) = listening_with_text(&file);
    // Ce qui était déjà arrivé avant l'ordre d'arrêt ne compte pas : seul compte ce qui vient après.
    while signals.try_recv().is_ok() {}
    let clock = SystemClock::new();

    let stopped_at = clock.now();
    session.stop();
    let received = wait_for(&signals, SIGNAL_TIMEOUT, "événement « fin »", |signal| {
        *signal == EngineSignal::Event(EngineEvent::Ended)
    });
    let ended_after = clock.now().since(stopped_at);

    assert!(
        received.iter().any(is_text),
        "au moins un texte avant « fin » : {received:?}"
    );
    assert!(
        ended_after <= Duration::from_millis(STOP_LIMIT_MS),
        "« fin » {ended_after:?} après l'ordre d'arrêt"
    );
}

// @spec dictee.arret-du-moteur.programme-termine
#[test]
#[ignore = "mac: reconnaissance vocale du Mac, langue fr-FR prête, par le lanceur de tests"]
fn a_killed_engine_program_closes_its_output_without_the_end_event() {
    let file = voice_file("tue");
    let (session, signals) = listening_with_text(&file);

    session.kill();

    assert!(session.is_finished());
    let rest = wait_for(&signals, SIGNAL_TIMEOUT, "fin du flux", |s| {
        *s == EngineSignal::Closed
    });
    assert!(
        !rest.contains(&EngineSignal::Event(EngineEvent::Ended)),
        "aucune « fin » d'un programme tué : {rest:?}"
    );
    // La fin de la lecture lâche le seul émetteur de la file : rien ne suit la fermeture, et la file le dit.
    assert_eq!(
        signals.recv_timeout(SIGNAL_TIMEOUT),
        Err(RecvTimeoutError::Disconnected),
        "aucun signal après la fermeture de la sortie"
    );
}

/// `vox-moteur` lancé seul, sans l'adaptateur : sa sortie se lit ligne à ligne, telle quelle.
struct Program {
    child: Child,
    output: BufReader<ChildStdout>,
}

impl Program {
    fn listen(args: &[&str], file: &Path) -> Self {
        let mut child = Command::new(env!("VOX_MOTEUR"))
            .arg("listen")
            .args(args)
            .arg("--audio-file")
            .arg(file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // Sortie d'erreur fermée : héritée, elle pourrait être un fichier du journal des tests, ouvert en
            // écriture sans que le programme n'y soit pour rien.
            .stderr(Stdio::null())
            .spawn()
            .expect("vox-moteur lancé");
        let output = BufReader::new(child.stdout.take().expect("sortie"));
        Self { child, output }
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }

    /// La ligne suivante, sans sa fin de ligne ; `None` en fin de sortie.
    fn next_line(&mut self) -> Option<String> {
        let mut line = String::new();
        let read = self.output.read_line(&mut line).expect("lecture");
        (read > 0).then(|| line.trim_end_matches('\n').to_owned())
    }

    /// Lit jusqu'à la première ligne qui remplit `wanted` (comprise) ; échoue en fin de sortie.
    fn lines_until(&mut self, wanted: impl Fn(&str) -> bool) -> Vec<String> {
        let mut lines = Vec::new();
        loop {
            let line = self
                .next_line()
                .unwrap_or_else(|| panic!("fin de sortie après {lines:?}"));
            let found = wanted(&line);
            lines.push(line);
            if found {
                return lines;
            }
        }
    }

    /// Donne l'ordre d'arrêt, puis lit tout jusqu'à la fin de sortie.
    fn stop(mut self) -> Vec<String> {
        let mut input = self.child.stdin.take().expect("entrée");
        writeln!(input, "stop").expect("ordre d'arrêt");
        drop(input);
        let mut lines = Vec::new();
        while let Some(line) = self.next_line() {
            lines.push(line);
        }
        self.child.wait().expect("fin attendue");
        lines
    }
}

/// Le nom du type d'un message du contrat (`fixed`, `level`…), lu par la source unique du contrat.
fn message_type(line: &str) -> String {
    let message: EngineMessage =
        serde_json::from_str(line).unwrap_or_else(|_| panic!("ligne hors contrat : {line}"));
    let value = serde_json::to_value(message).expect("message");
    value["type"].as_str().expect("type").to_owned()
}

#[test]
#[ignore = "mac: reconnaissance vocale du Mac, langue fr-FR prête, par le lanceur de tests"]
fn every_message_of_the_real_program_is_read_by_the_contract() {
    let file = voice_file("contrat");
    let mut program = Program::listen(&["--language", LANGUAGE], &file);
    let mut lines = program.lines_until(|line| {
        matches!(parse_line(line), Some(EngineEvent::Fixed(text)) if !text.trim().is_empty())
    });
    lines.extend(program.stop());

    for line in &lines {
        assert!(parse_line(line).is_some(), "ligne illisible : {line}");
    }
    let types: Vec<String> = lines.iter().map(|line| message_type(line)).collect();
    for expected in ["listening", "level", "fixed", "ended"] {
        assert!(
            types.iter().any(|t| t == expected),
            "{expected} absent : {types:?}"
        );
    }
    assert_eq!(types.last().map(String::as_str), Some("ended"));
    let texts: String = lines
        .iter()
        .filter_map(|line| match parse_line(line) {
            Some(EngineEvent::Fixed(text) | EngineEvent::Provisional(text)) => Some(text),
            _ => None,
        })
        .collect();
    assert!(!texts.is_ascii(), "accents transmis tels quels : {texts}");
}

#[test]
#[ignore = "mac: reconnaissance vocale du Mac, par le lanceur de tests"]
fn an_unsupported_language_is_a_failure_then_the_end() {
    let file = voice_file("langue");
    let mut program = Program::listen(&["--language", "xx-ZZ"], &file);
    let mut lines = Vec::new();
    while let Some(line) = program.next_line() {
        lines.push(line);
    }
    program.child.wait().expect("fin attendue");
    let events: Vec<_> = lines.iter().map(|l| parse_line(l)).collect();
    assert_eq!(
        events,
        vec![Some(EngineEvent::Failed), Some(EngineEvent::Ended)]
    );
}

/// Relevé de `lsof` pour le programme : connexions réseau, et fichiers ordinaires ouverts en écriture.
pub(crate) fn open_files(pid: u32) -> (Vec<String>, Vec<String>) {
    let pid = pid.to_string();
    let network = Command::new("lsof")
        .args(["-n", "-P", "-a", "-p", &pid, "-i"])
        .output()
        .expect("lsof -i lancé");
    let connections: Vec<String> = String::from_utf8_lossy(&network.stdout)
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect();
    let files = Command::new("lsof")
        .args(["-n", "-P", "-p", &pid, "-F", "fatn"])
        .output()
        .expect("lsof lancé");
    assert!(files.status.success(), "lsof -p {pid} : {}", files.status);
    (
        connections,
        written_regular_files(&String::from_utf8_lossy(&files.stdout)),
    )
}

/// Dans une sortie `lsof -F fatn` : les fichiers ordinaires (`tREG`) ouverts en écriture (`aw` ou `au`).
fn written_regular_files(fields: &str) -> Vec<String> {
    let mut written = Vec::new();
    let (mut access, mut kind) = (String::new(), String::new());
    for field in fields.lines() {
        let (tag, value) = field.split_at(field.len().min(1));
        match tag {
            "f" => (access, kind) = (String::new(), String::new()),
            "a" => access = value.to_owned(),
            "t" => kind = value.to_owned(),
            "n" if kind == "REG" && (access == "w" || access == "u") => {
                written.push(value.to_owned());
            }
            _ => {}
        }
    }
    written
}

/// Chaque fichier sous `dir` (sous-dossiers compris) avec sa date de modification ; rien si le dossier manque.
pub(crate) fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Option<SystemTime>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue; // dossier absent ou fermé à la lecture : rien n'a pu y être écrit par le programme
        };
        for entry in entries {
            let Ok(entry) = entry else {
                continue; // fichier disparu pendant la lecture du dossier : il n'est plus là pour être compté
            };
            let path = entry.path();
            let metadata = entry.metadata().ok();
            if metadata.as_ref().is_some_and(std::fs::Metadata::is_dir) {
                pending.push(path);
            } else {
                files.insert(path, metadata.and_then(|m| m.modified().ok()));
            }
        }
    }
    files
}

/// Les fichiers créés ou modifiés entre deux relevés.
pub(crate) fn changed(
    before: &BTreeMap<PathBuf, Option<SystemTime>>,
    after: &BTreeMap<PathBuf, Option<SystemTime>>,
) -> Vec<PathBuf> {
    after
        .iter()
        .filter(|(path, modified)| before.get(*path) != Some(*modified))
        .map(|(path, _)| path.clone())
        .collect()
}

// @spec dictee.arreter.moteur-sans-reseau-ni-fichier
// @rule dictee.son-reste-sur-le-mac
#[test]
#[ignore = "mac: reconnaissance vocale du Mac, langue fr-FR prête, par le lanceur de tests"]
fn the_engine_program_has_no_network_connection_and_writes_no_file() {
    let file = voice_file("local");
    let temporary = std::env::temp_dir();
    let settings = Path::new(&std::env::var("HOME").expect("dossier personnel")).join(SETTINGS_DIR);
    let (temporary_before, settings_before) = (snapshot(&temporary), snapshot(&settings));

    let mut program = Program::listen(&["--language", LANGUAGE], &file);
    let started = program.lines_until(|line| parse_line(line) == Some(EngineEvent::Listening));
    assert!(
        !started
            .iter()
            .any(|l| parse_line(l) == Some(EngineEvent::Preparing)),
        "la langue {LANGUAGE} doit être prête avant le test"
    );
    let during_listening = open_files(program.pid());
    program.lines_until(|line| {
        matches!(parse_line(line), Some(EngineEvent::Fixed(text)) if !text.trim().is_empty())
    });
    let before_stop = open_files(program.pid());
    program.stop();

    for (moment, (connections, written)) in [
        ("pendant l'écoute", during_listening),
        ("juste avant l'ordre d'arrêt", before_stop),
    ] {
        assert!(connections.is_empty(), "{moment} : réseau {connections:?}");
        assert!(written.is_empty(), "{moment} : écrits {written:?}");
    }
    assert_eq!(
        changed(&temporary_before, &snapshot(&temporary)),
        Vec::<PathBuf>::new(),
        "dossier temporaire de l'utilisateur"
    );
    assert_eq!(
        changed(&settings_before, &snapshot(&settings)),
        Vec::<PathBuf>::new(),
        "dossier des réglages"
    );
}
