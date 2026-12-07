//! `SwiftTranscriber`, adaptateur du port du moteur de dictée : lance `vox-moteur listen`, lit sa sortie sur un fil
//! dédié et la passe, ligne à ligne, au `EngineSink` reçu. `SwiftEngineSession` donne l'ordre d'arrêt (ligne
//! `stop`, puis entrée fermée), la fin forcée, et dit si le programme est terminé. Le programme ne survit jamais à
//! sa session : elle le tue en disparaissant.

use crate::engine::reader::read_engine;
use crate::programs::installed_program;
use application::ports::{
    EngineRequest, EngineSession, EngineSink, EngineUnavailable, Transcriber,
};
use std::ffi::OsString;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread;

/// Moteur de dictée par un programme qui suit le contrat de `vox-moteur`.
#[derive(Debug)]
pub struct SwiftTranscriber {
    program: PathBuf,
    args: Vec<OsString>,
    /// Fichier audio écouté à la place du micro (couture des tests), passé par `--audio-file`.
    audio_file: Option<PathBuf>,
}

impl SwiftTranscriber {
    /// Même moteur, qui écoute ce fichier audio à la place du micro.
    #[must_use]
    pub fn with_audio_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.audio_file = Some(path.into());
        self
    }

    /// Moteur de dictée par le programme `vox-moteur` de l'application : celui du paquet `.app`, sinon celui construit par `cargo`.
    #[must_use]
    pub fn vox_moteur() -> Self {
        Self::with_program(
            installed_program("vox-moteur", Path::new(env!("VOX_MOTEUR"))),
            Vec::<OsString>::new(),
        )
    }

    /// Moteur de dictée par le programme `program`, lancé avec `args` puis les arguments de `listen`.
    pub fn with_program<I, S>(program: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            audio_file: None,
        }
    }
}

/// Les arguments de `vox-moteur listen` pour cette demande (plan technique, « Contrats »).
fn listen_args(request: EngineRequest, audio_file: Option<&PathBuf>) -> Vec<OsString> {
    let mut args = vec![OsString::from("listen")];
    if let Some(language) = request.language {
        args.extend([OsString::from("--language"), OsString::from(language.0)]);
    }
    if let Some(microphone) = request.microphone {
        args.extend([OsString::from("--microphone"), OsString::from(microphone.0)]);
    }
    if let Some(file) = audio_file {
        args.extend([OsString::from("--audio-file"), file.into()]);
    }
    args
}

impl Transcriber for SwiftTranscriber {
    fn start(
        &mut self,
        request: EngineRequest,
        sink: EngineSink,
    ) -> Result<Box<dyn EngineSession + Send>, EngineUnavailable> {
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .args(listen_args(request, self.audio_file.as_ref()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| EngineUnavailable)?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            kill(&mut child);
            return Err(EngineUnavailable);
        };
        thread::spawn(move || read_engine(BufReader::new(stdout), sink));
        Ok(Box::new(SwiftEngineSession {
            child: Mutex::new(child),
            input: Mutex::new(Some(stdin)),
        }))
    }
}

/// Un lancement de `vox-moteur listen`.
#[derive(Debug)]
pub struct SwiftEngineSession {
    child: Mutex<Child>,
    /// Entrée du programme ; `None` une fois l'ordre d'arrêt donné (entrée fermée).
    input: Mutex<Option<ChildStdin>>,
}

/// Le contenu du verrou. Un fil qui a paniqué en le tenant n'a laissé qu'un processus ou une entrée, toujours
/// utilisables : le contenu est repris tel quel.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Arrête le programme de force et attend sa fin. Un programme déjà terminé ne peut plus être arrêté, et son
/// attente rend aussitôt son état gardé : les deux résultats n'ont rien à dire.
fn kill(child: &mut Child) {
    child.kill().ok();
    child.wait().ok();
}

impl EngineSession for SwiftEngineSession {
    fn stop(&self) {
        let Some(mut input) = locked(&self.input).take() else {
            return;
        };
        // Un programme déjà terminé a fermé son entrée : l'écriture échoue, et il n'y a plus rien à arrêter.
        match input.write_all(b"stop\n").and_then(|()| input.flush()) {
            Ok(()) | Err(_) => drop(input),
        }
    }

    fn kill(&self) {
        kill(&mut locked(&self.child));
    }

    fn is_finished(&self) -> bool {
        // Une erreur de l'attente dit que le processus ne peut plus être attendu : il n'y a plus rien à finir.
        !matches!(locked(&self.child).try_wait(), Ok(None))
    }
}

impl Drop for SwiftEngineSession {
    fn drop(&mut self) {
        kill(&mut locked(&self.child));
    }
}
