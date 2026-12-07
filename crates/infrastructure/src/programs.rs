//! Programmes de l'application (`vox-clavier`, `vox-moteur`) : celui rangé dans le paquet `.app`, à côté de
//! l'exécutable de l'application, sinon celui construit par `cargo` (repris d'`AppleTranscriber::installed` de
//! MALOREAN_NOTES).

use std::path::{Path, PathBuf};

/// Le programme `name` rangé à côté de l'exécutable en cours, s'il y est ; sinon `built`. L'exécutable est
/// introuvable seulement si macOS ne le dit pas : le programme construit est alors pris.
#[must_use]
pub fn installed_program(name: &str, built: &Path) -> PathBuf {
    program_beside(std::env::current_exe().ok().as_deref(), name, built)
}

/// Le programme `name` rangé à côté de `executable`, s'il y est ; sinon `built`.
#[must_use]
pub fn program_beside(executable: Option<&Path>, name: &str, built: &Path) -> PathBuf {
    executable
        .and_then(Path::parent)
        .map(|dir| dir.join(name))
        .filter(|program| program.is_file())
        .unwrap_or_else(|| built.to_path_buf())
}
