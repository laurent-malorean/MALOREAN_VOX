//! `SwiftSecureInput`, adaptateur de l'état de la saisie sécurisée : lance `vox-clavier secure-input`, processus
//! court indépendant de l'écoute du clavier, et lit sa ligne. Répond en `SECURE_INPUT_TIMEOUT` au plus ; tout échec
//! donne `SecureInput::Unreadable`.

use crate::bounded_lines::{self, Line};
use crate::keyboard::contract::SecureInputMessage;
use crate::programs::installed_program;
use application::ports::SecureInputState;
use domain::writing::SecureInput;
use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

/// Longueur maximale de la ligne lue, en octets (la réponse fait une quarantaine d'octets).
const MAX_LINE_BYTES: usize = 1_024;

/// Attente maximale de la réponse ; le programme est tué au-delà.
pub const SECURE_INPUT_TIMEOUT: Duration = Duration::from_secs(1);

/// État de la saisie sécurisée lu par un programme qui suit le contrat de `vox-clavier secure-input`.
#[derive(Debug, Clone)]
pub struct SwiftSecureInput {
    program: PathBuf,
    args: Vec<OsString>,
}

impl SwiftSecureInput {
    /// État lu par le programme `program`, lancé avec `args`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
        }
    }

    /// État lu par `vox-clavier secure-input` de l'application : celui du paquet `.app`, sinon celui construit par
    /// `cargo`.
    #[must_use]
    pub fn vox_clavier() -> Self {
        Self::with_program(
            installed_program("vox-clavier", Path::new(env!("VOX_CLAVIER"))),
            ["secure-input"],
        )
    }
}

impl SecureInputState for SwiftSecureInput {
    /// L'état présent de la saisie sécurisée.
    fn read(&self) -> SecureInput {
        let Ok(mut child) = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return SecureInput::Unreadable;
        };
        let state = child
            .stdout
            .take()
            .map_or(SecureInput::Unreadable, |stdout| {
                let (sender, answer) = channel();
                thread::spawn(move || {
                    // Le lecteur n'attend plus quand le délai est passé : la réponse n'a plus de destinataire.
                    sender.send(first_line_state(BufReader::new(stdout))).ok();
                });
                answer
                    .recv_timeout(SECURE_INPUT_TIMEOUT)
                    .unwrap_or(SecureInput::Unreadable)
            });
        // Réponse lue, ou attente dépassée : le programme n'a plus rien à dire. Un programme déjà terminé ne peut plus
        // être arrêté, et son attente rend aussitôt son état gardé : les deux résultats n'ont rien à dire.
        child.kill().ok();
        child.wait().ok();
        state
    }
}

/// L'état dit par la première ligne ; `Unreadable` si elle manque ou est illisible.
fn first_line_state(mut output: impl BufRead) -> SecureInput {
    match bounded_lines::next_line(&mut output, MAX_LINE_BYTES) {
        Some(Line::Bytes(bytes)) => bounded_lines::json_message::<SecureInputMessage>(&bytes)
            .map_or(SecureInput::Unreadable, SecureInput::from),
        Some(Line::TooLong) | None => SecureInput::Unreadable,
    }
}
