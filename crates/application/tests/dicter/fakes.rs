//! Faux ports du cas d'usage `Dictate` : chacun garde ce qu'il a reçu, sous un verrou partagé avec le test, pour que
//! le cas d'usage puisse aussi tourner sur son propre fil (`run`).

use application::ports::{
    BeepPlayer, BeepUnavailable, Clock, DictationDisplay, EngineRequest, EngineSession, EngineSink,
    EngineUnavailable, MicrophoneCatalog, Moment, PermissionsSource, SecureInputState,
    SettingsFileError, SettingsStore, TextWriter, Transcriber, WriteDone,
};
use domain::dictation::{Beep, EngineSignal, IconState, MicLevel, PanelView, SessionId};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{
    LocalDateTime, Microphone, MicrophoneId, SetAsideName, Settings, SettingsRead,
};
use domain::writing::{SecureInput, TextToWrite, WriteOutcome};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Attente la plus longue d'un test qui fait tourner le cas d'usage sur son propre fil.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// Une valeur partagée entre un faux et le test ; chaque changement réveille qui l'attend.
#[derive(Debug, Default)]
pub(crate) struct Shared<T> {
    inner: Arc<(Mutex<T>, Condvar)>,
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> Shared<T> {
    fn new(value: T) -> Self {
        Self {
            inner: Arc::new((Mutex::new(value), Condvar::new())),
        }
    }

    pub(crate) fn with<R>(&self, change: impl FnOnce(&mut T) -> R) -> R {
        let (lock, changed) = &*self.inner;
        let result = change(&mut lock.lock().expect("verrou d'un faux"));
        changed.notify_all();
        result
    }

    /// Attend au plus `LONGEST_WAIT` que `reached` soit vrai ; échoue sinon.
    pub(crate) fn wait_until(&self, what: &str, reached: impl Fn(&T) -> bool) {
        let (lock, changed) = &*self.inner;
        let guard = lock.lock().expect("verrou d'un faux");
        let (_guard, result) = changed
            .wait_timeout_while(guard, LONGEST_WAIT, |value| !reached(value))
            .expect("verrou d'un faux");
        assert!(!result.timed_out(), "{what} : toujours pas après 5 s");
    }
}

/// Fausse horloge : l'heure ne bouge que par le test, ou d'un pas fixe à chaque lecture (`auto_advance_ms`).
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeClock {
    state: Shared<ClockState>,
}

#[derive(Debug, Default)]
struct ClockState {
    now_ms: u64,
    auto_advance_ms: u64,
}

impl FakeClock {
    pub(crate) fn set_ms(&self, ms: u64) {
        self.state.with(|clock| clock.now_ms = ms);
    }

    pub(crate) fn now_ms(&self) -> u64 {
        self.state.with(|clock| clock.now_ms)
    }

    pub(crate) fn advance_on_each_read_ms(&self, ms: u64) {
        self.state.with(|clock| clock.auto_advance_ms = ms);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Moment {
        self.state.with(|clock| {
            let now = clock.now_ms;
            clock.now_ms += clock.auto_advance_ms;
            Moment::from_millis(now)
        })
    }

    fn wait(&self, duration: Duration) {
        let ms = u64::try_from(duration.as_millis()).expect("durée raisonnable");
        self.state.with(|clock| clock.now_ms += ms);
    }

    fn local_now(&self) -> Option<LocalDateTime> {
        panic!("la dictée ne lit jamais l'heure locale")
    }
}

/// Ce qu'a vécu un lancement du faux moteur de dictée.
struct Launch {
    request: EngineRequest,
    sink: Option<EngineSink>,
    stopped_at_ms: Vec<u64>,
    killed_at_ms: Option<u64>,
    finished: bool,
}

impl std::fmt::Debug for Launch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Launch")
            .field("request", &self.request)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Default)]
struct EngineState {
    launch_fails: bool,
    ignores_stop: bool,
    script: Option<Vec<EngineSignal>>,
    launches: Vec<Launch>,
}

