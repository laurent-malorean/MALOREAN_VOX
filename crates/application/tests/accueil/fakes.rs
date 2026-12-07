//! Faux ports du cas d'usage `Welcome` : chacun garde ce qu'il a reçu, sous un verrou partagé avec le test ; chaque
//! changement réveille qui l'attend, pour les tests où un autre fil répond.

use application::ports::{
    MicrophoneAnswer, PermissionRequester, PermissionsSource, SystemSettingsOpener,
    SystemSettingsUnavailable, WelcomeDisplay,
};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::welcome::{SystemSettingsPage, WelcomeView};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Attente la plus longue d'une réponse venue d'un autre fil.
pub(crate) const LONGEST_WAIT: Duration = Duration::from_secs(5);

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

pub(crate) const fn permissions(
    microphone: PermissionState,
    accessibility: AccessibilityState,
) -> Permissions {
    Permissions {
        microphone,
        accessibility,
    }
}

#[derive(Debug)]
struct PermissionsState {
    current: Permissions,
    reads: usize,
}

/// Faux état des autorisations : changeable par le test (accord dans les Réglages système) ou par la réponse à la
/// demande d'accès au micro ; compte les lectures.
#[derive(Debug, Clone)]
pub(crate) struct FakePermissions {
    state: Shared<PermissionsState>,
}

impl FakePermissions {
    pub(crate) fn new(current: Permissions) -> Self {
        Self {
            state: Shared::new(PermissionsState { current, reads: 0 }),
        }
    }

    pub(crate) fn set(&self, current: Permissions) {
        self.state.with(|state| state.current = current);
    }

    pub(crate) fn set_microphone(&self, microphone: PermissionState) {
        self.state
            .with(|state| state.current.microphone = microphone);
    }

    pub(crate) fn grant_accessibility(&self) {
        self.state
            .with(|state| state.current.accessibility = AccessibilityState::Granted);
    }

    /// L'état des autorisations, sans compter de lecture.
    pub(crate) fn peek(&self) -> Permissions {
        self.state.with(|state| state.current)
    }

    /// Nombre de lectures de l'état des autorisations par l'accueil.
    pub(crate) fn reads(&self) -> usize {
        self.state.with(|state| state.reads)
    }

    pub(crate) fn wait_for_reads(&self, reads: usize) {
        self.state
            .wait_until("lectures des autorisations", |state| state.reads >= reads);
    }
}

impl PermissionsSource for FakePermissions {
    fn current(&self) -> Permissions {
        self.state.with(|state| {
            state.reads += 1;
            state.current
        })
    }
}

/// Le même faux état des autorisations, lu par la dictée : ses lectures ne comptent pas parmi celles de l'accueil.
#[derive(Debug, Clone)]
pub(crate) struct DictationPermissions(pub(crate) FakePermissions);

impl PermissionsSource for DictationPermissions {
    fn current(&self) -> Permissions {
        self.0.peek()
    }
}

/// Ce que répond le faux service des autorisations à la demande d'accès au micro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MicrophoneReply {
    /// Aussitôt, « accordée ».
    Grants,
    /// Aussitôt, « refusée ».
    Refuses,
    /// Jamais, ou quand le test le décide (`answer`).
    Held,
}

struct RequesterState {
    reply: MicrophoneReply,
    asks: usize,
    held: Vec<MicrophoneAnswer>,
}

impl std::fmt::Debug for RequesterState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequesterState")
            .field("reply", &self.reply)
            .field("asks", &self.asks)
            .finish_non_exhaustive()
    }
}

/// Faux service des autorisations (demande d'accès au micro) : compte les demandes ; sa réponse met aussi à jour le
/// faux état des autorisations, comme macOS.
#[derive(Debug, Clone)]
pub(crate) struct FakePermissionRequester {
    state: Shared<RequesterState>,
    permissions: FakePermissions,
}

impl FakePermissionRequester {
    pub(crate) fn new(permissions: FakePermissions) -> Self {
        Self {
            state: Shared::new(RequesterState {
                reply: MicrophoneReply::Held,
                asks: 0,
                held: Vec::new(),
            }),
            permissions,
        }
    }

    pub(crate) fn replies(&self, reply: MicrophoneReply) {
        self.state.with(|state| state.reply = reply);
    }

    /// Nombre de demandes d'accès au micro.
    pub(crate) fn asks(&self) -> usize {
        self.state.with(|state| state.asks)
    }

    /// Répond `answer` aux demandes retenues.
    pub(crate) fn answer(&self, answer: PermissionState) {
        let held = self.state.with(|state| std::mem::take(&mut state.held));
        assert!(!held.is_empty(), "une demande d'accès au micro attend");
        self.permissions.set_microphone(answer);
        for done in held {
            done(answer);
        }
    }
}

