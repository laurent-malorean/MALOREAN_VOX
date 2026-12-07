//! `SwiftLanguageCatalog`, adaptateur du catalogue des langues de dictée : lance `vox-moteur languages` et lit sa
//! réponse (une ligne). Programme absent, muet ou réponse illisible : liste vide, et la langue de dictée est alors
//! `en-US` faute de mieux (plan technique du changement `reglages`, « Erreurs et concurrence »).

use crate::engine::contract::parse_languages;
use crate::engine::reader::MAX_LINE_BYTES;
use crate::programs::{first_line_of, installed_program};
use application::ports::DictationLanguageCatalog;
use domain::settings::TranscribableLanguage;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Attente maximale de la réponse de `vox-moteur languages`.
pub const LANGUAGES_TIMEOUT: Duration = Duration::from_secs(2);

/// Catalogue des langues par un programme qui suit le contrat de `vox-moteur languages`.
#[derive(Debug)]
pub struct SwiftLanguageCatalog {
    program: PathBuf,
    args: Vec<OsString>,
    timeout: Duration,
}

impl SwiftLanguageCatalog {
    /// Catalogue par le programme `program`, lancé avec `args` puis `languages`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            timeout: LANGUAGES_TIMEOUT,
        }
    }

    /// Catalogue par le programme `vox-moteur` de l'application : celui du paquet `.app`, sinon celui construit par
    /// `cargo`.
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

impl DictationLanguageCatalog for SwiftLanguageCatalog {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        first_line_of(
            &self.program,
            &self.args,
            "languages",
            self.timeout,
            MAX_LINE_BYTES,
        )
        .and_then(|line| parse_languages(&line))
        .unwrap_or_default()
    }
}
