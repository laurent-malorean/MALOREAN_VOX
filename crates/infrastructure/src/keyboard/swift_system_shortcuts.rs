//! `SwiftSystemShortcutCatalog`, adaptateur du catalogue des raccourcis de macOS : lance `vox-clavier
//! system-shortcuts` et lit sa réponse (une ligne). Programme absent, muet, réponse illisible ou échec de lecture dit
//! par le programme : `CatalogUnavailable`, et rien n'est alors refusé pour cette raison (plan technique du
//! changement `reglages`).

use crate::keyboard::translate::parse_system_shortcuts;
use crate::programs::{first_line_of, installed_program};
use application::ports::{CatalogUnavailable, SystemShortcutCatalog};
use domain::shortcut::SystemShortcut;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Attente maximale de la réponse de `vox-clavier system-shortcuts`.
pub const SYSTEM_SHORTCUTS_TIMEOUT: Duration = Duration::from_secs(2);
/// Longueur maximale de la réponse, en octets (quelques dizaines de raccourcis en font quelques Kio).
const MAX_REPLY_BYTES: usize = 256 * 1_024;

/// Catalogue des raccourcis de macOS par un programme qui suit le contrat de `vox-clavier system-shortcuts`.
#[derive(Debug)]
pub struct SwiftSystemShortcutCatalog {
    program: PathBuf,
    args: Vec<OsString>,
    timeout: Duration,
}

impl SwiftSystemShortcutCatalog {
    /// Catalogue par le programme `program`, lancé avec `args` puis `system-shortcuts`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            timeout: SYSTEM_SHORTCUTS_TIMEOUT,
        }
    }

    /// Catalogue par le programme `vox-clavier` de l'application : celui du paquet `.app`, sinon celui construit par
    /// `cargo`.
    #[must_use]
    pub fn vox_clavier() -> Self {
        Self::with_program(
            installed_program("vox-clavier", Path::new(env!("VOX_CLAVIER"))),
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

impl SystemShortcutCatalog for SwiftSystemShortcutCatalog {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        first_line_of(
            &self.program,
            &self.args,
            "system-shortcuts",
            self.timeout,
            MAX_REPLY_BYTES,
        )
        .map_or(Err(CatalogUnavailable), |line| {
            parse_system_shortcuts(&line)
        })
    }
}