impl PermissionRequester for FakePermissionRequester {
    fn ask_microphone(&self, done: MicrophoneAnswer) {
        let reply = self.state.with(|state| {
            state.asks += 1;
            state.reply
        });
        let answer = match reply {
            MicrophoneReply::Grants => PermissionState::Granted,
            MicrophoneReply::Refuses => PermissionState::Refused,
            MicrophoneReply::Held => {
                self.state.with(|state| state.held.push(done));
                return;
            }
        };
        self.permissions.set_microphone(answer);
        done(answer);
    }
}

#[derive(Debug, Default)]
struct OpenerState {
    fails: bool,
    pages: Vec<SystemSettingsPage>,
}

/// Faux ouvreur des Réglages système : note les pages demandées ; peut échouer.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeSystemSettingsOpener {
    state: Shared<OpenerState>,
}

impl FakeSystemSettingsOpener {
    pub(crate) fn fails(&self) {
        self.state.with(|state| state.fails = true);
    }

    /// Les pages demandées, dans l'ordre.
    pub(crate) fn pages(&self) -> Vec<SystemSettingsPage> {
        self.state.with(|state| state.pages.clone())
    }
}

impl SystemSettingsOpener for FakeSystemSettingsOpener {
    fn open(&self, page: SystemSettingsPage) -> Result<(), SystemSettingsUnavailable> {
        self.state.with(|state| {
            state.pages.push(page);
            if state.fails {
                Err(SystemSettingsUnavailable)
            } else {
                Ok(())
            }
        })
    }
}

/// Un appel reçu par le faux affichage de l'accueil, ou la fermeture par l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WelcomeShown {
    Open(WelcomeView),
    Show(WelcomeView),
    /// L'utilisateur a fermé la fenêtre (noté par le test : le cas d'usage n'en sait rien).
    Closed,
}

/// Faux affichage de l'accueil : relève chaque appel, dans l'ordre, avec sa vue.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeWelcomeDisplay {
    log: Shared<Vec<WelcomeShown>>,
}

impl FakeWelcomeDisplay {
    pub(crate) fn log(&self) -> Vec<WelcomeShown> {
        self.log.with(|log| log.clone())
    }

    /// L'utilisateur ferme l'accueil.
    pub(crate) fn close(&self) {
        self.log.with(|log| log.push(WelcomeShown::Closed));
    }

    /// Attend au plus `LONGEST_WAIT` que l'accueil ait reçu `shows` mises à jour.
    pub(crate) fn wait_for_shows(&self, shows: usize) {
        self.log.wait_until("mises à jour de l'accueil", |log| {
            log.iter()
                .filter(|shown| matches!(shown, WelcomeShown::Show(_)))
                .count()
                >= shows
        });
    }

    /// Les vues des demandes d'ouverture.
    pub(crate) fn opens(&self) -> Vec<WelcomeView> {
        self.log()
            .into_iter()
            .filter_map(|shown| match shown {
                WelcomeShown::Open(view) => Some(view),
                _ => None,
            })
            .collect()
    }

    /// Les vues des mises à jour.
    pub(crate) fn shows(&self) -> Vec<WelcomeView> {
        self.log()
            .into_iter()
            .filter_map(|shown| match shown {
                WelcomeShown::Show(view) => Some(view),
                _ => None,
            })
            .collect()
    }

    /// Ce que montre la fenêtre : la dernière vue reçue, ouverture ou mise à jour.
    pub(crate) fn view(&self) -> WelcomeView {
        self.log()
            .into_iter()
            .rev()
            .find_map(|shown| match shown {
                WelcomeShown::Open(view) | WelcomeShown::Show(view) => Some(view),
                WelcomeShown::Closed => None,
            })
            .expect("l'accueil a montré une vue")
    }

    /// Les appels reçus depuis la dernière fermeture.
    pub(crate) fn since_closed(&self) -> Vec<WelcomeShown> {
        let log = self.log();
        let closed = log
            .iter()
            .rposition(|shown| *shown == WelcomeShown::Closed)
            .expect("l'accueil a été fermé");
        log[closed + 1..].to_vec()
    }
}

impl WelcomeDisplay for FakeWelcomeDisplay {
    fn open(&self, view: WelcomeView) {
        self.log.with(|log| log.push(WelcomeShown::Open(view)));
    }

    fn show(&self, view: WelcomeView) {
        self.log.with(|log| log.push(WelcomeShown::Show(view)));
    }
}
