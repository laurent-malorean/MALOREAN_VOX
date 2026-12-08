//! Dictée : texte reconnu, parole (règle `dictee.silence-arrete`), niveau du micro, et la machine d'états `Dictation`
//! qui décide de tout ce que fait une dictée (règles `raccourci.bascule`, `dictee.une-seule-a-la-fois`,
//! `dictee.tout-arret-ecrit`, `dictee.arret-attend-la-transcription`, `dictee.pas-d-annulation`, `dictee.silence-arrete`,
//! `langue-de-dictee.fixe-pendant-la-dictee`).

use crate::settings::{DictationLanguage, MicrophoneId};
use crate::time::Moment;
use crate::writing::{TextToWrite, WRITE_TIMEOUT, WriteOutcome};
use std::time::Duration;

/// Le texte reconnu d'une dictée : les textes fixés, dans l'ordre, suivis du texte provisoire en cours, fixé tel quel
/// à l'arrêt. Rien n'est normalisé : chaque morceau est gardé point de code pour point de code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecognizedText {
    fixed_text: Vec<String>,
    provisional_text: String,
}

impl RecognizedText {
    /// Ajoute un texte fixé : il remplace le texte provisoire en cours.
    pub fn add_fixed(&mut self, text: String) {
        self.fixed_text.push(text);
        self.provisional_text.clear();
    }

    /// Remplace le texte provisoire en cours (un texte vide l'efface).
    pub fn set_provisional(&mut self, text: String) {
        self.provisional_text = text;
    }

    /// Le texte reconnu : les morceaux non vides, joints par une espace ajoutée seulement si aucun des deux n'en a une
    /// à la jonction. Seule implémentation de la jonction.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        let pieces = self
            .fixed_text
            .iter()
            .chain(std::iter::once(&self.provisional_text));
        for piece in pieces.filter(|piece| !piece.is_empty()) {
            if text.chars().next_back().is_some_and(|c| !c.is_whitespace())
                && piece.chars().next().is_some_and(|c| !c.is_whitespace())
            {
                text.push(' ');
            }
            text.push_str(piece);
        }
        text
    }
}

/// Vrai si le texte contient autre chose que des espaces : seul un tel texte compte comme parole (règle
/// `dictee.silence-arrete`). Seule implémentation.
#[must_use]
pub fn is_speech(text: &str) -> bool {
    text.chars().any(|c| !c.is_whitespace())
}

/// Niveau du micro, de 0 (aucun son) à 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicLevel(f32);

impl MicLevel {
    /// Aucun son.
    pub const ZERO: Self = Self(0.0);

    /// Le niveau `value`, ramené à la borne la plus proche hors de 0 à 1 ; un nombre illisible (`NaN`) vaut 0.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        if value.is_nan() {
            Self::ZERO
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// La valeur, de 0 à 1.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.0
    }
}

/// Délai de silence : sans parole pendant l'écoute, la dictée s'arrête (règle `dictee.silence-arrete`).
pub const SILENCE_TIMEOUT: Duration = Duration::from_secs(30);

/// Délai du démarrage : sans événement du moteur de dictée, c'est un arrêt du moteur de dictée.
pub const STARTING_TIMEOUT: Duration = Duration::from_secs(10);

/// Délai de la fin de l'écoute : après un arrêt demandé, le moteur de dictée a au plus ce temps pour finir de
/// transcrire la parole déjà entendue ; passé ce délai, le texte reconnu à ce moment s'écrit (règle
/// `dictee.arret-attend-la-transcription`).
pub const FINISHING_TIMEOUT: Duration = Duration::from_secs(2);

/// Durée d'un message dans le panneau d'écoute.
pub const NOTICE_DURATION: Duration = Duration::from_secs(3);

/// Numéro d'une dictée, porté par chaque événement de son lancement du moteur de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub u64);