/// Faux moteur de dictée : garde le récepteur de chaque lancement pour que le test y envoie des signaux (ou rejoue
/// une suite écrite d'avance dès le lancement) ; note les ordres d'arrêt et la fin forcée, à l'heure de l'horloge.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeEngine {
    state: Shared<EngineState>,
    clock: FakeClock,
}

impl FakeEngine {
    pub(crate) fn new(clock: FakeClock) -> Self {
        Self {
            state: Shared::default(),
            clock,
        }
    }

    /// Le programme ne peut pas être lancé.
    pub(crate) fn fails_to_launch(&self) {
        self.state.with(|engine| engine.launch_fails = true);
    }

    /// Le programme ignore l'ordre d'arrêt : seule la fin forcée le termine.
    pub(crate) fn ignores_stop(&self) {
        self.state.with(|engine| engine.ignores_stop = true);
    }

    /// Chaque lancement envoie aussitôt ces signaux, puis le programme est terminé.
    pub(crate) fn replays(&self, signals: Vec<EngineSignal>) {
        self.state.with(|engine| engine.script = Some(signals));
    }

    pub(crate) fn requests(&self) -> Vec<EngineRequest> {
        self.state.with(|engine| {
            engine
                .launches
                .iter()
                .map(|launch| launch.request.clone())
                .collect()
        })
    }

    pub(crate) fn launches(&self) -> usize {
        self.state.with(|engine| engine.launches.len())
    }

    /// Le numéro de la dictée du lancement `index` (0 : le premier).
    pub(crate) fn session(&self, index: usize) -> SessionId {
        self.state
            .with(|engine| engine.launches[index].request.session)
    }

    pub(crate) fn wait_for_launch(&self) {
        self.state
            .wait_until("lancement du moteur de dictée", |engine| {
                !engine.launches.is_empty()
            });
    }

    /// Le signal `signal`, envoyé par le dernier lancement.
    pub(crate) fn send(&self, signal: EngineSignal) {
        let last = self
            .launches()
            .checked_sub(1)
            .expect("le moteur de dictée a été lancé");
        self.send_from(last, signal);
    }

    /// Le signal `signal`, envoyé par le lancement `index`.
    pub(crate) fn send_from(&self, index: usize, signal: EngineSignal) {
        let mut sink = self
            .state
            .with(|engine| engine.launches[index].sink.take())
            .expect("le moteur de dictée de ce lancement envoie encore");
        sink(signal);
        self.state
            .with(|engine| engine.launches[index].sink = Some(sink));
    }

    pub(crate) fn stops_ms(&self, index: usize) -> Vec<u64> {
        self.state
            .with(|engine| engine.launches[index].stopped_at_ms.clone())
    }

    pub(crate) fn killed_at_ms(&self, index: usize) -> Option<u64> {
        self.state
            .with(|engine| engine.launches[index].killed_at_ms)
    }
}

impl Transcriber for FakeEngine {
    fn start(
        &mut self,
        request: EngineRequest,
        mut sink: EngineSink,
    ) -> Result<Box<dyn EngineSession + Send>, EngineUnavailable> {
        let (fails, script) = self
            .state
            .with(|engine| (engine.launch_fails, engine.script.clone()));
        let index = self.state.with(|engine| {
            engine.launches.push(Launch {
                request,
                sink: None,
                stopped_at_ms: Vec::new(),
                killed_at_ms: None,
                finished: fails,
            });
            engine.launches.len() - 1
        });
        if fails {
            return Err(EngineUnavailable);
        }
        if let Some(script) = script {
            for signal in script {
                sink(signal);
            }
            self.state
                .with(|engine| engine.launches[index].finished = true);
        } else {
            self.state
                .with(|engine| engine.launches[index].sink = Some(sink));
        }
        Ok(Box::new(FakeEngineSession {
            index,
            state: self.state.clone(),
            clock: self.clock.clone(),
        }))
    }
}

