//! Programmes de l'application (`vox-clavier`, `vox-moteur`) : celui rangé dans le paquet `.app`, à côté de
//! l'exécutable de l'application, sinon celui construit par `cargo` (repris d'`AppleTranscriber::installed` de
//! MALOREAN_NOTES) ; la réponse d'une ligne d'un programme court (`vox-moteur microphones`, `vox-moteur languages`,
//! `vox-clavier system-shortcuts`).

use crate::bounded_lines::{Line, next_line};
use std::ffi::OsString;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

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

/// La première ligne écrite par `program` lancé avec `args` puis `command`, entrée fermée, attendue au plus
/// `timeout`. Programme absent, muet, ou ligne de plus de `max_bytes` octets : `None`. Le programme est arrêté s'il
/// tourne encore une fois la ligne lue ou l'échéance passée.
#[must_use]
pub fn first_line_of(
    program: &Path,
    args: &[OsString],
    command: &str,
    timeout: Duration,
    max_bytes: usize,
) -> Option<Vec<u8>> {
    let mut child = Command::new(program)
        .args(args)
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let (sender, reply) = channel();
    if let Some(stdout) = child.stdout.take() {
        thread::spawn(move || {
            if let Some(Line::Bytes(line)) = next_line(&mut BufReader::new(stdout), max_bytes) {
                // Personne n'attend plus une réponse arrivée après l'échéance : elle est perdue.
                match sender.send(line) {
                    Ok(()) | Err(_) => {}
                }
            }
        });
    }
    let line = reply.recv_timeout(timeout).ok();
    // Réponse lue ou échéance passée : le programme n'a plus rien à dire. Arrêté s'il tourne encore ; un programme
    // déjà terminé ne peut plus l'être, et son attente rend aussitôt son état.
    child.kill().ok();
    child.wait().ok();
    line
}