/// Un événement du moteur de dictée.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineEvent {
    /// Préparation de la langue (téléchargement du modèle).
    Preparing,
    /// Échec de la préparation de la langue (téléchargement impossible).
    PreparationFailed,
    /// Aucun micro à ouvrir.
    NoMicrophone,
    /// Le micro ouvert.
    MicrophoneOpened(MicrophoneId),
    /// Début de l'écoute.
    Listening,
    /// Texte provisoire : remplace le précédent.
    Provisional(String),
    /// Texte fixé.
    Fixed(String),
    /// Niveau du micro.
    Level(MicLevel),
    /// Toute autre panne.
    Failed,
    /// Fin : toujours le dernier événement.
    Ended,
}

/// Ce que transmet le moteur de dictée : un événement, ou la fermeture de sa sortie sans « fin ».
#[derive(Debug, Clone, PartialEq)]
pub enum EngineSignal {
    /// Un événement.
    Event(EngineEvent),
    /// Sortie du programme fermée (programme terminé) sans « fin ».
    Closed,
}

/// Une demande de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// Le raccourci de dictée : démarre s'il n'y a pas de dictée, arrête sinon (règle `raccourci.bascule`).
    Toggle,
    /// « Démarrer la dictée » dans le menu de l'icône.
    Start,
    /// « Arrêter la dictée » dans le menu de l'icône.
    Stop,
    /// « Réglages… » dans le menu de l'icône.
    OpenSettings,
    /// « Ouvrir l'accueil » dans les Réglages.
    OpenWelcome,
    /// « Quitter » dans le menu de l'icône.
    Quit,
}

/// L'état de la dictée.
#[derive(Debug, Clone, PartialEq)]
pub enum DictationState {
    /// Repos : aucune dictée en cours.
    Idle,
    /// Démarrage : le moteur de dictée est lancé, aucun événement reçu.
    Starting {
        /// La dictée.
        session: SessionId,
        /// La demande de démarrage.
        since: Moment,
        /// La langue de dictée, fixée au démarrage.
        language: DictationLanguage,
    },
    /// Préparation de la langue.
    Preparing {
        /// La dictée.
        session: SessionId,
        /// La langue de dictée, fixée au démarrage.
        language: DictationLanguage,
    },
    /// Écoute.
    Listening {
        /// La dictée.
        session: SessionId,
        /// Le texte reconnu.
        text: RecognizedText,
        /// Le dernier niveau du micro.
        level: MicLevel,
        /// Début de l'écoute ou dernière parole.
        last_speech: Moment,
        /// La langue de dictée, fixée au démarrage.
        language: DictationLanguage,
    },
    /// Fin de l'écoute : l'arrêt est demandé (le moteur de dictée a reçu l'ordre d'arrêt, le panneau est caché, le bip
    /// de fin a sonné) ; la dictée attend que le moteur de dictée ait fini de transcrire, au plus `FINISHING_TIMEOUT`
    /// (règle `dictee.arret-attend-la-transcription`).
    Finishing {
        /// La dictée.
        session: SessionId,
        /// Le texte reconnu jusque-là.
        text: RecognizedText,
        /// L'heure de l'ordre d'arrêt.
        stopped_at: Moment,
        /// La cause de l'arrêt.
        cause: EndCause,
        /// Vrai si « Quitter » a été choisi entre-temps : la fin de l'écoute mène à l'écriture, puis à la fin de
        /// l'application.
        quit_after: bool,
        /// La langue de dictée, fixée au démarrage.
        language: DictationLanguage,
    },
    /// Écriture du texte reconnu.
    Writing {
        /// La dictée.
        session: SessionId,
        /// Le message à montrer une fois le texte écrit.
        after: Option<Notice>,
        /// Début de l'écriture.
        since: Moment,
        /// La langue de dictée, fixée au démarrage.
        language: DictationLanguage,
    },
    /// Écriture du texte reconnu, « Quitter » choisi entre-temps : la fin de l'écriture, ou son délai, mène à la fin
    /// de l'application, sans message.
    WritingBeforeQuit {
        /// La dictée.
        session: SessionId,
        /// Début de l'écriture.
        since: Moment,
    },
    /// « Quitter » choisi : l'application attend la fin des moteurs de dictée.
    Quitting,
    /// Fin de l'application demandée : plus rien ne se passe.
    Quit,
}

