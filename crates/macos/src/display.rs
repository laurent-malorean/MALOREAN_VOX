//! `AppKitDisplay` : l'adaptateur du port `DictationDisplay` ; `AppKitWelcomeDisplay` : celui du port
//! `WelcomeDisplay`. Chaque appel, fait depuis le fil de la dictée ou de l'accueil, est posté sur le fil principal,
//! jamais attendu ; il ne fait qu'appliquer la vue décidée par le domaine.

use crate::listening_panel::ListeningPanel;
use crate::main_thread::post;
use crate::status_item::StatusIcon;
use crate::texts::Texts;
use crate::welcome_window::WelcomeWindow;
use application::dictation_requests::DictationRequests;
use application::ports::{DictationDisplay, WelcomeDisplay};
use application::welcome_requests::WelcomeRequests;
use dispatch2::MainThreadBound;
use domain::dictation::{IconState, MicLevel, PanelView};
use domain::welcome::WelcomeView;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSApplication;
use std::cell::OnceCell;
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
}

impl AppKitDisplay {
    /// Crée le panneau d'écoute (caché) et l'icône (au repos), dont le menu envoie ses demandes à `requests`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: &Texts, requests: DictationRequests) -> Self {
        let interface = Interface {
            panel: ListeningPanel::new(mtm, texts.clone()),
            icon: StatusIcon::new(mtm, texts.clone(), requests),
        };
        Self {
            interface: Arc::new(MainThreadBound::new(interface, mtm)),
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
        // L'accueil n'existe pas encore : il vient avec la fonction « Réglages et accueil » (hors périmètre de
        // `doc/changes/dictee/proposal.md`). Un refus faute d'autorisation ne change alors rien à l'écran.
    }

    fn open_settings(&self) {
        // La fenêtre des Réglages n'existe pas encore : elle vient avec la fonction « Réglages et accueil » (hors
        // périmètre de `doc/changes/icone-et-menu/proposal.md`). Le choix de « Réglages… » ne change alors rien à
        // l'écran.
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
