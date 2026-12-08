//! Outil de documentation : dessine les vraies fenêtres de l'application (Réglages, Accueil, panneau d'écoute), hors
//! écran et sans aucune autorisation du Mac, et les enregistre en PNG @2x pour le `README.md`.
//!
//! `captures [<dossier>]` (par défaut `doc/images`, à créer) ; lancé par `scripts/captures.sh`. Les fenêtres sont celles de
//! l'application, aux textes du catalogue, sur de faux ports (états d'autorisations, micros, langues) : rien n'est
//! lu du Mac, rien n'est écrit hors du dossier d'images. Chaque fenêtre est rendue par AppKit dans une image mémoire
//! (`cacheDisplayInRect`), sans être montrée.
// exception: unsafe_code — noms d'apparence d'AppKit (extern static) et NSBitmapImageRep par objc2 — revoir: 2027-03-01
#![expect(unsafe_code, reason = "constantes et images d'AppKit par objc2")]

use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    CatalogUnavailable, Clock, DictationLanguageCatalog, MicrophoneCatalog, Moment,
    SettingsFileError, SettingsStore, SystemShortcutCatalog,
};
use application::shortcut_requests::ShortcutRequests;
use application::welcome_requests::WelcomeRequests;
use domain::dictation::{MicLevel, PanelView};
use domain::interface_language::InterfaceLanguage;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{
    DictationLanguage, LocalDateTime, Microphone, MicrophoneId, SetAsideName, Settings,
    SettingsRead, TranscribableLanguage,
};
use domain::shortcut::{DEFAULT_SHORTCUT, SystemShortcut};
use domain::welcome::{AccessibilityHistory, permissions_section, welcome_view};
use macos::application::accessory_application;
use macos::display::AppKitSettingsDisplay;
use macos::listening_panel::ListeningPanel;
use macos::settings_window::{SettingsInputs, SettingsWindow};
use macos::texts::Texts;
use macos::welcome_window::WelcomeWindow;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSBitmapImageFileType, NSBitmapImageRep, NSBitmapImageRepPropertyKey, NSImage, NSView,
    NSWindow,
};
use objc2_foundation::{NSData, NSDate, NSDictionary, NSRunLoop, NSString};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// L'icône de l'application, celle du paquet.
const ICON: &[u8] = include_bytes!("../../app/icone.png");

/// Ce qui a empêché une capture : le message est écrit en sortie d'erreur.
struct Failed(String);

impl std::fmt::Debug for Failed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn failed(what: &str) -> Failed {
    Failed(what.to_owned())
}

/// Les deux apparences, avec le suffixe de leurs fichiers.
#[derive(Debug, Clone, Copy)]
enum Look {
    Light,
    Dark,
}

impl Look {
    const ALL: [Self; 2] = [Self::Light, Self::Dark];

    fn suffix(self) -> &'static str {
        match self {
            Self::Light => "",
            Self::Dark => "-sombre",
        }
    }

    fn appearance(self) -> Option<Retained<NSAppearance>> {
        // SAFETY : lecture de constantes d'AppKit, sur le fil principal.
        let name = unsafe {
            match self {
                Self::Light => NSAppearanceNameAqua,
                Self::Dark => NSAppearanceNameDarkAqua,
            }
        };
        NSAppearance::appearanceNamed(name)
    }
}

/// Les états d'autorisations montrés.
const ALL_GRANTED: Permissions = Permissions {
    microphone: PermissionState::Granted,
    accessibility: AccessibilityState::Granted,
};
const ACCESSIBILITY_MISSING: Permissions = Permissions {
    microphone: PermissionState::Granted,
    accessibility: AccessibilityState::NotGranted,
};
const NOTHING_GRANTED: Permissions = Permissions {
    microphone: PermissionState::NeverAsked,
    accessibility: AccessibilityState::NotGranted,
};

/// Faux fichier des réglages : absent, rien n'est écrit.
#[derive(Debug)]
struct Store;

impl SettingsStore for Store {
    fn read(&mut self) -> SettingsRead {
        SettingsRead::Missing
    }

    fn set_aside(&mut self, _at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        Err(SettingsFileError)
    }