#[derive(Debug)]
struct FakeEngineSession {
    index: usize,
    state: Shared<EngineState>,
    clock: FakeClock,
}

impl EngineSession for FakeEngineSession {
    fn stop(&self) {
        let now = self.clock.now_ms();
        self.state.with(|engine| {
            let ignores_stop = engine.ignores_stop;
            let launch = &mut engine.launches[self.index];
            launch.stopped_at_ms.push(now);
            if !ignores_stop {
                launch.finished = true;
            }
        });
    }

    fn kill(&self) {
        let now = self.clock.now_ms();
        self.state.with(|engine| {
            let launch = &mut engine.launches[self.index];
            launch.killed_at_ms = Some(now);
            launch.finished = true;
            launch.sink = None;
        });
    }

    fn is_finished(&self) -> bool {
        self.state
            .with(|engine| engine.launches[self.index].finished)
    }
}

#[derive(Default)]
struct WriterState {
    slow: bool,
    fails: bool,
    texts: Vec<String>,
    pending: Vec<WriteDone>,
}

/// Faux écrivain : garde chaque texte remis et répond aussitôt (texte écrit, ou échec) ; lent, il garde la fin de
/// l'écriture jusqu'à ce que le test réponde (muet tant qu'il ne répond pas).
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeWriter {
    state: Shared<WriterState>,
}

impl std::fmt::Debug for WriterState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WriterState")
            .field("texts", &self.texts)
            .finish_non_exhaustive()
    }
}

impl FakeWriter {
    pub(crate) fn slow(&self) {
        self.state.with(|writer| writer.slow = true);
    }

    /// Chaque écriture échoue.
    pub(crate) fn fails(&self) {
        self.state.with(|writer| writer.fails = true);
    }

    pub(crate) fn texts(&self) -> Vec<String> {
        self.state.with(|writer| writer.texts.clone())
    }

    pub(crate) fn wait_for_text(&self) {
        self.state.wait_until("texte remis à l'écrivain", |writer| {
            !writer.texts.is_empty()
        });
    }

    /// Termine les écritures en cours : texte écrit.
    pub(crate) fn finish(&self) {
        self.answer(WriteOutcome::Written);
    }

    /// Répond `outcome` aux écritures en cours.
    pub(crate) fn answer(&self, outcome: WriteOutcome) {
        let pending = self
            .state
            .with(|writer| std::mem::take(&mut writer.pending));
        for done in pending {
            done(outcome);
        }
    }
}

impl TextWriter for FakeWriter {
    fn write(&self, text: TextToWrite, done: WriteDone) {
        let answer = self.state.with(|writer| {
            writer.texts.push(text.into_string());
            if writer.slow {
                writer.pending.push(done);
                None
            } else if writer.fails {
                Some((done, WriteOutcome::Failed))
            } else {
                Some((done, WriteOutcome::Written))
            }
        });
        if let Some((done, outcome)) = answer {
            done(outcome);
        }
    }
}

#[derive(Debug)]
struct SecureInputFake {
    state: SecureInput,
    reads: usize,
}

/// Faux état de la saisie sécurisée, changeable pendant le test ; compte ses lectures.
#[derive(Debug, Clone)]
pub(crate) struct FakeSecureInput {
    state: Shared<SecureInputFake>,
}

impl Default for FakeSecureInput {
    fn default() -> Self {
        Self {
            state: Shared::new(SecureInputFake {
                state: SecureInput::Inactive,
                reads: 0,
            }),
        }
    }
}

impl FakeSecureInput {
    pub(crate) fn set(&self, state: SecureInput) {
        self.state.with(|secure_input| secure_input.state = state);
    }

    pub(crate) fn reads(&self) -> usize {
        self.state.with(|secure_input| secure_input.reads)
    }
}

