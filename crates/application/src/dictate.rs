//! Cas d'usage `Dictate` : applique aux ports ce que décide la dictée du domaine. Un seul fil reçoit tout par une seule
//! file (demandes, signaux du moteur de dictée, fin de l'écriture, passage du temps) et traite une entrée à la fois :
//! aucun état partagé, aucune vérification séparée de l'action.

use crate::adjust_settings::AdjustSettings;
use crate::dictation_requests::{DictationInput, Feedback, post};
use crate::ports::{
    BeepPlayer, BeepUnavailable, Clock, DictationDisplay, EngineRequest, EngineSession, Moment,
    PermissionsSource, SecureInputState, TextWriter, Transcriber,
};
use domain::dictation::{Beep, Dictation, DictationState, Effect, Request, SessionId, Step};
use domain::permission::may_dictate;
use domain::settings::{Beeps, DictationLanguage, MicrophoneId};
use domain::writing::{TextToWrite, WriteOutcome};
use std::fmt;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// Délai entre l'ordre d'arrêt et la fin forcée d'un moteur de dictée qui ne s'arrête pas seul.
pub const ENGINE_KILL_DELAY: Duration = Duration::from_secs(2);

/// Les ports dont a besoin la dictée.
pub struct DictationPorts {
    /// Moteur de dictée.
    pub transcriber: Box<dyn Transcriber + Send>,
    /// Écrivain du texte reconnu.
    pub writer: Box<dyn TextWriter + Send>,
    /// État de la saisie sécurisée.
    pub secure_input: Box<dyn SecureInputState + Send>,
    /// Lecteur de sons.
    pub beeps: Box<dyn BeepPlayer + Send>,
    /// Affichage : panneau d'écoute, icône, accueil.
    pub display: Box<dyn DictationDisplay + Send>,
    /// État des autorisations.
    pub permissions: Box<dyn PermissionsSource + Send>,
    /// Réglages en vigueur : langue et micro lus au démarrage de chaque dictée, bips au moment où chacun est dû.
    pub settings: Arc<AdjustSettings>,
    /// Horloge.
    pub clock: Box<dyn Clock + Send>,
}

impl fmt::Debug for DictationPorts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DictationPorts").finish_non_exhaustive()
    }
}

/// Un lancement du moteur de dictée.
struct Engine {
    session: SessionId,
    handle: Box<dyn EngineSession + Send>,
}

/// Un moteur de dictée qui a reçu l'ordre d'arrêt, tué à `kill_at` s'il n'est pas fini.
struct StoppingEngine {
    handle: Box<dyn EngineSession + Send>,
    kill_at: Moment,
}

/// Le cas d'usage de la dictée.
pub struct Dictate {
    ports: DictationPorts,
    feedback: Feedback,
    dictation: Dictation,
    /// Le micro à ouvrir, lu avec la langue au démarrage de la dictée et remis au moteur de dictée qui la lance.
    microphone: Option<MicrophoneId>,
    engine: Option<Engine>,
    stopping: Vec<StoppingEngine>,
}

impl fmt::Debug for Dictate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dictate")
            .field("dictation", &self.dictation)
            .field("stopping", &self.stopping.len())
            .finish_non_exhaustive()
    }
}

impl Dictate {
    /// Une dictée au repos ; `feedback` ramène dans la file les signaux du moteur de dictée et la fin de l'écriture.
    #[must_use]
    pub fn new(ports: DictationPorts, feedback: Feedback) -> Self {
        Self {
            ports,
            feedback,
            dictation: Dictation::new(),
            microphone: None,
            engine: None,
            stopping: Vec::new(),
        }
    }

    /// Traite une entrée. Les délais échus passent d'abord : une demande qui arrive à l'instant où le silence arrête
    /// la dictée trouve la dictée déjà arrêtée.
    pub fn handle(&mut self, input: DictationInput) {
        let now = self.ports.clock.now();
        let step = self.dictation.tick(now);
        self.apply(step, now);
        match input {
            DictationInput::Request(request) => self.request(request, now),
            DictationInput::Engine(session, signal) => {
                let step = self.dictation.engine(session, signal, now);
                self.apply(step, now);
            }
            DictationInput::Written(session, outcome) => {
                let step = self.dictation.written(session, outcome, now);
                self.apply(step, now);
            }
            DictationInput::Tick => {}
        }
        self.finish_engines(now);
        if self.engine.is_none() && self.stopping.is_empty() {
            let step = self.dictation.engines_finished();
            self.apply(step, now);
        }
    }

    /// La plus proche échéance : délai de la dictée (démarrage, silence, message) ou fin forcée d'un moteur de dictée.
    #[must_use]
    pub fn deadline(&self) -> Option<Moment> {
        self.stopping
            .iter()
            .map(|engine| engine.kill_at)
            .chain(self.dictation.deadline())
            .min()
    }

