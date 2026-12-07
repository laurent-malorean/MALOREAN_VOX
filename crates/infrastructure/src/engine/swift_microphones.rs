//! `SwiftMicrophoneCatalog`, adaptateur du catalogue des micros : lance `vox-moteur microphones` et lit sa réponse
//! (une ligne). Programme absent, muet ou réponse illisible : liste vide, et le micro de macOS est alors pris, comme
//! pour un micro choisi débranché (plan technique).

use crate::bounded_lines::{Line, next_line};
use crate::engine::contract::parse_microphones;
use crate::engine::reader::MAX_LINE_BYTES;
use crate::programs::installed_program;
use application::ports::MicrophoneCatalog;
use domain::settings::MicrophoneId;
use std::ffi::OsString;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

/// Attente maximale de la réponse de `vox-moteur microphones`.
pub const MICROPHONES_TIMEOUT: Duration = Duration::from_secs(2);

/// Catalogue des micros par un programme qui suit le contrat de `vox-moteur microphones`.
#[derive(Debug)]
pub struct SwiftMicrophoneCatalog {
    program: PathBuf,
    args: Vec<OsString>,
    timeout: Duration,
}

impl SwiftMicrophoneCatalog {
    /// Catalogue par le programme `program`, lancé avec `args` puis `microphones`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            timeout: MICROPHONES_TIMEOUT,
        }
    }

    /// Catalogue par le programme `vox-moteur` de l'application : celui du paquet `.app`, sinon celui construit par `cargo`.
    #[must_use]
    pub fn vox_moteur() -> Self {
        Self::with_program(
            installed_program("vox-moteur", Path::new(env!("VOX_MOTEUR"))),
            Vec::<OsString>::new(),
        )
    }

    /// Même catalogue, avec une autre attente maximale de la réponse.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

impl MicrophoneCatalog for SwiftMicrophoneCatalog {
    fn connected(&self) -> Vec<MicrophoneId> {
        let Ok(mut child) = Command::new(&self.program)
            .args(&self.args)
            .arg("microphones")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
        else {
            return Vec::new();
        };
        let (sender, reply) = channel();
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                if let Some(Line::Bytes(line)) =
                    next_line(&mut BufReader::new(stdout), MAX_LINE_BYTES)
                {
                    // Personne n'attend plus une réponse arrivée après l'échéance : elle est perdue.
                    match sender.send(line) {
                        Ok(()) | Err(_) => {}
                    }
                }
            });
        }
        let line = reply.recv_timeout(self.timeout).ok();
        // Réponse lue ou échéance passée : le programme n'a plus rien à dire. Arrêté s'il tourne encore ; un
        // programme déjà terminé ne peut plus l'être, et son attente rend aussitôt son état.
        child.kill().ok();
        child.wait().ok();
        line.and_then(|line| parse_microphones(&line))
            .unwrap_or_default()
    }
}