    fn write(&mut self, _settings: &Settings) -> Result<(), SettingsFileError> {
        Ok(())
    }
}

#[derive(Debug)]
struct StillClock;

impl Clock for StillClock {
    fn now(&self) -> Moment {
        Moment::from_millis(0)
    }

    fn wait(&self, _duration: Duration) {}

    fn local_now(&self) -> Option<LocalDateTime> {
        None
    }
}

#[derive(Debug)]
struct Languages;

impl DictationLanguageCatalog for Languages {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        [
            ("fr-FR", "Français (France)"),
            ("en-US", "English (United States)"),
            ("de-DE", "Deutsch (Deutschland)"),
        ]
        .into_iter()
        .map(|(id, name)| TranscribableLanguage {
            language: DictationLanguage(id.to_owned()),
            name: name.to_owned(),
        })
        .collect()
    }
}

#[derive(Debug)]
struct Microphones;

impl MicrophoneCatalog for Microphones {
    fn connected(&self) -> Vec<Microphone> {
        vec![Microphone {
            id: MicrophoneId("micro-usb-1".to_owned()),
            name: "Micro USB".to_owned(),
        }]
    }
}

#[derive(Debug)]
struct NoSystemShortcut;

impl SystemShortcutCatalog for NoSystemShortcut {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        Ok(Vec::new())
    }
}

fn texts(language: InterfaceLanguage) -> Result<Texts, Failed> {
    Texts::new(language).map_err(|_| failed("catalogue de textes illisible"))
}

/// Une fenêtre sortie de l'écran : pas montrée, mais « visible » pour AppKit, qui applique alors les mises à jour.
fn hidden(window: &NSWindow, look: Look) {
    window.setAppearance(look.appearance().as_deref());
    window.setAlphaValue(0.0);
    window.orderFrontRegardless();
}

/// Rend `view` dans une image mémoire de 2 pixels par point et l'enregistre en PNG sous `path`.
fn save(view: &NSView, path: &Path) -> Result<(), Failed> {
    let bounds = view.bounds();
    let image = view
        .bitmapImageRepForCachingDisplayInRect(bounds)
        .ok_or_else(|| failed("image mémoire non créée"))?;
    view.cacheDisplayInRect_toBitmapImageRep(bounds, &image);
    write_png(&image, bounds.size.width, path)
}

fn write_png(image: &NSBitmapImageRep, points_wide: f64, path: &Path) -> Result<(), Failed> {
    let pixels = image.pixelsWide();
    if (pixels as f64) < 2.0 * points_wide {
        return Err(Failed(format!(
            "{} : {pixels} pixels pour {points_wide} points, pas @2x",
            path.display()
        )));
    }
    let properties = NSDictionary::<NSBitmapImageRepPropertyKey, AnyObject>::new();
    // SAFETY : aucune propriété donnée ; type PNG pris sur une image mémoire valide.
    let data = unsafe {
        image.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties)
    }
    .ok_or_else(|| failed("PNG non produit"))?;
    // Écrit par Foundation : le dossier existe (créé par `scripts/captures.sh`), les effets système restent dans `infrastructure`.
    if data.writeToFile_atomically(&NSString::from_str(&path.to_string_lossy()), true) {
        Ok(())
    } else {
        Err(Failed(format!("{} : écriture refusée", path.display())))
    }
}

/// Les Réglages aux textes `language`, avec l'état d'autorisations `permissions`.
fn settings_window(
    mtm: MainThreadMarker,
    language: InterfaceLanguage,
    permissions: Permissions,
) -> Result<Retained<SettingsWindow>, Failed> {
    let (welcome, _inputs) = WelcomeRequests::channel();
    let (launch_at_login, _queue) = LaunchAtLoginRequests::channel();
    let (shortcut, _gestures) = ShortcutRequests::channel();
    let (settings, _) = AdjustSettings::load(
        SettingsPorts {
            store: Box::new(Store),
            clock: Box::new(StillClock),
            languages: Box::new(Languages),
            microphones: Box::new(Microphones),
            system_shortcuts: Box::new(NoSystemShortcut),
            display: Box::new(AppKitSettingsDisplay::new(mtm)),
            launch_at_login: launch_at_login.clone(),
            welcome: welcome.feedback(),
        },
        vec![language.tag().to_owned()],
    );
    let window = SettingsWindow::new(
        mtm,
        texts(language)?,
        SettingsInputs {
            settings: settings.clone(),
            shortcut,
            launch_at_login,
            welcome,
        },
    );
    window.show_settings(&settings.settings_view());
    window.show_permissions(&permissions_section(
        &permissions,
        AccessibilityHistory::NeverGranted,
    ));
    Ok(window)
}