impl SecureInputState for FakeSecureInput {
    fn read(&self) -> SecureInput {
        self.state.with(|secure_input| {
            secure_input.reads += 1;
            secure_input.state
        })
    }
}

#[derive(Debug, Default)]
struct BeepState {
    fails: bool,
    played: Vec<Beep>,
    attempts: usize,
}

/// Faux lecteur de sons : garde les bips joués ; peut échouer à chaque bip.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeBeeps {
    state: Shared<BeepState>,
}

impl FakeBeeps {
    pub(crate) fn fails(&self) {
        self.state.with(|beeps| beeps.fails = true);
    }

    pub(crate) fn played(&self) -> Vec<Beep> {
        self.state.with(|beeps| beeps.played.clone())
    }

    pub(crate) fn attempts(&self) -> usize {
        self.state.with(|beeps| beeps.attempts)
    }
}

impl BeepPlayer for FakeBeeps {
    fn play(&self, beep: Beep) -> Result<(), BeepUnavailable> {
        self.state.with(|beeps| {
            beeps.attempts += 1;
            if beeps.fails {
                Err(BeepUnavailable)
            } else {
                beeps.played.push(beep);
                Ok(())
            }
        })
    }
}

/// Un appel reçu par le faux affichage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Shown {
    Panel(PanelView),
    Level(MicLevel),
    Icon(IconState),
    Welcome,
    Settings,
    QuitApplication,
}

/// Faux affichage (panneau d'écoute, icône et son menu, accueil) : garde chaque appel dans l'ordre.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeDisplay {
    log: Shared<Vec<Shown>>,
}

impl FakeDisplay {
    pub(crate) fn log(&self) -> Vec<Shown> {
        self.log.with(|log| log.clone())
    }

    pub(crate) fn panels(&self) -> Vec<PanelView> {
        self.log()
            .into_iter()
            .filter_map(|shown| match shown {
                Shown::Panel(view) => Some(view),
                _ => None,
            })
            .collect()
    }

    /// Ce que montre le panneau d'écoute : la dernière vue reçue, caché sinon.
    pub(crate) fn panel(&self) -> PanelView {
        self.panels().last().copied().unwrap_or(PanelView::Hidden)
    }

    /// Le voyant d'écoute n'existe que dans la vue de l'écoute.
    pub(crate) fn shows_indicator(&self) -> bool {
        self.panel() == PanelView::Listening
    }