impl DictationState {
    /// La dictée en cours, s'il y en a une.
    #[must_use]
    pub const fn session(&self) -> Option<SessionId> {
        match *self {
            Self::Idle | Self::Quitting | Self::Quit => None,
            Self::Starting { session, .. }
            | Self::Preparing { session, .. }
            | Self::Listening { session, .. }
            | Self::Finishing { session, .. }
            | Self::Writing { session, .. }
            | Self::WritingBeforeQuit { session, .. } => Some(session),
        }
    }
}

/// La cause de l'arrêt d'une dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndCause {
    /// Arrêt demandé (raccourci de dictée, menu de l'icône).
    Requested,
    /// Silence.
    Silence,
    /// Arrêt du moteur de dictée.
    EngineStopped,
    /// Aucun micro, annoncé par le moteur de dictée avant l'écoute.
    NoMicrophone,
    /// Échec de la préparation de la langue, annoncé avant l'écoute.
    PreparationFailed,
}

impl EndCause {
    /// Le message qui suit l'arrêt. Seul endroit qui le dit.
    #[must_use]
    pub const fn notice(self) -> Option<Notice> {
        match self {
            Self::Requested | Self::Silence => None,
            Self::EngineStopped => Some(Notice::DictationStopped),
            Self::NoMicrophone => Some(Notice::NoMicrophone),
            Self::PreparationFailed => Some(Notice::PreparationFailed),
        }
    }

    /// Vrai si l'arrêt, demandé pendant l'écoute, attend la fin de la transcription avant d'écrire (règle
    /// `dictee.arret-attend-la-transcription`) : l'arrêt demandé et le silence. L'arrêt du moteur de dictée écrit tout
    /// de suite. Seul endroit qui le dit.
    #[must_use]
    pub const fn waits_for_transcription(self) -> bool {
        matches!(self, Self::Requested | Self::Silence)
    }

    /// Vrai si l'arrêt est suivi du bip de fin. Seul endroit qui le dit.
    #[must_use]
    pub const fn end_beep(self) -> bool {
        !matches!(self, Self::PreparationFailed)
    }
}

/// Un message du panneau d'écoute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// « Impossible de préparer la langue : vérifiez la connexion. »
    PreparationFailed,
    /// « La dictée s'est arrêtée. »
    DictationStopped,
    /// « Aucun micro disponible. »
    NoMicrophone,
    /// « Champ de mot de passe : rien n'a été écrit. »
    SecureInputRefused,
    /// « Le texte n'a pas pu être écrit. »
    WriteFailed,
    /// « Écriture interrompue : l'application a changé. »
    WriteInterrupted,
}

/// Ce que montre le panneau d'écoute. Le voyant n'existe que dans `Listening`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelView {
    /// Panneau caché.
    Hidden,
    /// Démarrage : niveau du micro à 0, sans voyant.
    Starting,
    /// « Préparation de la langue… »
    Preparing,
    /// Écoute : voyant et niveau du micro.
    Listening,
    /// Un message.
    Notice(Notice),
}

/// L'aspect de l'icône de la barre des menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconState {
    /// Repos.
    Idle,
    /// Dictée en cours, du démarrage à la fin de l'écriture.
    Dictating,
}

/// Un bip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beep {
    /// Début de l'écoute.
    Start,
    /// Fin de la dictée.
    End,
}

