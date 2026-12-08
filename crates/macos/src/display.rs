//! `AppKitDisplay` : l'adaptateur du port `DictationDisplay` ; `AppKitWelcomeDisplay` : celui du port
//! `WelcomeDisplay`. Chaque appel, fait depuis le fil de la dictée ou de l'accueil, est posté sur le fil principal,
//! jamais attendu ; il ne fait qu'appliquer la vue décidée par le domaine.
//!
//! `AppKitSettingsDisplay` : l'adaptateur du port `SettingsDisplay`, et le gardien de l'unique fenêtre des Réglages
//! (créée à la première ouverture). Même règle : chaque appel est posté sur le fil principal, dans l'ordre ; il est
//! sans effet quand la fenêtre est fermée.

use crate::listening_panel::ListeningPanel;
use crate::main_thread::post;
use crate::settings_window::{SettingsInputs, SettingsWindow};
use crate::status_item::StatusIcon;
use crate::texts::Texts;
use crate::welcome_window::WelcomeWindow;
use application::dictation_requests::DictationRequests;
use application::ports::{
    DictationDisplay, LaunchAtLoginView, SettingsControl, SettingsDisplay, SettingsView,
    ShortcutControlView, WelcomeDisplay,
};
use application::welcome_requests::WelcomeRequests;
use dispatch2::MainThreadBound;
use domain::dictation::{IconState, MicLevel, PanelView};
use domain::welcome::{PermissionsSection, WelcomeView};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSApplication;
use std::cell::{OnceCell, RefCell};
use std::sync::Arc;

/// Le panneau d'écoute et l'icône de la barre des menus, gardés pour le fil principal.
#[derive(Debug)]
pub struct Interface {
    /// Le panneau d'écoute.
    pub panel: ListeningPanel,
    /// L'icône de la barre des menus et son menu.
    pub icon: StatusIcon,
}

/// L'affichage de la dictée par AppKit.
#[derive(Debug, Clone)]
pub struct AppKitDisplay {
    interface: Arc<MainThreadBound<Interface>>,
    settings: AppKitSettingsDisplay,
    welcome: WelcomeRequests,
}

impl AppKitDisplay {
    /// Crée le panneau d'écoute (caché) et l'icône (au repos), dont le menu envoie ses demandes à `requests` ;
    /// « Réglages… » ouvre la fenêtre gardée par `settings` ; une ouverture de l'accueil est posée dans la file de
    /// l'accueil, `welcome`.
    #[must_use]
    pub fn new(
        mtm: MainThreadMarker,
        texts: &Texts,
        requests: DictationRequests,
        settings: AppKitSettingsDisplay,
        welcome: WelcomeRequests,
    ) -> Self {
        let interface = Interface {
            panel: ListeningPanel::new(mtm, texts.clone()),
            icon: StatusIcon::new(mtm, texts.clone(), requests),
        };
        Self {
            interface: Arc::new(MainThreadBound::new(interface, mtm)),
            settings,
            welcome,
        }
    }

    /// Le panneau et l'icône, sur le fil principal (lus par les tests).
    #[must_use]
    pub fn interface(&self, mtm: MainThreadMarker) -> &Interface {
        self.interface.get(mtm)
    }

    fn on_main(&self, work: impl FnOnce(&Interface) + Send + 'static) {
        let interface = Arc::clone(&self.interface);
        post(move |mtm| work(interface.get(mtm)));
    }
}

impl DictationDisplay for AppKitDisplay {
    fn show_panel(&self, view: PanelView) {
        self.on_main(move |interface| interface.panel.show(view));
    }

    fn show_level(&self, level: MicLevel) {
        self.on_main(move |interface| interface.panel.show_level(level));
    }

    fn show_icon(&self, state: IconState) {
        self.on_main(move |interface| interface.icon.show(state));
    }

    fn open_welcome(&self) {
        // Le cas d'usage `Welcome` décide de la vue et la fait montrer par `AppKitWelcomeDisplay`.
        self.welcome.open();
    }

    fn open_settings(&self) {
        let settings = self.settings.clone();
        post(move |mtm| settings.open(mtm));
    }

    fn quit_application(&self) {
        // Posté après les appels précédents, donc après le dernier affichage demandé ; demandé par le cas d'usage une
        // fois tous les moteurs de dictée finis. AppKit termine alors le processus.
        post(|mtm| NSApplication::sharedApplication(mtm).terminate(None));
    }
}

/// Ce que garde l'affichage de l'accueil sur le fil principal : de quoi créer la fenêtre, et la fenêtre une fois
/// créée (une seule instance, à la première ouverture).
#[derive(Debug)]
struct Welcome {
    texts: Texts,
    requests: WelcomeRequests,
    window: OnceCell<Retained<WelcomeWindow>>,
}

/// L'affichage de l'accueil par AppKit.
#[derive(Debug, Clone)]
pub struct AppKitWelcomeDisplay {
    welcome: Arc<MainThreadBound<Welcome>>,
}

