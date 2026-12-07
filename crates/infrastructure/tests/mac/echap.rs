//! Niveau 3 : Échap pendant une dictée, avec le vrai `vox-clavier` et des événements simulés par `vox-simulateur`
//! vers l'application cible. Le raccourci de dictée et la dictée sont assemblés comme dans l'application
//! (`WatchShortcut` → `DictationRequests` → `Dictate`) ; le moteur de dictée est un faux programme `/bin/sh` qui suit le
//! contrat de `vox-moteur`, l'écrivain et l'affichage sont des faux qui transmettent ce qu'ils reçoivent au test.

use crate::support::{ChannelToggle, Line, SignalingKeyboard, Simulator, line};
use crate::tap;
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::ports::{
    BeepPlayer, BeepUnavailable, DictationDisplay, DictationToggle, MicrophoneCatalog,
    PermissionsSource, SecureInputState, TextWriter, WriteDone,
};
use application::watch_shortcut::WatchShortcut;
use domain::dictation::{Beep, IconState, MicLevel, PanelView};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::MicrophoneId;
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::writing::{SecureInput, TextToWrite, WriteOutcome};
use infrastructure::default_settings::DefaultSettings;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::system_clock::SystemClock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

/// Faux moteur de dictée : écoute, fixe « Bonjour. », puis attend l'ordre d'arrêt et finit.
const ENGINE: &str = concat!(
    r#"[ "$0" = listen ] || exit 2; "#,
    r#"printf '%s\n' '{"type":"listening"}' '{"type":"fixed","text":"Bonjour."}'; "#,
    r#"read order; printf '%s\n' '{"type":"ended"}'"#,
);
/// Temps laissé à une dictée qui s'arrêterait à tort après Échap.
const NOTHING_HAPPENS: Duration = Duration::from_millis(500);
const ON_SCREEN: Duration = Duration::from_secs(5);

/// Écrivain qui transmet chaque texte au test, puis annonce la fin de l'écriture.
struct RecordingWriter(Sender<String>);

impl TextWriter for RecordingWriter {
    fn write(&self, text: TextToWrite, done: WriteDone) {
        self.0.send(text.into_string()).expect("le test écoute");
        done(WriteOutcome::Written);
    }
}

/// Saisie sécurisée jamais active.
struct NoSecureInput;

impl SecureInputState for NoSecureInput {
    fn read(&self) -> SecureInput {
        SecureInput::Inactive
    }
}

/// Affichage qui transmet chaque vue du panneau d'écoute au test.
struct RecordingDisplay(Sender<PanelView>);

impl DictationDisplay for RecordingDisplay {
    fn show_panel(&self, view: PanelView) {
        self.0.send(view).expect("le test écoute");
    }
    fn show_level(&self, _level: MicLevel) {}
    fn show_icon(&self, _state: IconState) {}
    fn open_welcome(&self) {}
}

struct Silent;

impl BeepPlayer for Silent {
    fn play(&self, _beep: Beep) -> Result<(), BeepUnavailable> {
        Ok(())
    }
}

struct Granted;

impl PermissionsSource for Granted {
    fn current(&self) -> Permissions {
        Permissions {
            microphone: PermissionState::Granted,
            accessibility: AccessibilityState::Granted,
        }
    }
}

struct NoMicrophone;

impl MicrophoneCatalog for NoMicrophone {
    fn connected(&self) -> Vec<MicrophoneId> {
        Vec::new()
    }
}

/// Port de la dictée du raccourci : transmet la bascule à la file de la dictée et la signale au test.
struct ToggleBoth(DictationRequests, ChannelToggle);

impl DictationToggle for ToggleBoth {
    fn toggle(&self) {
        self.0.toggle();
        self.1.toggle();
    }
}

/// Le raccourci de dictée et la dictée assemblés ; rend les textes écrits, les vues du panneau et les bascules.
fn assembled() -> (Receiver<String>, Receiver<PanelView>, Receiver<()>) {
    let (written, texts) = channel();
    let (shown, views) = channel();
    let (requests, inputs) = DictationRequests::channel();
    let ports = DictationPorts {
        transcriber: Box::new(SwiftTranscriber::with_program("/bin/sh", ["-c", ENGINE])),
        writer: Box::new(RecordingWriter(written)),
        secure_input: Box::new(NoSecureInput),
        beeps: Box::new(Silent),
        display: Box::new(RecordingDisplay(shown)),
        permissions: Box::new(Granted),
        settings: Box::new(DefaultSettings),
        microphones: Box::new(NoMicrophone),
        clock: Box::new(SystemClock::new()),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    thread::spawn(move || dictate.run(inputs));
    let (started, starts) = channel();
    let (toggle, toggles) = ChannelToggle::new();
    let keyboard = SignalingKeyboard::new(SwiftKeyboard::vox_clavier(), started);
    thread::spawn(move || {
        WatchShortcut::new(
            DEFAULT_SHORTCUT,
            keyboard,
            ToggleBoth(requests, toggle),
            SystemClock::new(),
        )
        .run()
    });
    starts
        .recv_timeout(Duration::from_secs(10))
        .expect("écoute du clavier démarrée");
    (texts, views, toggles)
}

fn wait_for_view(views: &Receiver<PanelView>, wanted: &PanelView) {
    loop {
        let view = views
            .recv_timeout(ON_SCREEN)
            .unwrap_or_else(|_| panic!("vue {wanted:?} attendue"));
        if view == *wanted {
            return;
        }
    }
}

// @spec dictee.arreter.echap-n-annule-pas
// @rule dictee.pas-d-annulation
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn escape_during_a_dictation_changes_nothing_and_the_next_tap_writes_the_text() {
    let (texts, views, toggles) = assembled();
    let mut simulator = Simulator::start();
    simulator.play(&tap(54, "cmd-right"));
    assert_eq!(toggles.recv_timeout(ON_SCREEN), Ok(()), "dictée demandée");
    wait_for_view(&views, &PanelView::Listening);

    simulator.play(&[
        line("presser", 53, &[]),
        Line::wait(50),
        line("relacher", 53, &[]),
    ]);

    assert!(
        texts.recv_timeout(NOTHING_HAPPENS).is_err(),
        "rien n'est écrit après Échap"
    );
    let after_escape: Vec<PanelView> = views.try_iter().collect();
    assert!(
        !after_escape.contains(&PanelView::Hidden),
        "la dictée continue : {after_escape:?}"
    );
    assert!(toggles.try_recv().is_err(), "Échap n'est pas une demande");

    simulator.play(&tap(54, "cmd-right"));

    assert_eq!(texts.recv_timeout(ON_SCREEN), Ok("Bonjour. ".to_owned()));
    simulator.finish();
}