/// Ce que la dictée demande de faire. Le domaine ne fait rien lui-même.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Lancer le moteur de dictée pour cette dictée, dans cette langue.
    StartEngine(SessionId, DictationLanguage),
    /// Donner l'ordre d'arrêt au moteur de dictée de cette dictée.
    StopEngine(SessionId),
    /// Changer ce que montre le panneau d'écoute.
    Show(PanelView),
    /// Montrer le niveau du micro.
    Level(MicLevel),
    /// Changer l'aspect de l'icône.
    Icon(IconState),
    /// Jouer un bip (là où les bips sont activés).
    Beep(Beep),
    /// Écrire le texte de cette dictée, préparé pour la frappe.
    Write(SessionId, TextToWrite),
    /// Arrêter l'écriture remise à l'écrivain : elle n'a pas répondu dans `WRITE_TIMEOUT` (règle
    /// `ecriture.jamais-apres-expiration`).
    StopExpiredWrite,
    /// La dictée s'arrête, pour cette cause.
    Ended(EndCause),
    /// Ouvrir les Réglages.
    OpenSettings,
    /// Ouvrir l'accueil.
    OpenWelcome,
    /// Terminer l'application : tous les moteurs de dictée sont finis.
    QuitApplication,
}

/// Les effets d'une entrée, dans l'ordre.
pub type Step = Vec<Effect>;

/// La dictée : une seule valeur, qui reçoit chaque entrée l'une après l'autre et dit quoi faire. Elle garde aussi ce
/// qui est montré (panneau d'écoute, icône) pour n'en demander un changement que s'il change, et l'échéance du message.
#[derive(Debug, Clone)]
pub struct Dictation {
    state: DictationState,
    last_session: SessionId,
    panel: PanelView,
    icon: IconState,
    notice_until: Option<Moment>,
}

impl Default for Dictation {
    fn default() -> Self {
        Self::new()
    }
}