/// Le cadre de la fenêtre (barre de titre comprise), qu'AppKit dessine avec son contenu.
fn frame_of(window: &NSWindow) -> Result<Retained<NSView>, Failed> {
    window
        .contentView()
        .and_then(|content| unsafe { content.superview() })
        .ok_or_else(|| failed("fenêtre sans cadre"))
}

fn capture_settings(
    mtm: MainThreadMarker,
    dir: &Path,
    name: &str,
    language: InterfaceLanguage,
    permissions: Permissions,
    look: Look,
) -> Result<(), Failed> {
    let window = settings_window(mtm, language, permissions)?;
    hidden(&window, look);
    settle();
    save(
        &*frame_of(&window)?,
        &dir.join(format!("{name}{}.png", look.suffix())),
    )?;
    window.close();
    Ok(())
}

fn capture_welcome(
    mtm: MainThreadMarker,
    dir: &Path,
    name: &str,
    permissions: Permissions,
    look: Look,
) -> Result<(), Failed> {
    let (requests, _inputs) = WelcomeRequests::channel();
    let window = WelcomeWindow::new(mtm, texts(InterfaceLanguage::French)?, requests);
    hidden(&window, look);
    window.show(welcome_view(
        &permissions,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    ));
    settle();
    save(
        &*frame_of(&window)?,
        &dir.join(format!("{name}{}.png", look.suffix())),
    )?;
    window.close();
    Ok(())
}

fn capture_panel(mtm: MainThreadMarker, dir: &Path, look: Look) -> Result<(), Failed> {
    let panel = ListeningPanel::new(mtm, texts(InterfaceLanguage::French)?);
    panel.window().setAppearance(look.appearance().as_deref());
    panel.window().setAlphaValue(0.0);
    panel.show(PanelView::Listening);
    panel.show_level(MicLevel::new(0.7));
    settle();
    let content = panel
        .window()
        .contentView()
        .ok_or_else(|| failed("panneau sans contenu"))?;
    save(
        &content,
        &dir.join(format!("panneau-ecoute-fr{}.png", look.suffix())),
    )?;
    panel.show(PanelView::Hidden);
    Ok(())
}

/// Laisse tourner la boucle principale un instant : mise en page et dessin d'AppKit faits avant la capture.
fn settle() {
    NSRunLoop::mainRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.3));
}

fn main() -> Result<(), Failed> {
    let dir: PathBuf = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("doc/images"), PathBuf::from);
    let mtm = MainThreadMarker::new().ok_or_else(|| failed("à lancer sur le fil principal"))?;
    let application = accessory_application(mtm);
    // L'icône de l'application, que l'accueil montre : hors d'un paquet, AppKit n'en connaît aucune.
    let icon = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(ICON));
    // SAFETY : image valide ou absente, posée sur le fil principal.
    unsafe { application.setApplicationIconImage(icon.as_deref()) };
    let french = InterfaceLanguage::French;
    for look in Look::ALL {
        capture_settings(mtm, &dir, "reglages-fr", french, ALL_GRANTED, look)?;
        capture_settings(
            mtm,
            &dir,
            "reglages-autorisation-manquante-fr",
            french,
            ACCESSIBILITY_MISSING,
            look,
        )?;
        capture_settings(
            mtm,
            &dir,
            "reglages-en",
            InterfaceLanguage::English,
            ALL_GRANTED,
            look,
        )?;
        capture_welcome(
            mtm,
            &dir,
            "accueil-premier-lancement-fr",
            NOTHING_GRANTED,
            look,
        )?;
        capture_welcome(mtm, &dir, "accueil-tout-est-pret-fr", ALL_GRANTED, look)?;
        capture_panel(mtm, &dir, look)?;
    }
    Ok(())
}
