//! `SwiftMicrophoneCatalog`, adaptateur du catalogue des micros : lance `vox-moteur microphones` et lit sa réponse
//! (une ligne). Programme absent, muet ou réponse illisible : liste vide, et le micro de macOS est alors pris, comme
//! pour un micro choisi débranché (plan technique).

use crate::engine::contract::parse_microphones;
use crate::engine::reader::MAX_LINE_BYTES;
use crate::programs::{first_line_of, installed_program};
use application::ports::MicrophoneCatalog;
use domain::settings::Microphone;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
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
    fn connected(&self) -> Vec<Microphone> {
        first_line_of(
            &self.program,
            &self.args,
            "microphones",
            self.timeout,
            MAX_LINE_BYTES,
        )
        .and_then(|line| parse_microphones(&line))
        .unwrap_or_default()
    }
}