impl AppKitWelcomeDisplay {
    /// L'affichage de l'accueil, sans fenêtre tant qu'il n'est pas ouvert ; ses clics vont à `requests`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: &Texts, requests: WelcomeRequests) -> Self {
        let welcome = Welcome {
            texts: texts.clone(),
            requests,
            window: OnceCell::new(),
        };
        Self {
            welcome: Arc::new(MainThreadBound::new(welcome, mtm)),
        }
    }

    /// La fenêtre de l'accueil, si elle a déjà été ouverte (lue par les tests).
    #[must_use]
    pub fn window(&self, mtm: MainThreadMarker) -> Option<Retained<WelcomeWindow>> {
        self.welcome.get(mtm).window.get().cloned()
    }
}

impl WelcomeDisplay for AppKitWelcomeDisplay {
    fn open(&self, view: WelcomeView) {
        let welcome = Arc::clone(&self.welcome);
        post(move |mtm| {
            let welcome = welcome.get(mtm);
            welcome
                .window
                .get_or_init(|| {
                    WelcomeWindow::new(mtm, welcome.texts.clone(), welcome.requests.clone())
                })
                .open(view);
        });
    }

    fn show(&self, view: WelcomeView) {
        let welcome = Arc::clone(&self.welcome);
        post(move |mtm| {
            if let Some(window) = welcome.get(mtm).window.get() {
                window.show(view);
            }
        });
    }
}

/// Ce qu'il faut pour créer la fenêtre des Réglages, et la fenêtre une fois créée.
#[derive(Debug, Default)]
struct SettingsSlot {
    parts: RefCell<Option<(Texts, SettingsInputs)>>,
    window: RefCell<Option<Retained<SettingsWindow>>>,
    /// La dernière section « Autorisations » reçue, fenêtre créée ou non.
    section: RefCell<Option<PermissionsSection>>,
}

/// L'affichage des Réglages par AppKit, et l'unique fenêtre des Réglages.
#[derive(Debug, Clone)]
pub struct AppKitSettingsDisplay {
    slot: Arc<MainThreadBound<SettingsSlot>>,
}

impl AppKitSettingsDisplay {
    /// Un affichage sans fenêtre : la fenêtre est créée à la première ouverture, une fois `attach` fait.
    #[must_use]
    pub fn new(mtm: MainThreadMarker) -> Self {
        Self {
            slot: Arc::new(MainThreadBound::new(SettingsSlot::default(), mtm)),
        }
    }

    /// Donne ce qu'il faut pour créer la fenêtre : ses textes et ce à quoi elle poste les choix. Le cas d'usage
    /// `AdjustSettings` reçoit cet affichage avant d'exister : d'où ce second temps.
    pub fn attach(&self, mtm: MainThreadMarker, texts: Texts, inputs: SettingsInputs) {
        self.slot.get(mtm).parts.replace(Some((texts, inputs)));
    }

    /// Ouvre les Réglages : la fenêtre est créée la première fois, sinon ramenée devant. Rien avant `attach`.
    pub fn open(&self, mtm: MainThreadMarker) {
        let slot = self.slot.get(mtm);
        if slot.window.borrow().is_none() {
            let created = slot
                .parts
                .borrow()
                .as_ref()
                .map(|(texts, inputs)| SettingsWindow::new(mtm, texts.clone(), inputs.clone()));
            slot.window.replace(created);
        }
        let window = slot.window.borrow().clone();
        if let Some(window) = window {
            if let Some(section) = *slot.section.borrow() {
                window.show_permissions(&section);
            }
            window.present();
        }
    }

    /// La fenêtre des Réglages, une fois créée (lue par les tests).
    #[must_use]
    pub fn window(&self, mtm: MainThreadMarker) -> Option<Retained<SettingsWindow>> {
        self.slot.get(mtm).window.borrow().clone()
    }

    /// Poste `work` sur le fil principal, appliqué à la fenêtre si elle est ouverte.
    fn on_window(&self, work: impl FnOnce(&SettingsWindow) + Send + 'static) {
        let slot = Arc::clone(&self.slot);
        post(move |mtm| {
            let window = slot.get(mtm).window.borrow().clone();
            if let Some(window) = window.filter(|window| window.isVisible()) {
                work(&window);
            }
        });
    }
}

impl SettingsDisplay for AppKitSettingsDisplay {
    fn show_settings(&self, view: SettingsView) {
        self.on_window(move |window| window.show_settings(&view));
    }

    fn show_shortcut_control(&self, view: ShortcutControlView) {
        self.on_window(move |window| window.show_shortcut_control(&view));
    }

    fn show_save_failed(&self, control: SettingsControl) {
        self.on_window(move |window| window.show_save_failed(control));
    }

    fn show_saved(&self, control: SettingsControl) {
        self.on_window(move |window| window.show_saved(control));
    }

    fn show_launch_at_login(&self, view: LaunchAtLoginView) {
        self.on_window(move |window| window.show_launch_at_login(&view));
    }

    fn show_permissions(&self, section: PermissionsSection) {
        // La section est gardée même fenêtre fermée : la fenêtre ouverte la montre aussitôt (aucun flash vide).
        let slot = Arc::clone(&self.slot);
        post(move |mtm| {
            let slot = slot.get(mtm);
            slot.section.replace(Some(section));
            let window = slot.window.borrow().clone();
            if let Some(window) = window.filter(|window| window.isVisible()) {
                window.show_permissions(&section);
            }
        });
    }
}
