//! Faux du lancement à l'ouverture de session : un faux service de lancement (accepte, refuse l'inscription, refuse le
//! retrait, rend « approbation demandée » après l'inscription, répond tard), et un affichage des Réglages qu'on ferme
//! et rouvre, qui prévient le test de chaque état de la case montré.

use crate::reglages::FakeSettingsDisplay;
use application::ports::{
    LaunchAtLoginRefused, LaunchAtLoginService, LaunchAtLoginView, SettingsControl,
    SettingsDisplay, SettingsView, ShortcutControlView,
};
use domain::settings::LoginItemStatus;
use domain::welcome::PermissionsSection;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Attente maximale d'un événement du fil du lancement : au-delà, le test échoue au lieu d'attendre pour toujours.
pub(crate) const MAX_WAIT: Duration = Duration::from_secs(5);

/// Une demande reçue par le faux service de lancement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoginCall {
    Register,
    Unregister,
}

/// Une réponse retenue par le test : le faux service ne répond à l'inscription qu'une fois libéré, puis le dit.
#[derive(Debug)]
struct Late {
    release: Receiver<()>,
    answered: Sender<()>,
}

#[derive(Debug)]
struct LoginItem {
    status: LoginItemStatus,
    status_after_register: LoginItemStatus,
    refuses_register: bool,
    refuses_unregister: bool,
    calls: Vec<LoginCall>,
    late: Option<Late>,
}

/// Faux service de lancement à l'ouverture de session : l'état de l'inscription auprès de macOS, modifiable pendant
/// le test (inscription retirée dans les Réglages système).
#[derive(Debug, Clone)]
pub(crate) struct FakeLaunchAtLogin {
    item: Arc<Mutex<LoginItem>>,
}

/// Côté test d'une réponse retenue.
#[derive(Debug)]
pub(crate) struct LateAnswer {
    release: Sender<()>,
    answered: Receiver<()>,
}

impl LateAnswer {
    /// Laisse le faux service répondre, et attend qu'il ait répondu.
    pub(crate) fn answer(&self) {
        self.release.send(()).expect("le faux service attend");
        self.answered
            .recv_timeout(MAX_WAIT)
            .expect("le faux service a répondu");
    }
}

impl FakeLaunchAtLogin {
    pub(crate) fn saying(status: LoginItemStatus) -> Self {
        Self {
            item: Arc::new(Mutex::new(LoginItem {
                status,
                status_after_register: LoginItemStatus::Registered,
                refuses_register: false,
                refuses_unregister: false,
                calls: Vec::new(),
                late: None,
            })),
        }
    }

    fn with<R>(&self, change: impl FnOnce(&mut LoginItem) -> R) -> R {
        change(&mut self.item.lock().expect("verrou du faux service"))
    }

    pub(crate) fn refusing_registration(self) -> Self {
        self.with(|item| item.refuses_register = true);
        self
    }

    pub(crate) fn refusing_removal(self) -> Self {
        self.with(|item| item.refuses_unregister = true);
        self
    }

    /// macOS accepte l'inscription mais rend ensuite « approbation demandée » (application désactivée dans Réglages
    /// système › Général › Ouverture).
    pub(crate) fn asking_approval_after_registration(self) -> Self {
        self.with(|item| item.status_after_register = LoginItemStatus::RequiresApproval);
        self
    }

    /// La prochaine inscription ne répond que lorsque le test la libère.
    pub(crate) fn answering_late(&self) -> LateAnswer {
        let (release, release_receiver) = channel();
        let (answered_sender, answered) = channel();
        self.with(|item| {
            item.late = Some(Late {
                release: release_receiver,
                answered: answered_sender,
            });
        });
        LateAnswer { release, answered }
    }

    pub(crate) fn accept_registration(&self) {
        self.with(|item| item.refuses_register = false);
    }

    pub(crate) fn set_status(&self, status: LoginItemStatus) {
        self.with(|item| item.status = status);
    }

    pub(crate) fn status_now(&self) -> LoginItemStatus {
        self.with(|item| item.status)
    }

    pub(crate) fn calls(&self) -> Vec<LoginCall> {
        self.with(|item| item.calls.clone())
    }
}

impl LaunchAtLoginService for FakeLaunchAtLogin {
    fn status(&self) -> LoginItemStatus {
        self.status_now()
    }

    fn register(&self) -> Result<(), LaunchAtLoginRefused> {
        let late = self.with(|item| item.late.take());
        if let Some(late) = &late {
            late.release
                .recv_timeout(MAX_WAIT)
                .expect("le test libère la réponse");
        }
        let outcome = self.with(|item| {
            item.calls.push(LoginCall::Register);
            if item.refuses_register {
                return Err(LaunchAtLoginRefused);
            }
            item.status = item.status_after_register;
            Ok(())
        });
        if let Some(late) = late {
            late.answered.send(()).expect("le test attend la réponse");
        }
        outcome
    }

    fn unregister(&self) -> Result<(), LaunchAtLoginRefused> {
        self.with(|item| {
            item.calls.push(LoginCall::Unregister);
            if item.refuses_unregister {
                return Err(LaunchAtLoginRefused);
            }
            item.status = LoginItemStatus::NotRegistered;
            Ok(())
        })
    }
}

/// L'affichage des Réglages vu par le fil du lancement : il relève dans le faux affichage commun, sans effet quand la
/// fenêtre est fermée, et envoie au test chaque état de la case montré.
#[derive(Debug, Clone)]
pub(crate) struct WindowDisplay {
    inner: FakeSettingsDisplay,
    open: Arc<AtomicBool>,
    launch_views: Sender<LaunchAtLoginView>,
}

impl WindowDisplay {
    pub(crate) fn new(inner: FakeSettingsDisplay) -> (Self, Receiver<LaunchAtLoginView>) {
        let (launch_views, received) = channel();
        let display = Self {
            inner,
            open: Arc::new(AtomicBool::new(true)),
            launch_views,
        };
        (display, received)
    }

    pub(crate) fn close(&self) {
        self.open.store(false, Ordering::SeqCst);
    }

    pub(crate) fn reopen(&self) {
        self.open.store(true, Ordering::SeqCst);
    }

    fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }
}

impl SettingsDisplay for WindowDisplay {
    fn show_settings(&self, view: SettingsView) {
        if self.is_open() {
            self.inner.show_settings(view);
        }
    }

    fn show_shortcut_control(&self, view: ShortcutControlView) {
        if self.is_open() {
            self.inner.show_shortcut_control(view);
        }
    }

    fn show_save_failed(&self, control: SettingsControl) {
        if self.is_open() {
            self.inner.show_save_failed(control);
        }
    }

    fn show_saved(&self, control: SettingsControl) {
        if self.is_open() {
            self.inner.show_saved(control);
        }
    }

    fn show_launch_at_login(&self, view: LaunchAtLoginView) {
        if self.is_open() {
            self.inner.show_launch_at_login(view);
            self.launch_views
                .send(view)
                .expect("le test reçoit les états de la case");
        }
    }

    fn show_permissions(&self, section: PermissionsSection) {
        if self.is_open() {
            self.inner.show_permissions(section);
        }
    }
}
