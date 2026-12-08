//! `SwiftKeyboard`, adaptateur du port de l'écoute du clavier : lance le programme `vox-clavier`, attend qu'il soit
//! prêt, puis lit sa sortie sur un fil dédié. La fin de son entrée standard le fait quitter : il ne survit jamais à
//! l'application.

use crate::keyboard::link::KeyboardLink;
use crate::keyboard::reader::{read_signals, wait_ready};
use crate::keyboard::swift_text_writer::{SharedClock, SwiftTextWriter};
use crate::programs::installed_program;
use crate::system_clock::SystemClock;
use application::ports::{KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use domain::keyboard::SYNTHETIC_KEY_TAG;
use std::ffi::OsString;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

/// Attente maximale du message « prêt » après le lancement.
pub const READY_TIMEOUT: Duration = Duration::from_secs(5);
/// Attente maximale de la fin du programme après la fermeture de son entrée, avant de l'arrêter de force.
const EXIT_TIMEOUT: Duration = Duration::from_secs(1);
/// Intervalle entre deux vérifications de la fin du programme.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// Le programme en cours, partagé avec la fin forcée que son lancement donne au lien.
type SharedChild = Arc<Mutex<Child>>;

/// Écoute du clavier par un programme qui écrit des lignes JSON (`vox-clavier`).
pub struct SwiftKeyboard {
    program: PathBuf,
    args: Vec<OsString>,
    ready_timeout: Duration,
    child: Option<SharedChild>,
    link: KeyboardLink,
    clock: SharedClock,
}

impl std::fmt::Debug for SwiftKeyboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SwiftKeyboard")
            .field("program", &self.program)
            .field("args", &self.args)
            .field("ready_timeout", &self.ready_timeout)
            .field("process_id", &self.process_id())
            .field("link", &self.link)
            .finish_non_exhaustive()
    }
}

impl SwiftKeyboard {
    /// Écoute du clavier par le programme `program`, lancé avec `args`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            ready_timeout: READY_TIMEOUT,
            child: None,
            link: KeyboardLink::default(),
            clock: Arc::new(SystemClock::new()),
        }
    }

    /// Écoute du clavier par le programme `vox-clavier` de l'application : celui du paquet `.app`, sinon celui construit
    /// par `cargo`. Ses frappes portent `SYNTHETIC_KEY_TAG`, et son écoute ne les rapporte pas.
    #[must_use]
    pub fn vox_clavier() -> Self {
        Self::with_program(
            installed_program("vox-clavier", Path::new(env!("VOX_CLAVIER"))),
            tag_arguments(),
        )
    }

    /// Même écoute, avec une autre attente maximale du message « prêt ».
    #[must_use]
    pub fn with_ready_timeout(mut self, timeout: Duration) -> Self {
        self.ready_timeout = timeout;
        self
    }

    /// Même écoute, dont l'écrivain compte le délai de confirmation de l'arrêt sur `clock` (horloge du système
    /// sinon).
    #[must_use]
    pub fn with_clock(mut self, clock: SharedClock) -> Self {
        self.clock = clock;
        self
    }

    /// L'écrivain qui passe par le programme de cette écoute (à prendre avant de donner l'écoute à son cas
    /// d'usage).
    #[must_use]
    pub fn text_writer(&self) -> SwiftTextWriter {
        SwiftTextWriter::with_link(self.link.clone(), Arc::clone(&self.clock))
    }

    /// Identifiant du programme en cours, s'il y en a un.
    #[must_use]
    pub fn process_id(&self) -> Option<u32> {
        self.child.as_ref().map(|child| locked(child).id())
    }

    /// Détache l'entrée du programme en cours (son fil d'envoi la ferme), attend sa fin au plus `EXIT_TIMEOUT`, puis
    /// l'arrête de force.
    fn stop(&mut self) {
        self.link.detach();
        let Some(child) = self.child.take() else {
            return;
        };
        let mut waited = Duration::ZERO;
        while waited < EXIT_TIMEOUT {
            if !matches!(locked(&child).try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(EXIT_POLL);
            waited += EXIT_POLL;
        }
        kill(&mut locked(&child));
    }
}

/// Les arguments qui donnent à `vox-clavier` la marque de ses frappes.
#[must_use]
pub fn tag_arguments() -> [OsString; 2] {
    ["--tag".into(), SYNTHETIC_KEY_TAG.to_string().into()]
}

/// Le programme partagé. Un fil qui a paniqué en le tenant n'a laissé qu'un processus, toujours utilisable : il est
/// repris tel quel.
fn locked(child: &SharedChild) -> MutexGuard<'_, Child> {
    child
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Arrête le programme de force et attend sa fin. Un programme déjà terminé ne peut plus être arrêté : rien à faire.
fn kill(child: &mut Child) {
    child.kill().ok();
    child.wait().ok();
}

impl KeyboardEvents for SwiftKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        self.stop();
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| KeyboardUnavailable)?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            kill(&mut child);
            return Err(KeyboardUnavailable);
        };
        let child = Arc::new(Mutex::new(child));
        let condemned = Arc::clone(&child);
        // Fin forcée de ce lancement : le programme est arrêté ; `stop` attendra sa fin au lancement suivant. Un
        // programme déjà terminé ne peut plus l'être : rien à faire.
        let end = move || {
            locked(&condemned).kill().ok();
        };
        let link = self.link.clone();
        let generation = self.link.attach(stdin, end);
        let (ready_sender, ready) = channel();
        let (sender, signals) = channel();
        thread::spawn(move || {
            let mut output = BufReader::new(stdout);
            if wait_ready(&mut output) && ready_sender.send(()).is_ok() {
                read_signals(output, &sender, &link, generation);
            } else {
                link.fail_generation(generation);
            }
        });
        if ready.recv_timeout(self.ready_timeout).is_err() {
            self.link.detach();
            kill(&mut locked(&child));
            return Err(KeyboardUnavailable);
        }
        self.child = Some(child);
        Ok(signals)
    }
}

impl Drop for SwiftKeyboard {
    fn drop(&mut self) {
        self.stop();
    }
}