    /// La boucle du fil de la dictée : attend l'entrée suivante au plus jusqu'à la prochaine échéance, puis fait
    /// passer le temps. Sans échéance, elle attend la prochaine demande de l'utilisateur. Elle se termine dès que la fin
    /// de l'application est demandée (« Quitter », moteurs de dictée finis ou tués), même si la file reste ouverte, ou
    /// quand la file se ferme.
    pub fn run(mut self, inputs: Receiver<DictationInput>) {
        while *self.dictation.state() != DictationState::Quit {
            let next = match self.deadline() {
                Some(deadline) => inputs.recv_timeout(deadline.since(self.ports.clock.now())),
                None => inputs.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(input) => self.handle(input),
                Err(RecvTimeoutError::Timeout) => self.handle(DictationInput::Tick),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Une demande de l'utilisateur. Une demande qui démarre une dictée exige les autorisations, lues à cet instant
    /// (règle `autorisation.requise-pour-dicter`) : sans elles, l'accueil s'ouvre et rien d'autre ne change. Avec
    /// elles, la langue et le micro en vigueur sont lus une fois : la dictée les garde jusqu'à sa fin.
    fn request(&mut self, request: Request, now: Moment) {
        let step = if self.dictation.starts(request) {
            if !may_dictate(&self.ports.permissions.current()) {
                self.ports.display.open_welcome();
                return;
            }
            let next = self.ports.settings.next_dictation();
            self.microphone = next.microphone;
            self.dictation.request(request, now, &next.language)
        } else {
            // Une demande qui ne démarre pas de dictée ne prend aucune langue : celle-ci n'est jamais lue.
            let unused = DictationLanguage(DictationLanguage::FALLBACK.to_owned());
            self.dictation.request(request, now, &unused)
        };
        self.apply(step, now);
    }

    fn apply(&mut self, step: Step, now: Moment) {
        for effect in step {
            match effect {
                Effect::StartEngine(session, language) => {
                    self.start_engine(session, language, now);
                }
                Effect::StopEngine(session) => self.stop_engine(session, now),
                Effect::Show(view) => self.ports.display.show_panel(view),
                Effect::Level(level) => self.ports.display.show_level(level),
                Effect::Icon(icon) => self.ports.display.show_icon(icon),
                Effect::Beep(beep) => self.beep(beep),
                Effect::Write(session, text) => self.write(session, text, now),
                Effect::StopExpiredWrite => self.ports.writer.stop_expired(),
                Effect::OpenSettings => self.ports.display.open_settings(),
                Effect::OpenWelcome => self.ports.display.open_welcome(),
                Effect::QuitApplication => self.ports.display.quit_application(),
                Effect::Ended(_) => {}
            }
        }
    }

    /// Lance le moteur de dictée dans la langue fixée au démarrage, avec le micro lu au même instant ; un lancement
    /// impossible (ou une file déjà fermée, qui ne pourrait recevoir aucun signal) est un arrêt du moteur de dictée.
    fn start_engine(&mut self, session: SessionId, language: DictationLanguage, now: Moment) {
        let request = EngineRequest {
            session,
            language: Some(language),
            microphone: self.microphone.take(),
        };
        let launched = self.feedback.sender().and_then(|sender| {
            let sink = Box::new(move |signal| {
                post(&sender, DictationInput::Engine(session, signal));
            });
            self.ports.transcriber.start(request, sink).ok()
        });
        match launched {
            Some(handle) => self.engine = Some(Engine { session, handle }),
            None => {
                let step = self.dictation.launch_failed(session, now);
                self.apply(step, now);
            }
        }
    }

    fn stop_engine(&mut self, session: SessionId, now: Moment) {
        if let Some(engine) = self.engine.take_if(|engine| engine.session == session) {
            engine.handle.stop();
            self.stopping.push(StoppingEngine {
                handle: engine.handle,
                kill_at: now.after(ENGINE_KILL_DELAY),
            });
        }
    }

    /// Oublie les moteurs de dictée finis ; tue ceux qui ne le sont pas à leur échéance. Une fois aucun moteur de
    /// dictée vivant, `handle` le dit à la dictée : après « Quitter », c'est la fin de l'application.
    fn finish_engines(&mut self, now: Moment) {
        self.stopping.retain(|engine| {
            if engine.handle.is_finished() {
                false
            } else if now >= engine.kill_at {
                engine.handle.kill();
                false
            } else {
                true
            }
        });
    }

    /// Joue le bip si les bips sont activés à cet instant (un changement dans les Réglages vaut pour le bip suivant,
    /// même pendant une dictée). Un bip impossible ne change rien : aucun message, la dictée continue.
    fn beep(&self, beep: Beep) {
        if self.ports.settings.beeps() == Beeps::On {
            match self.ports.beeps.play(beep) {
                Ok(()) | Err(BeepUnavailable) => {}
            }
        }
    }

    /// Remet le texte à l'écrivain si la saisie sécurisée, lue à cet instant (juste avant la frappe), le permet
    /// (règle `ecriture.refusee-en-saisie-securisee`) ; sinon l'écrivain n'est pas appelé et l'écriture finit aussitôt
    /// sur ce refus. La fin de l'écriture revient par la file. Si la file est déjà fermée (application qui quitte), le
    /// texte est quand même remis.
    fn write(&mut self, session: SessionId, text: TextToWrite, now: Moment) {
        if !self.ports.secure_input.read().allows_writing() {
            let step = self
                .dictation
                .written(session, WriteOutcome::SecureInput, now);
            self.apply(step, now);
            return;
        }
        let sender = self.feedback.sender();
        self.ports.writer.write(
            text,
            Box::new(move |outcome| {
                if let Some(sender) = sender {
                    post(&sender, DictationInput::Written(session, outcome));
                }
            }),
        );
    }
}
