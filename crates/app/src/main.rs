//! Binaire de MALOREAN_VOX : assemble les adaptateurs et l'interface, puis lance l'application.
//!
//! Trois fils : le fil principal fait tourner AppKit (panneau d'écoute, icône et menu) ; le fil de la dictée fait
//! tourner le cas d'usage `Dictate` ; le fil du raccourci fait tourner `WatchShortcut`. Le raccourci et le menu posent
//! leurs demandes dans la même file, lue par le seul fil de la dictée. Aucune règle ici.

use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::ports::{TextWriter, WriteDone};
use application::watch_shortcut::WatchShortcut;
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::writing::{TextToWrite, WriteOutcome};
use infrastructure::default_settings::DefaultSettings;
use infrastructure::engine::swift_microphones::SwiftMicrophoneCatalog;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::keyboard::swift_secure_input::SwiftSecureInput;
use infrastructure::system_clock::SystemClock;
use macos::application::{accessory_application, interface_language};
use macos::beep_player::SystemBeepPlayer;
use macos::display::AppKitDisplay;
use macos::permissions::SystemPermissions;
use macos::texts::Texts;
use objc2::MainThreadMarker;
use std::thread;

/// L'écrivain d'attente : la fonction « Écriture dans le champ actif » le remplacera par l'écrivain réel (découpage
/// de `doc/changes/dictee/proposal.md`). Il n'écrit rien et annonce aussitôt la fin de l'écriture.
#[derive(Debug, Clone, Copy)]
struct PendingTextWriter;

impl TextWriter for PendingTextWriter {
    fn write(&self, _text: TextToWrite, done: WriteDone) {
        done(WriteOutcome::Written);
    }
}

/// Le moteur de dictée : `vox-moteur` du paquet.
#[cfg(not(feature = "couture-audio"))]
fn transcriber() -> SwiftTranscriber {
    SwiftTranscriber::vox_moteur()
}

/// Le moteur de dictée de l'application d'essai : un autre programme du paquet si `MALOREAN_VOX_MOTEUR` le nomme, et
/// le fichier audio de `MALOREAN_VOX_FICHIER_AUDIO` à la place du micro s'il est donné.
#[cfg(feature = "couture-audio")]
fn transcriber() -> SwiftTranscriber {
    let engine = match std::env::var_os("MALOREAN_VOX_MOTEUR") {
        Some(name) => {
            let name = name.to_string_lossy().into_owned();
            let program =
                infrastructure::programs::installed_program(&name, std::path::Path::new(&name));
            SwiftTranscriber::with_program(program, Vec::<std::ffi::OsString>::new())
        }
        None => SwiftTranscriber::vox_moteur(),
    };
    match std::env::var_os("MALOREAN_VOX_FICHIER_AUDIO") {
        Some(file) => engine.with_audio_file(file),
        None => engine,
    }
}

/// L'application n'a pas pu démarrer : la raison est écrite en sortie d'erreur.
struct Startup(&'static str);

impl std::fmt::Debug for Startup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

fn main() -> Result<(), Startup> {
    let mtm = MainThreadMarker::new().ok_or(Startup("à lancer sur le fil principal"))?;
    let application = accessory_application(mtm);
    let texts = Texts::new(interface_language())
        .map_err(|_| Startup("catalogue des textes de l'interface illisible"))?;
    let (requests, inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &texts, requests.clone());
    let ports = DictationPorts {
        transcriber: Box::new(transcriber()),
        writer: Box::new(PendingTextWriter),
        secure_input: Box::new(SwiftSecureInput::vox_clavier()),
        beeps: Box::new(SystemBeepPlayer::default()),
        display: Box::new(display),
        permissions: Box::new(SystemPermissions),
        settings: Box::new(DefaultSettings),
        microphones: Box::new(SwiftMicrophoneCatalog::vox_moteur()),
        clock: Box::new(SystemClock::new()),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    thread::spawn(move || dictate.run(inputs));
    thread::spawn(move || {
        WatchShortcut::new(
            DEFAULT_SHORTCUT,
            SwiftKeyboard::vox_clavier(),
            requests,
            SystemClock::new(),
        )
        .run()
    });
    application.run();
    Ok(())
}