    pub(crate) fn levels(&self) -> Vec<f32> {
        self.log()
            .into_iter()
            .filter_map(|shown| match shown {
                Shown::Level(level) => Some(level.value()),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn icons(&self) -> Vec<IconState> {
        self.log()
            .into_iter()
            .filter_map(|shown| match shown {
                Shown::Icon(icon) => Some(icon),
                _ => None,
            })
            .collect()
    }

    /// L'aspect de l'icône : le dernier reçu, repos sinon.
    pub(crate) fn icon(&self) -> IconState {
        self.icons().last().copied().unwrap_or(IconState::Idle)
    }

    /// Ce que propose le menu de l'icône, déduit de l'aspect de l'icône comme dans l'interface réelle.
    pub(crate) fn menu_item(&self) -> &'static str {
        match self.icon() {
            IconState::Idle => "Démarrer la dictée",
            IconState::Dictating => "Arrêter la dictée",
        }
    }

    fn count(&self, wanted: Shown) -> usize {
        self.log().iter().filter(|shown| **shown == wanted).count()
    }

    pub(crate) fn welcomes(&self) -> usize {
        self.count(Shown::Welcome)
    }

    /// Nombre de demandes d'ouverture des Réglages.
    pub(crate) fn settings_opened(&self) -> usize {
        self.count(Shown::Settings)
    }

    /// Nombre de demandes de fin de l'application.
    pub(crate) fn quits(&self) -> usize {
        self.count(Shown::QuitApplication)
    }

    /// Attend la demande de fin de l'application.
    pub(crate) fn wait_for_quit(&self) {
        self.log.wait_until("fin de l'application demandée", |log| {
            log.contains(&Shown::QuitApplication)
        });
    }

    /// Attend que les dernières vues du panneau d'écoute soient `views`.
    pub(crate) fn wait_for_panels_ending(&self, views: &[PanelView]) {
        self.log.wait_until("vues du panneau d'écoute", |log| {
            let panels: Vec<Shown> = log
                .iter()
                .filter(|shown| matches!(shown, Shown::Panel(_)))
                .copied()
                .collect();
            let wanted: Vec<Shown> = views.iter().map(|view| Shown::Panel(*view)).collect();
            panels.ends_with(&wanted)
        });
    }
}

impl DictationDisplay for FakeDisplay {
    fn show_panel(&self, view: PanelView) {
        self.log.with(|log| log.push(Shown::Panel(view)));
    }

    fn show_level(&self, level: MicLevel) {
        self.log.with(|log| log.push(Shown::Level(level)));
    }

    fn show_icon(&self, state: IconState) {
        self.log.with(|log| log.push(Shown::Icon(state)));
    }

    fn open_welcome(&self) {
        self.log.with(|log| log.push(Shown::Welcome));
    }

    fn open_settings(&self) {
        self.log.with(|log| log.push(Shown::Settings));
    }

    fn quit_application(&self) {
        self.log.with(|log| log.push(Shown::QuitApplication));
    }
}

/// Faux état des autorisations, changeable pendant le test.
#[derive(Debug, Clone)]
pub(crate) struct FakePermissions {
    state: Shared<Permissions>,
}

impl Default for FakePermissions {
    fn default() -> Self {
        Self {
            state: Shared::new(Permissions {
                microphone: PermissionState::Granted,
                accessibility: AccessibilityState::Granted,
            }),
        }
    }
}

impl FakePermissions {
    pub(crate) fn set(&self, microphone: PermissionState, accessibility: AccessibilityState) {
        self.state.with(|permissions| {
            *permissions = Permissions {
                microphone,
                accessibility,
            };
        });
    }
}

impl PermissionsSource for FakePermissions {
    fn current(&self) -> Permissions {
        self.state.with(|permissions| *permissions)
    }
}

/// Faux réglages, changeables pendant le test.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeSettings {
    state: Shared<Settings>,
}

impl FakeSettings {
    pub(crate) fn change(&self, change: impl FnOnce(&mut Settings)) {
        self.state.with(change);
    }

    pub(crate) fn current(&self) -> Settings {
        self.state.with(|settings| settings.clone())
    }
}

impl SettingsStore for FakeSettings {
    fn read(&mut self) -> SettingsRead {
        SettingsRead::Readable(self.current().stored_fields())
    }

    fn set_aside(&mut self, _at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        panic!("la dictée ne met jamais le fichier des réglages de côté")
    }

    fn write(&mut self, _settings: &Settings) -> Result<(), SettingsFileError> {
        panic!("la dictée n'écrit jamais le fichier des réglages")
    }
}

#[derive(Debug, Default)]
struct CatalogState {
    connected: Vec<MicrophoneId>,
    asked: usize,
}

/// Faux catalogue des micros : les micros branchés, et le nombre de fois où il a été interrogé.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeCatalog {
    state: Shared<CatalogState>,
}

impl FakeCatalog {
    pub(crate) fn connect(&self, microphones: Vec<MicrophoneId>) {
        self.state.with(|catalog| catalog.connected = microphones);
    }

    pub(crate) fn asked(&self) -> usize {
        self.state.with(|catalog| catalog.asked)
    }
}

impl MicrophoneCatalog for FakeCatalog {
    fn connected(&self) -> Vec<Microphone> {
        self.state.with(|catalog| {
            catalog.asked += 1;
            catalog
                .connected
                .iter()
                .map(|id| Microphone {
                    id: id.clone(),
                    name: id.0.clone(),
                })
                .collect()
        })
    }
}