impl Dictation {
    /// Au repos, rien de montré.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: DictationState::Idle,
            last_session: SessionId(0),
            panel: PanelView::Hidden,
            icon: IconState::Idle,
            notice_until: None,
        }
    }

    /// L'état courant.
    #[must_use]
    pub const fn state(&self) -> &DictationState {
        &self.state
    }

    /// Une demande de l'utilisateur. Au repos, `Toggle` et `Start` démarrent une dictée ; pendant une dictée, `Toggle`
    /// et `Stop` l'arrêtent ; pendant l'écriture, ils sont ignorés (règles `raccourci.bascule`,
    /// `dictee.une-seule-a-la-fois`). `OpenSettings` et `OpenWelcome` demandent les Réglages ou l'accueil sans toucher
    /// la dictée ; `Quit` mène à la fin de l'application. Après `Quit`, toute demande est ignorée.
    /// `next_language` est la langue de la prochaine dictée : seule une demande qui démarre une dictée la prend, et
    /// la dictée la garde jusqu'à sa fin (règle `langue-de-dictee.fixe-pendant-la-dictee`).
    pub fn request(
        &mut self,
        request: Request,
        now: Moment,
        next_language: &DictationLanguage,
    ) -> Step {
        let mut step = Vec::new();
        if self.quit_chosen() {
            return step;
        }
        match (&self.state, request) {
            _ if self.starts(request) => self.start(now, next_language, &mut step),
            (_, Request::OpenSettings) => step.push(Effect::OpenSettings),
            (_, Request::OpenWelcome) => step.push(Effect::OpenWelcome),
            (_, Request::Quit) => self.quit(&mut step),
            (
                DictationState::Starting { session, .. }
                | DictationState::Preparing { session, .. }
                | DictationState::Listening { session, .. },
                Request::Toggle | Request::Stop,
            ) => self.stop(*session, EndCause::Requested, now, &mut step),
            _ => {}
        }
        step
    }

    /// Vrai si « Quitter » a été choisi.
    const fn quit_chosen(&self) -> bool {
        matches!(
            self.state,
            DictationState::Finishing {
                quit_after: true,
                ..
            } | DictationState::WritingBeforeQuit { .. }
                | DictationState::Quitting
                | DictationState::Quit
        )
    }

    /// « Quitter » : pendant la fin de l'écoute ou l'écriture, la laisser finir ; sinon ordre d'arrêt au moteur de dictée s'il y a une
    /// dictée, panneau caché, sans bip, sans message, sans écriture et sans changer l'icône (exception « Quitter » de
    /// la règle `dictee.tout-arret-ecrit`).
    fn quit(&mut self, step: &mut Step) {
        let state = std::mem::replace(&mut self.state, DictationState::Quitting);
        match state {
            DictationState::Writing { session, since, .. } => {
                self.state = DictationState::WritingBeforeQuit { session, since };
            }
            DictationState::Starting { session, .. }
            | DictationState::Preparing { session, .. }
            | DictationState::Listening { session, .. } => step.push(Effect::StopEngine(session)),
            DictationState::Finishing {
                session,
                text,
                stopped_at,
                cause,
                language,
                ..
            } => {
                self.state = DictationState::Finishing {
                    session,
                    text,
                    stopped_at,
                    cause,
                    quit_after: true,
                    language,
                };
            }
            DictationState::Idle
            | DictationState::WritingBeforeQuit { .. }
            | DictationState::Quitting
            | DictationState::Quit => {}
        }
        self.notice_until = None;
        self.show(PanelView::Hidden, step);
    }

    /// Tous les moteurs de dictée sont finis : après « Quitter », la fin de l'application est demandée, une seule fois.
    pub fn engines_finished(&mut self) -> Step {
        if self.state == DictationState::Quitting {
            self.state = DictationState::Quit;
            vec![Effect::QuitApplication]
        } else {
            Vec::new()
        }
    }

    /// Vrai si la demande démarre une dictée : `Toggle` ou `Start` au repos (règle `raccourci.bascule`). Le cas
    /// d'usage s'en sert pour vérifier les autorisations avant le démarrage.
    #[must_use]
    pub const fn starts(&self, request: Request) -> bool {
        matches!(
            (&self.state, request),
            (DictationState::Idle, Request::Toggle | Request::Start)
        )
    }

    /// Un signal du moteur de dictée de la dictée `session`. Celui d'une autre dictée, ou reçu pendant l'écriture ou au
    /// repos, est ignoré.
    pub fn engine(&mut self, session: SessionId, signal: EngineSignal, now: Moment) -> Step {
        let mut step = Vec::new();
        let event = match signal {
            EngineSignal::Closed => None,
            EngineSignal::Event(event) => Some(event),
        };
        match &mut self.state {
            DictationState::Listening {
                session: current,
                text,
                level,
                last_speech,
                ..
            } if *current == session => {
                if let Some(cause) = Self::hear(text, level, last_speech, event, now, &mut step) {
                    self.stop(session, cause, now, &mut step);
                }
            }
            DictationState::Finishing {
                session: current,
                text,
                ..
            } if *current == session => {
                if Self::collect(text, event) {
                    self.finish(now, &mut step);
                }
            }
            DictationState::Starting {
                session: current,
                language,
                ..
            }
            | DictationState::Preparing {
                session: current,
                language,
            } if *current == session => {
                let language = language.clone();
                self.before_listening(session, language, event, now, &mut step);
            }
            _ => {}
        }
        step
    }

    /// Un événement du moteur de dictée (`None` : sortie fermée) en démarrage ou en préparation de la langue ;
    /// `language` est celle de la dictée, gardée par l'état suivant.
    fn before_listening(
        &mut self,
        session: SessionId,
        language: DictationLanguage,
        event: Option<EngineEvent>,
        now: Moment,
        step: &mut Step,
    ) {
        match event {
            Some(EngineEvent::Preparing) => {
                self.state = DictationState::Preparing { session, language };
                self.show(PanelView::Preparing, step);
            }
            Some(EngineEvent::Listening) => self.listen(session, language, now, step),
            Some(EngineEvent::PreparationFailed) => {
                self.stop(session, EndCause::PreparationFailed, now, step)
            }
            Some(EngineEvent::NoMicrophone) => {
                self.stop(session, EndCause::NoMicrophone, now, step)
            }
            Some(EngineEvent::Failed | EngineEvent::Ended) | None => {
                self.stop(session, EndCause::EngineStopped, now, step);
            }
            Some(
                EngineEvent::MicrophoneOpened(_)
                | EngineEvent::Provisional(_)
                | EngineEvent::Fixed(_)
                | EngineEvent::Level(_),
            ) => {}
        }
    }

    /// Un événement du moteur de dictée (`None` : sortie fermée) pendant l'écoute ; rend la cause de l'arrêt s'il
    /// arrête la dictée. Seule une parole relance le délai de silence (règle `dictee.silence-arrete`) ; toute fin du
    /// moteur de dictée est un arrêt du moteur de dictée.
    fn hear(
        text: &mut RecognizedText,
        level: &mut MicLevel,
        last_speech: &mut Moment,
        event: Option<EngineEvent>,
        now: Moment,
        step: &mut Step,
    ) -> Option<EndCause> {
        match event {
            Some(EngineEvent::Provisional(provisional)) => {
                if is_speech(&provisional) {
                    *last_speech = now;
                }
                text.set_provisional(provisional);
            }
            Some(EngineEvent::Fixed(fixed)) => {
                if is_speech(&fixed) {
                    *last_speech = now;
                }
                text.add_fixed(fixed);
            }
            Some(EngineEvent::Level(new_level)) => {
                *level = new_level;
                step.push(Effect::Level(new_level));
            }
            Some(
                EngineEvent::Failed
                | EngineEvent::Ended
                | EngineEvent::PreparationFailed
                | EngineEvent::NoMicrophone,
            )
            | None => return Some(EndCause::EngineStopped),
            Some(
                EngineEvent::Preparing | EngineEvent::Listening | EngineEvent::MicrophoneOpened(_),
            ) => {}
        }
        None
    }

    /// Un événement du moteur de dictée (`None` : sortie fermée) pendant la fin de l'écoute : les textes provisoires et
    /// fixés suivent les règles de l'écoute (sans relancer le silence) ; rend vrai si le moteur de dictée a fini
    /// (« fin », « échec », sortie fermée) ; tout autre événement est sans effet.
    fn collect(text: &mut RecognizedText, event: Option<EngineEvent>) -> bool {
        match event {
            Some(EngineEvent::Provisional(provisional)) => text.set_provisional(provisional),
            Some(EngineEvent::Fixed(fixed)) => text.add_fixed(fixed),
            Some(EngineEvent::Failed | EngineEvent::Ended) | None => return true,
            Some(
                EngineEvent::Preparing
                | EngineEvent::PreparationFailed
                | EngineEvent::NoMicrophone
                | EngineEvent::MicrophoneOpened(_)
                | EngineEvent::Listening
                | EngineEvent::Level(_),
            ) => {}
        }
        false
    }

    /// Le moteur de dictée de la dictée `session` n'a pas pu être lancé : c'est un arrêt du moteur de dictée.
    pub fn launch_failed(&mut self, session: SessionId, now: Moment) -> Step {
        let mut step = Vec::new();
        if matches!(self.state, DictationState::Starting { session: current, .. } if current == session)
        {
            self.stop(session, EndCause::EngineStopped, now, &mut step);
        }
        step
    }

    /// L'écriture du texte reconnu de la dictée `session` est finie, avec ce résultat : retour au repos, puis le
    /// message s'il y en a un. Une réponse qui n'est pas celle de l'écriture en cours est ignorée.
    /// Après « Quitter », la fin de l'écriture mène à la fin de l'application, sans message.
    pub fn written(&mut self, session: SessionId, outcome: WriteOutcome, now: Moment) -> Step {
        let mut step = Vec::new();
        match self.state {
            DictationState::Writing {
                session: current,
                after,
                ..
            } if current == session => {
                self.state = DictationState::Idle;
                self.end_display(Self::after_writing(outcome, after), now, &mut step);
            }
            DictationState::WritingBeforeQuit {
                session: current, ..
            } if current == session => self.state = DictationState::Quitting,
            _ => {}
        }
        step
    }

    /// Le message qui suit l'écriture. Seul endroit qui le décide : le message d'un refus ou d'un échec remplace celui
    /// de l'arrêt.
    const fn after_writing(outcome: WriteOutcome, after: Option<Notice>) -> Option<Notice> {
        match outcome {
            WriteOutcome::Written => after,
            WriteOutcome::SecureInput => Some(Notice::SecureInputRefused),
            WriteOutcome::Failed => Some(Notice::WriteFailed),
            WriteOutcome::Interrupted => Some(Notice::WriteInterrupted),
        }
    }

    /// L'heure avance : délais échus du démarrage (arrêt du moteur de dictée), du silence, de la fin de l'écoute, de
    /// l'écriture (ordre d'arrêt de l'écriture expirée, puis échec) et du message.
    pub fn tick(&mut self, now: Moment) -> Step {
        let mut step = Vec::new();
        match self.state {
            DictationState::Starting { session, since, .. }
                if now >= since.after(STARTING_TIMEOUT) =>
            {
                self.stop(session, EndCause::EngineStopped, now, &mut step);
            }
            DictationState::Listening {
                session,
                last_speech,
                ..
            } if now >= last_speech.after(SILENCE_TIMEOUT) => {
                self.stop(session, EndCause::Silence, now, &mut step);
            }
            DictationState::Finishing { stopped_at, .. }
                if now >= stopped_at.after(FINISHING_TIMEOUT) =>
            {
                self.finish(now, &mut step);
            }
            DictationState::Writing { session, since, .. }
            | DictationState::WritingBeforeQuit { session, since }
                if now >= since.after(WRITE_TIMEOUT) =>
            {
                step.push(Effect::StopExpiredWrite);
                step.extend(self.written(session, WriteOutcome::Failed, now));
            }
            _ => {}
        }
        if self.notice_until.is_some_and(|until| now >= until) {
            self.notice_until = None;
            self.show(PanelView::Hidden, &mut step);
        }
        step
    }

    /// La plus proche échéance, s'il y en a une : fin du démarrage, silence, fin de l'écoute, fin de l'écriture, fin du message.
    #[must_use]
    pub fn deadline(&self) -> Option<Moment> {
        let state_deadline = match self.state {
            DictationState::Starting { since, .. } => Some(since.after(STARTING_TIMEOUT)),
            DictationState::Listening { last_speech, .. } => {
                Some(last_speech.after(SILENCE_TIMEOUT))
            }
            DictationState::Finishing { stopped_at, .. } => {
                Some(stopped_at.after(FINISHING_TIMEOUT))
            }
            DictationState::Writing { since, .. }
            | DictationState::WritingBeforeQuit { since, .. } => Some(since.after(WRITE_TIMEOUT)),
            DictationState::Idle
            | DictationState::Preparing { .. }
            | DictationState::Quitting
            | DictationState::Quit => None,
        };
        state_deadline.into_iter().chain(self.notice_until).min()
    }

    fn start(&mut self, now: Moment, language: &DictationLanguage, step: &mut Step) {
        let session = SessionId(self.last_session.0 + 1);
        self.last_session = session;
        self.state = DictationState::Starting {
            session,
            since: now,
            language: language.clone(),
        };
        self.notice_until = None;
        self.show(PanelView::Starting, step);
        self.set_icon(IconState::Dictating, step);
        step.push(Effect::StartEngine(session, language.clone()));
    }

    fn listen(
        &mut self,
        session: SessionId,
        language: DictationLanguage,
        now: Moment,
        step: &mut Step,
    ) {
        self.state = DictationState::Listening {
            session,
            text: RecognizedText::default(),
            level: MicLevel::ZERO,
            last_speech: now,
            language,
        };
        self.show(PanelView::Listening, step);
        step.push(Effect::Beep(Beep::Start));
    }

    /// Arrête la dictée en cours : ordre d'arrêt au moteur de dictée et bip de fin (règle `dictee.tout-arret-ecrit`).
    /// Un arrêt demandé ou au silence, pendant l'écoute, commence la fin de l'écoute : le panneau est caché et l'écriture
    /// attend la fin de la transcription (règle `dictee.arret-attend-la-transcription`). Tout autre arrêt écrit tout
    /// de suite le texte reconnu s'il y a quelque chose à écrire (règle `ecriture.rien-si-texte-vide`), sinon retour
    /// au repos tout de suite.
    fn stop(&mut self, session: SessionId, cause: EndCause, now: Moment, step: &mut Step) {
        let state = std::mem::replace(&mut self.state, DictationState::Idle);
        step.push(Effect::StopEngine(session));
        let (text, language) = match state {
            DictationState::Listening { text, language, .. } if cause.waits_for_transcription() => {
                self.state = DictationState::Finishing {
                    session,
                    text,
                    stopped_at: now,
                    cause,
                    quit_after: false,
                    language,
                };
                self.show(PanelView::Hidden, step);
                Self::end_beep(cause, step);
                step.push(Effect::Ended(cause));
                return;
            }
            DictationState::Listening { text, language, .. } => (Some(text), Some(language)),
            _ => (None, None),
        };
        let to_write = text.zip(language).and_then(|(text, language)| {
            TextToWrite::from_recognized(&text.text()).map(|text| (text, language))
        });
        if let Some((text, language)) = to_write {
            self.state = DictationState::Writing {
                session,
                after: cause.notice(),
                since: now,
                language,
            };
            self.show(PanelView::Hidden, step);
            Self::end_beep(cause, step);
            step.push(Effect::Write(session, text));
        } else {
            self.end_display(cause.notice(), now, step);
            Self::end_beep(cause, step);
        }
        step.push(Effect::Ended(cause));
    }

    /// La fin de l'écoute est finie (« fin », « échec », sortie fermée ou délai) : le texte reconnu s'écrit s'il n'est
    /// pas vide, sinon retour au repos, sans message. Après « Quitter », l'écriture mène à la fin de l'application ; sans
    /// rien à écrire, elle y mène tout de suite.
    fn finish(&mut self, now: Moment, step: &mut Step) {
        let state = std::mem::replace(&mut self.state, DictationState::Idle);
        let DictationState::Finishing {
            session,
            text,
            cause,
            quit_after,
            language,
            ..
        } = state
        else {
            self.state = state;
            return;
        };
        match (TextToWrite::from_recognized(&text.text()), quit_after) {
            (Some(text), true) => {
                self.state = DictationState::WritingBeforeQuit {
                    session,
                    since: now,
                };
                step.push(Effect::Write(session, text));
            }
            (Some(text), false) => {
                self.state = DictationState::Writing {
                    session,
                    after: cause.notice(),
                    since: now,
                    language,
                };
                step.push(Effect::Write(session, text));
            }
            (None, true) => self.state = DictationState::Quitting,
            (None, false) => self.end_display(cause.notice(), now, step),
        }
    }

    fn end_beep(cause: EndCause, step: &mut Step) {
        if cause.end_beep() {
            step.push(Effect::Beep(Beep::End));
        }
    }

    /// Le retour au repos à l'écran : le message s'il y en a un (pour `NOTICE_DURATION`), sinon le panneau caché ;
    /// puis l'icône au repos.
    fn end_display(&mut self, notice: Option<Notice>, now: Moment, step: &mut Step) {
        if let Some(notice) = notice {
            self.notice_until = Some(now.after(NOTICE_DURATION));
            self.show(PanelView::Notice(notice), step);
        } else {
            self.show(PanelView::Hidden, step);
        }
        self.set_icon(IconState::Idle, step);
    }

    fn show(&mut self, view: PanelView, step: &mut Step) {
        if self.panel != view {
            self.panel = view;
            step.push(Effect::Show(view));
        }
    }

    fn set_icon(&mut self, icon: IconState, step: &mut Step) {
        if self.icon != icon {
            self.icon = icon;
            step.push(Effect::Icon(icon));
        }
    }
}
