//! `SwiftKeyboard`, adaptateur du port de l'écoute du clavier : lance le programme `vox-clavier`, attend qu'il soit
//! prêt, puis lit sa sortie sur un fil dédié. La fin de son entrée standard le fait quitter : il ne survit jamais à
//! l'application.

use crate::keyboard::link::KeyboardLink;
use crate::keyboard::reader::{read_signals, wait_ready};
use crate::keyboard::swift_text_writer::SwiftTextWriter;
use crate::programs::installed_program;
use application::ports::{KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use domain::keyboard::SYNTHETIC_KEY_TAG;
use std::ffi::OsString;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

/// Attente maximale du message « prêt » après le lancement.
pub const READY_TIMEOUT: Duration = Duration::from_secs(5);
/// Attente maximale de la fin du programme après la fermeture de son entrée, avant de l'arrêter de force.
const EXIT_TIMEOUT: Duration = Duration::from_secs(1);
/// Intervalle entre deux vérifications de la fin du programme.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// Écoute du clavier par un programme qui écrit des lignes JSON (`vox-clavier`).
#[derive(Debug)]
pub struct SwiftKeyboard {
    program: PathBuf,
    args: Vec<OsString>,
    ready_timeout: Duration,
    child: Option<Child>,
    link: KeyboardLink,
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

    /// L'écrivain qui passe par le programme de cette écoute (à prendre avant de donner l'écoute à son cas
    /// d'usage).
    #[must_use]
    pub fn text_writer(&self) -> SwiftTextWriter {
        SwiftTextWriter::with_link(self.link.clone())
    }

    /// Identifiant du programme en cours, s'il y en a un.
    #[must_use]
    pub fn process_id(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    /// Détache l'entrée du programme en cours (son fil d'envoi la ferme), attend sa fin au plus `EXIT_TIMEOUT`, puis
    /// l'arrête de force.
    fn stop(&mut self) {
        self.link.detach();
        let Some(mut child) = self.child.take() else {
            return;
        };
        let mut waited = Duration::ZERO;
        while waited < EXIT_TIMEOUT {
            if !matches!(child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(EXIT_POLL);
            waited += EXIT_POLL;
        }
        kill(&mut child);
    }
}

/// Les arguments qui donnent à `vox-clavier` la marque de ses frappes.
#[must_use]
pub fn tag_arguments() -> [OsString; 2] {
    ["--tag".into(), SYNTHETIC_KEY_TAG.to_string().into()]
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
        let link = self.link.clone();
        let generation = self.link.attach(stdin);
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
            kill(&mut child);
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
