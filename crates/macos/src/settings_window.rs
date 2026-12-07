//! `SettingsWindow` : la fenêtre « Réglages », sous-classe de `NSWindow`. Une seule instance, créée à la première
//! ouverture et cachée à la fermeture ; contenu fixe de 560 × 580 pt, ni redimensionnable ni réductible ; quatre
//! groupes et cinq zones de message toujours réservées (doc/changes/reglages/ui-plan.md, « Taille et place »).
//!
//! Elle ne décide de rien : chaque contrôle poste le choix tel quel (`AdjustSettings`, `ShortcutRequests`,
//! `LaunchAtLoginRequests`) et la fenêtre montre ce que lui renvoient les cas d'usage par `AppKitSettingsDisplay`.
//! Elle garde aussi trois portes du clavier : les frappes simulées de la dictée (`SYNTHETIC_KEY_TAG`) ne vont qu'au
//! champ « Essai de la dictée » ; les raccourcis d'édition et ⌘W passent par `performKeyEquivalent:`, l'application
//! n'ayant aucune barre des menus ; pendant l'attente d'un geste, toute touche est laissée au contrôle « Raccourci ».
// exception: unsafe_code — appels d'AppKit par objc2 et sous-classe Objective-C de NSWindow (define_class!) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::listening_panel::announce;
use crate::main_thread::post;
use crate::settings_presentation::{
    KeyFlags, MessageZone, StandardKeyAction, launch_at_login_notice_text, message_zone,
    microphone_label, shortcut_notice_text, standard_key_action,
};
use crate::shortcut_control::{self, ShortcutControl};
use crate::texts::{TextKey, Texts};
use application::adjust_settings::AdjustSettings;
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    LaunchAtLoginView, SettingsControl, SettingsView, ShortcutControlState, ShortcutControlView,
};
use application::shortcut_requests::ShortcutRequests;
use dispatch2::MainThreadBound;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::settings::{
    Beeps, LaunchAtLogin, MicrophoneChoice, MicrophoneOptions, TranscribableLanguage,
};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSApplication, NSApplicationDidResignActiveNotification, NSBackingStoreType,
    NSBox, NSBoxType, NSButton, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSEvent,
    NSEventModifierFlags, NSEventType, NSFont, NSImage, NSImageView, NSLineBreakMode, NSMenu,
    NSMenuDelegate, NSMenuItem, NSPopUpButton, NSResponder, NSTextField, NSTextView,
    NSTitlePosition, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_core_graphics::{CGEvent, CGEventField};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSPoint, NSRect, NSSize, NSString};
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

/// Largeur du contenu de la fenêtre, en points.
pub const CONTENT_WIDTH: f64 = 560.0;
/// Hauteur du contenu de la fenêtre, en points.
pub const CONTENT_HEIGHT: f64 = 580.0;
/// Largeur de la colonne des contrôles (menus locaux, contrôle « Raccourci », champ d'essai).
pub const CONTROL_WIDTH: f64 = 296.0;
/// Hauteur du champ « Essai de la dictée » (trois lignes).
pub const TRY_FIELD_HEIGHT: f64 = 60.0;

/// Marge autour des groupes.
const MARGIN: f64 = 20.0;
/// Marge interne des groupes.
const PADDING: f64 = 16.0;
/// Largeur utile d'un groupe.
const INNER_WIDTH: f64 = CONTENT_WIDTH - 2.0 * (MARGIN + PADDING);
/// Bord gauche du contenu des groupes.
const INNER_X: f64 = MARGIN + PADDING;
/// Largeur de la colonne des libellés.
const LABEL_WIDTH: f64 = 180.0;
/// Bord gauche de la colonne des contrôles.
const CONTROL_X: f64 = INNER_X + LABEL_WIDTH + 12.0;
/// Hauteur d'un contrôle standard.
const CONTROL_HEIGHT: f64 = 24.0;
/// Retrait d'un message de case : le bord gauche du libellé de la case.
const CHECKBOX_INDENT: f64 = 22.0;
/// Hauteur d'une ligne de texte de 13 pt, et d'une ligne de 11 pt.
const LINE_13: f64 = 16.0;
const LINE_11: f64 = 14.0;
/// Pictogramme des messages.
const WARNING_SYMBOL: &str = "exclamationmark.triangle.fill";
const WARNING_SIZE: f64 = 12.0;

/// Ce à quoi la fenêtre poste les choix de l'utilisateur.
#[derive(Debug, Clone)]
pub struct SettingsInputs {
    /// Les réglages (bips, langue, micro, accueil, contenu montré).
    pub settings: Arc<AdjustSettings>,
    /// La file du raccourci (attente d'un geste, annulation, « Rétablir »).
    pub shortcut: ShortcutRequests,
    /// La file du lancement à l'ouverture de session.
    pub launch_at_login: LaunchAtLoginRequests,
}

/// Une zone de message : pictogramme et texte, cachés quand elle est vide.
#[derive(Debug)]
struct Zone {
    icon: Retained<NSImageView>,
    text: Retained<NSTextField>,
}

/// La place d'une vue dans la fenêtre, donnée depuis le haut du contenu.
#[derive(Debug, Clone, Copy)]
enum Place<'a> {
    /// Dans la colonne des contrôles : haut, hauteur.
    Column(&'a NSView, f64, f64),
    /// Sur toute la largeur utile (case à cocher) : haut.
    Full(&'a NSView, f64),
    /// Aligné à droite de la largeur utile, à sa largeur naturelle : haut.
    Right(&'a NSView, f64),
    /// Une zone de message : bord gauche, haut, largeur.
    Zone(MessageZone, f64, f64, f64),
}

/// Les vues de la fenêtre.
#[derive(Debug)]
struct Controls {
    content: Retained<NSView>,
    microphone_menu: Retained<NSMenu>,
    shortcut: Retained<ShortcutControl>,
    restore: Retained<NSButton>,
    language: Retained<NSPopUpButton>,
    microphone: Retained<NSPopUpButton>,
    try_field: Retained<NSTextField>,
    beeps: Retained<NSButton>,
    launch_at_login: Retained<NSButton>,
    open_welcome: Retained<NSButton>,
    welcome_help: Retained<NSTextField>,
    zones: Vec<Zone>,
}

/// Ce que garde la fenêtre.
#[derive(Debug)]
pub struct SettingsWindowIvars {
    texts: Texts,
    inputs: SettingsInputs,
    controls: Controls,
    /// Les langues de dictée du menu local, dans l'ordre de ses éléments.
    languages: RefCell<Vec<TranscribableLanguage>>,
    /// Le choix de chaque élément du menu local « Micro » (aucun pour le séparateur).
    microphones: RefCell<Vec<Option<MicrophoneChoice>>>,
}

define_class!(
    /// La fenêtre « Réglages ».
    #[unsafe(super(NSWindow, NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxSettingsWindow"]
    #[ivars = SettingsWindowIvars]
    #[derive(Debug)]
    pub struct SettingsWindow;

    impl SettingsWindow {
        /// Filtre des frappes simulées et clic ailleurs pendant l'attente d'un geste.
        #[unsafe(method(sendEvent:))]
        fn send_event(&self, event: &NSEvent) {
            if self.dropped(event) {
                return;
            }
            self.cancel_wait_on_click_elsewhere(event);
            let _: () = unsafe { msg_send![super(self), sendEvent: event] };
        }

        /// Raccourcis d'édition et ⌘W (décision du plan technique « Raccourcis d'édition du champ d'essai et ⌘W »).
        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            self.key_equivalent(event)
                .unwrap_or_else(|| unsafe { msg_send![super(self), performKeyEquivalent: event] })
        }

        /// Fermeture (bouton, ⌘W) : l'attente est annulée, le champ d'essai vidé, les messages retirés.
        #[unsafe(method(close))]
        fn close_window(&self) {
            self.reset();
            let _: () = unsafe { msg_send![super(self), close] };
        }

        #[unsafe(method(restoreShortcut:))]
        fn restore_shortcut(&self, _sender: Option<&AnyObject>) {
            self.ivars().inputs.shortcut.restore_default();
        }

        #[unsafe(method(chooseLanguage:))]
        fn choose_language(&self, _sender: Option<&AnyObject>) {
            let ivars = self.ivars();
            let index = ivars.controls.language.indexOfSelectedItem();
            let chosen = usize::try_from(index)
                .ok()
                .and_then(|index| ivars.languages.borrow().get(index).cloned());
            if let Some(chosen) = chosen {
                ivars.inputs.settings.choose_language(chosen.language);
            }
        }

        #[unsafe(method(chooseMicrophone:))]
        fn choose_microphone(&self, _sender: Option<&AnyObject>) {
            let ivars = self.ivars();
            let index = ivars.controls.microphone.indexOfSelectedItem();
            let chosen = usize::try_from(index)
                .ok()
                .and_then(|index| ivars.microphones.borrow().get(index).cloned().flatten());
            if let Some(chosen) = chosen {
                ivars.inputs.settings.choose_microphone(chosen);
            }
            self.show_microphone_tooltip();
        }

        #[unsafe(method(switchBeeps:))]
        fn switch_beeps(&self, _sender: Option<&AnyObject>) {
            let ivars = self.ivars();
            let beeps = if ivars.controls.beeps.state() == NSControlStateValueOn {
                Beeps::On
            } else {
                Beeps::Off
            };
            ivars.inputs.settings.set_beeps(beeps);
        }

        #[unsafe(method(switchLaunchAtLogin:))]
        fn switch_launch_at_login(&self, _sender: Option<&AnyObject>) {
            let ivars = self.ivars();
            let wanted = if ivars.controls.launch_at_login.state() == NSControlStateValueOn {
                LaunchAtLogin::On
            } else {
                LaunchAtLogin::Off
            };
            ivars.inputs.launch_at_login.set(wanted);
        }

        #[unsafe(method(openWelcome:))]
        fn open_welcome(&self, _sender: Option<&AnyObject>) {
            self.ivars().inputs.settings.open_welcome();
        }

        /// Perte du premier plan : l'attente d'un geste est annulée.
        #[unsafe(method(applicationDidResignActive:))]
        fn application_did_resign_active(&self, _notification: &NSNotification) {
            if self.ivars().controls.shortcut.is_waiting() {
                self.ivars().inputs.shortcut.cancel_capture();
            }
        }
    }

    unsafe impl NSObjectProtocol for SettingsWindow {}

    unsafe impl NSMenuDelegate for SettingsWindow {
        /// Le menu local « Micro » s'ouvre : il montre la dernière liste connue, relue hors du fil principal.
        #[unsafe(method(menuWillOpen:))]
        fn menu_will_open(&self, menu: &NSMenu) {
            if std::ptr::eq(menu, &*self.ivars().controls.microphone_menu) {
                self.refresh_microphones();
            }
        }
    }
);

impl SettingsWindow {
    /// La fenêtre, cachée, centrée, aux textes de `texts`, qui poste les choix à `inputs`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: Texts, inputs: SettingsInputs) -> Retained<Self> {
        let controls = Controls::new(mtm, &texts, inputs.shortcut.clone());
        let title = NSString::from_str(texts.get(TextKey::SettingsTitle));
        let this = Self::alloc(mtm).set_ivars(SettingsWindowIvars {
            texts,
            inputs,
            controls,
            languages: RefCell::new(Vec::new()),
            microphones: RefCell::new(Vec::new()),
        });
        let frame = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(CONTENT_WIDTH, CONTENT_HEIGHT),
        );
        let window: Retained<Self> = unsafe {
            msg_send![
                super(this),
                initWithContentRect: frame,
                styleMask: NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                backing: NSBackingStoreType::Buffered,
                defer: false
            ]
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&title);
        window.setAccessibilityLabel(Some(&title));
        window.setAccessibilityIdentifier(Some(&NSString::from_str(accessibility_ids::SETTINGS)));
        window.setAutorecalculatesKeyViewLoop(false);
        window.lay_out(mtm);
        window.connect();
        window.center();
        window
    }

    /// Ouvre la fenêtre, ou la ramène devant : contenu montré tout de suite d'après les réglages en mémoire, attente
    /// annulée, messages retirés, champ d'essai vidé, aucun focus ; puis les listes sont relues hors du fil principal
    /// (`AdjustSettings::opened`), qui montre le contenu à jour.
    pub fn present(&self) {
        let ivars = self.ivars();
        self.reset();
        self.show_settings(&ivars.inputs.settings.settings_view());
        NSApplication::sharedApplication(self.mtm()).activate();
        self.makeKeyAndOrderFront(None);
        self.link_key_views();
        self.makeFirstResponder(None);
        let settings = Arc::clone(&ivars.inputs.settings);
        thread::spawn(move || settings.opened());
    }

    /// Montre tout le contenu. Les messages ne changent pas ; le contrôle « Raccourci » en attente d'un geste le reste
    /// (l'attente vient du cas d'usage du raccourci, qui la termine lui-même).
    pub fn show_settings(&self, view: &SettingsView) {
        let controls = &self.ivars().controls;
        if !controls.shortcut.is_waiting() {
            controls.shortcut.show(&view.shortcut);
        }
        self.show_languages(&view.languages, view);
        self.show_microphones(&view.microphones);
        controls.beeps.setState(if view.beeps == Beeps::On {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        self.show_launch_state(view.launch_at_login.state);
    }

    /// Montre le contrôle « Raccourci » et le message dessous (retiré s'il n'y en a pas).
    pub fn show_shortcut_control(&self, view: &ShortcutControlView) {
        self.ivars().controls.shortcut.show(view);
        self.show_zone(MessageZone::Shortcut, view.notice.map(shortcut_notice_text));
    }

    /// Montre « Impossible d'enregistrer les réglages. » sous `control`.
    pub fn show_save_failed(&self, control: SettingsControl) {
        self.show_zone(message_zone(control), Some(TextKey::SaveFailed));
    }

    /// Retire le message sous `control`, et sous lui seul.
    pub fn show_saved(&self, control: SettingsControl) {
        self.show_zone(message_zone(control), None);
    }

    /// Montre la case « Lancer à l'ouverture de session » et le message dessous (retiré s'il n'y en a pas).
    pub fn show_launch_at_login(&self, view: &LaunchAtLoginView) {
        self.show_launch_state(view.state);
        self.show_zone(
            MessageZone::LaunchAtLogin,
            view.notice.map(launch_at_login_notice_text),
        );
    }

    /// Montre la liste des micros (relue à l'ouverture du menu local, après la dernière liste connue).
    pub fn show_microphones(&self, options: &MicrophoneOptions) {
        let ivars = self.ivars();
        let popup = &ivars.controls.microphone;
        let menu = &ivars.controls.microphone_menu;
        menu.removeAllItems();
        let mut choices = Vec::new();
        let mut selected = 0;
        for (index, entry) in options.entries.iter().enumerate() {
            if index == 1 {
                menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
                choices.push(None);
            }
            if index == options.selected {
                selected = menu.numberOfItems();
            }
            let item = NSMenuItem::new(self.mtm());
            item.setTitle(&NSString::from_str(&microphone_label(
                &entry.label,
                &ivars.texts,
            )));
            menu.addItem(&item);
            choices.push(Some(entry.choice.clone()));
        }
        popup.selectItemAtIndex(selected);
        ivars.microphones.replace(choices);
        self.show_microphone_tooltip();
    }

    /// Le contrôle « Raccourci » (lu par les tests).
    #[must_use]
    pub fn shortcut_control(&self) -> &ShortcutControl {
        &self.ivars().controls.shortcut
    }

    /// Le champ « Essai de la dictée » (lu par les tests).
    #[must_use]
    pub fn try_field(&self) -> &NSTextField {
        &self.ivars().controls.try_field
    }

    /// Les huit contrôles, dans l'ordre de tabulation (lus par les tests).
    #[must_use]
    pub fn tab_order(&self) -> Vec<Retained<NSView>> {
        self.ivars().controls.tab_order()
    }

    /// La vue de texte d'une zone de message (lue par les tests).
    #[must_use]
    pub fn zone_text(&self, zone: MessageZone) -> &NSTextField {
        &self.ivars().controls.zones[zone.index()].text
    }

    /// Annule l'attente d'un geste, retire les messages, vide le champ d'essai.
    fn reset(&self) {
        let controls = &self.ivars().controls;
        self.ivars().inputs.shortcut.cancel_capture();
        if controls.shortcut.is_waiting() {
            controls.shortcut.show(&ShortcutControlView {
                shortcut: self.ivars().inputs.settings.effective_shortcut(),
                state: ShortcutControlState::Showing,
                notice: None,
            });
        }
        unsafe { self.endEditingFor(None) };
        controls.try_field.setStringValue(&NSString::new());
        for zone in MessageZone::ALL {
            self.show_zone(zone, None);
        }
    }

    /// Vrai pour une frappe simulée de la dictée hors du champ d'essai : elle est jetée.
    fn dropped(&self, event: &NSEvent) -> bool {
        matches!(event.r#type(), NSEventType::KeyDown | NSEventType::KeyUp)
            && is_synthetic(event)
            && !self.try_field_has_focus()
    }

    /// Un clic dans la fenêtre, hors du contrôle « Raccourci » (qui traite lui-même le second clic) et hors de
    /// « Rétablir le raccourci par défaut » (qui vaut geste), annule l'attente d'un geste.
    fn cancel_wait_on_click_elsewhere(&self, event: &NSEvent) {
        let controls = &self.ivars().controls;
        let click = matches!(
            event.r#type(),
            NSEventType::LeftMouseDown | NSEventType::RightMouseDown | NSEventType::OtherMouseDown
        );
        if !click || !controls.shortcut.is_waiting() {
            return;
        }
        let content = &controls.content;
        let point = content.convertPoint_fromView(event.locationInWindow(), None);
        let on_shortcut = content.hitTest(point).is_some_and(|hit| {
            hit.isDescendantOf(&controls.shortcut) || hit.isDescendantOf(&controls.restore)
        });
        if !on_shortcut {
            self.ivars().inputs.shortcut.cancel_capture();
        }
    }

    /// L'équivalent clavier, s'il est traité ici : `Some(vrai)` s'il est pris, `None` pour la suite d'AppKit.
    fn key_equivalent(&self, event: &NSEvent) -> Option<bool> {
        if self.ivars().controls.shortcut.is_waiting() {
            return Some(true);
        }
        if is_synthetic(event) {
            return Some(false);
        }
        let characters = event
            .charactersIgnoringModifiers()
            .map(|characters| characters.to_string())
            .unwrap_or_default();
        let action = standard_key_action(&characters, key_flags(event.modifierFlags()))?;
        // La chaîne des répondeurs de cette fenêtre, depuis son premier répondeur (éditeur du champ d'essai s'il a le
        // focus, sinon la fenêtre elle-même pour `performClose:`) : l'action ne vise jamais une autre fenêtre.
        let responder = self.firstResponder()?;
        let sent = unsafe { responder.tryToPerform_with(selector(action), Some(self)) };
        sent.then_some(true)
    }

    /// Vrai si le focus est dans le champ « Essai de la dictée » : le premier répondeur est l'éditeur de champ de la
    /// fenêtre, dont le délégué est ce champ.
    fn try_field_has_focus(&self) -> bool {
        let Some(responder) = self.firstResponder() else {
            return false;
        };
        let Ok(editor) = responder.downcast::<NSTextView>() else {
            return false;
        };
        let delegate = editor.delegate();
        let try_field: &AnyObject = &self.ivars().controls.try_field;
        delegate.is_some_and(|delegate| {
            std::ptr::eq(
                std::ptr::from_ref::<AnyObject>(delegate.as_ref()),
                std::ptr::from_ref(try_field),
            )
        })
    }

    /// Relit la liste des micros hors du fil principal et la montre à son arrivée, si la fenêtre est encore ouverte.
    fn refresh_microphones(&self) {
        let settings = Arc::clone(&self.ivars().inputs.settings);
        let window = Arc::new(MainThreadBound::new(self.retain(), self.mtm()));
        thread::spawn(move || {
            let options = settings.microphone_options();
            post(move |mtm| {
                let window = window.get(mtm);
                if window.isVisible() {
                    window.show_microphones(&options);
                }
            });
        });
    }

    fn show_languages(&self, languages: &[TranscribableLanguage], view: &SettingsView) {
        let popup = &self.ivars().controls.language;
        popup.removeAllItems();
        for language in languages {
            popup.addItemWithTitle(&NSString::from_str(&language.name));
        }
        if let Some(index) = languages
            .iter()
            .position(|known| known.language == view.language)
            .and_then(|index| isize::try_from(index).ok())
        {
            popup.selectItemAtIndex(index);
        }
        self.ivars().languages.replace(languages.to_vec());
    }

    fn show_launch_state(&self, state: LaunchAtLogin) {
        self.ivars().controls.launch_at_login.setState(match state {
            LaunchAtLogin::On => NSControlStateValueOn,
            LaunchAtLogin::Off => NSControlStateValueOff,
        });
    }

    fn show_microphone_tooltip(&self) {
        let popup = &self.ivars().controls.microphone;
        let title = popup.titleOfSelectedItem();
        popup.setToolTip(title.as_deref());
    }

    /// Montre `text` dans `zone`, ou la vide ; un message qui apparaît est annoncé par VoiceOver.
    fn show_zone(&self, zone: MessageZone, text: Option<TextKey>) {
        let shown = &self.ivars().controls.zones[zone.index()];
        match text {
            Some(key) => {
                let string = NSString::from_str(self.ivars().texts.get(key));
                let appears = shown.text.isHidden() || shown.text.stringValue() != string;
                shown.text.setStringValue(&string);
                shown.text.setAccessibilityLabel(Some(&string));
                shown.text.setHidden(false);
                shown.icon.setHidden(false);
                if appears && self.isVisible() {
                    announce(self.mtm(), &string);
                }
            }
            None => {
                shown.text.setStringValue(&NSString::new());
                shown.text.setAccessibilityLabel(None);
                shown.text.setHidden(true);
                shown.icon.setHidden(true);
            }
        }
    }

    /// La boucle de tabulation explicite : « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée »,
    /// « Micro », « Essai de la dictée », case des bips, case du lancement, « Ouvrir l'accueil ». Posée après chaque
    /// présentation : sans premier répondeur initial, AppKit construit sa propre boucle à la première.
    fn link_key_views(&self) {
        let order = self.ivars().controls.tab_order();
        for (view, next) in order.iter().zip(order.iter().cycle().skip(1)) {
            unsafe { view.setNextKeyView(Some(next)) };
        }
    }

    /// Les cibles et actions des contrôles, l'écoute de la perte du premier plan.
    fn connect(&self) {
        let controls = &self.ivars().controls;
        let target: &AnyObject = self;
        let actions: [(&NSButton, Sel); 4] = [
            (&controls.restore, sel!(restoreShortcut:)),
            (&controls.beeps, sel!(switchBeeps:)),
            (&controls.launch_at_login, sel!(switchLaunchAtLogin:)),
            (&controls.open_welcome, sel!(openWelcome:)),
        ];
        for (button, action) in actions {
            unsafe {
                button.setTarget(Some(target));
                button.setAction(Some(action));
            }
        }
        unsafe {
            controls.language.setTarget(Some(target));
            controls.language.setAction(Some(sel!(chooseLanguage:)));
            controls.microphone.setTarget(Some(target));
            controls.microphone.setAction(Some(sel!(chooseMicrophone:)));
        }
        controls
            .microphone_menu
            .setDelegate(Some(objc2::runtime::ProtocolObject::from_ref(self)));
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                self,
                sel!(applicationDidResignActive:),
                Some(NSApplicationDidResignActiveNotification),
                None,
            );
        }
    }

    /// Place les groupes, les libellés, les contrôles et les zones (doc/changes/reglages/ui-plan.md), dans l'ordre de
    /// lecture : chaque zone de message juste après son contrôle.
    fn lay_out(&self, mtm: MainThreadMarker) {
        let controls = &self.ivars().controls;
        let content = &controls.content;
        self.setContentView(Some(content));
        let texts = &self.ivars().texts;
        for (top, height) in [(20.0, 114.0), (146.0, 216.0), (374.0, 126.0), (512.0, 44.0)] {
            content.addSubview(&group(
                mtm,
                frame(MARGIN, top, CONTENT_WIDTH - 2.0 * MARGIN, height),
            ));
        }
        let rows = [
            (TextKey::SettingsShortcut, 20.0 + 12.0),
            (TextKey::SettingsLanguage, 146.0 + 12.0),
            (TextKey::SettingsMicrophone, 216.0 + 12.0),
            (TextKey::SettingsTryDictation, 286.0 + 10.0),
        ];
        for (key, top) in rows {
            content.addSubview(&row_label(mtm, texts.get(key), top));
        }
        let checkbox_zone_x = INNER_X + CHECKBOX_INDENT;
        let checkbox_zone_width = INNER_WIDTH - CHECKBOX_INDENT;
        let places = [
            Place::Column(&controls.shortcut, 28.0, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Shortcut, CONTROL_X, 60.0, CONTROL_WIDTH),
            Place::Right(&controls.restore, 96.0),
            Place::Column(&controls.language, 154.0, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Language, CONTROL_X, 186.0, CONTROL_WIDTH),
            Place::Column(&controls.microphone, 224.0, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Microphone, CONTROL_X, 256.0, CONTROL_WIDTH),
            Place::Column(&controls.try_field, 294.0, TRY_FIELD_HEIGHT),
            Place::Full(&controls.beeps, 382.0),
            Place::Zone(
                MessageZone::Beeps,
                checkbox_zone_x,
                414.0,
                checkbox_zone_width,
            ),
            Place::Full(&controls.launch_at_login, 438.0),
            Place::Zone(
                MessageZone::LaunchAtLogin,
                checkbox_zone_x,
                470.0,
                checkbox_zone_width,
            ),
        ];
        for place in places {
            self.place(content, place);
        }
        self.place_welcome(content);
    }

    /// « Ouvrir l'accueil » à gauche, sa phrase d'aide à sa droite, sur deux lignes réservées.
    fn place_welcome(&self, content: &NSView) {
        let controls = &self.ivars().controls;
        let welcome_width = controls.open_welcome.fittingSize().width;
        controls
            .open_welcome
            .setFrame(frame(INNER_X, 522.0, welcome_width, CONTROL_HEIGHT));
        content.addSubview(&controls.open_welcome);
        let help_x = INNER_X + welcome_width + 12.0;
        controls.welcome_help.setFrame(frame(
            help_x,
            520.0,
            INNER_X + INNER_WIDTH - help_x,
            2.0 * LINE_11,
        ));
        content.addSubview(&controls.welcome_help);
    }

    fn place(&self, content: &NSView, place: Place<'_>) {
        match place {
            Place::Column(view, top, height) => {
                view.setFrame(frame(CONTROL_X, top, CONTROL_WIDTH, height));
                content.addSubview(view);
            }
            Place::Full(view, top) => {
                view.setFrame(frame(INNER_X, top, INNER_WIDTH, CONTROL_HEIGHT));
                content.addSubview(view);
            }
            Place::Right(view, top) => {
                let width = view.fittingSize().width;
                view.setFrame(frame(
                    INNER_X + INNER_WIDTH - width,
                    top,
                    width,
                    CONTROL_HEIGHT,
                ));
                content.addSubview(view);
            }
            Place::Zone(zone, x, top, width) => self.place_zone(content, zone, x, top, width),
        }
    }

    fn place_zone(&self, content: &NSView, zone: MessageZone, x: f64, top: f64, width: f64) {
        let shown = &self.ivars().controls.zones[zone.index()];
        // exception: clippy::cast_precision_loss — le nombre de lignes d'une zone est de un ou deux — revoir: 2027-03-01
        #[expect(clippy::cast_precision_loss, reason = "une ou deux lignes")]
        let height = zone.lines() as f64 * LINE_11 + 2.0;
        shown
            .icon
            .setFrame(frame(x, top + 2.0, WARNING_SIZE, WARNING_SIZE));
        shown.text.setFrame(frame(
            x + WARNING_SIZE + 4.0,
            top,
            width - WARNING_SIZE - 4.0,
            height,
        ));
        shown
            .text
            .setPreferredMaxLayoutWidth(width - WARNING_SIZE - 4.0);
        content.addSubview(&shown.icon);
        content.addSubview(&shown.text);
    }
}

impl Controls {
    fn new(mtm: MainThreadMarker, texts: &Texts, shortcut: ShortcutRequests) -> Self {
        let text = |key: TextKey| NSString::from_str(texts.get(key));
        let restore = push_button(
            mtm,
            &text(TextKey::SettingsRestoreShortcut),
            accessibility_ids::SETTINGS_RESTORE_SHORTCUT,
        );
        let language = popup(
            mtm,
            &text(TextKey::SettingsLanguage),
            accessibility_ids::SETTINGS_LANGUAGE,
        );
        let microphone = popup(
            mtm,
            &text(TextKey::SettingsMicrophone),
            accessibility_ids::SETTINGS_MICROPHONE,
        );
        microphone.setLineBreakMode(NSLineBreakMode::ByTruncatingMiddle);
        let microphone_menu = NSMenu::new(mtm);
        microphone.setMenu(Some(&microphone_menu));
        let try_field = try_field(mtm, &text(TextKey::SettingsTryDictation));
        let beeps = checkbox(
            mtm,
            &text(TextKey::SettingsBeeps),
            accessibility_ids::SETTINGS_BEEPS,
        );
        let launch_at_login = checkbox(
            mtm,
            &text(TextKey::SettingsLaunchAtLogin),
            accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN,
        );
        let open_welcome = push_button(
            mtm,
            &text(TextKey::SettingsOpenWelcome),
            accessibility_ids::SETTINGS_OPEN_WELCOME,
        );
        open_welcome.setAccessibilityHelp(Some(&text(TextKey::SettingsOpenWelcomeHelp)));
        let welcome_help = help_label(mtm, &text(TextKey::SettingsOpenWelcomeHelp));
        let zones = MessageZone::ALL
            .into_iter()
            .map(|zone| new_zone(mtm, zone))
            .collect();
        Self {
            content: content_view(mtm),
            microphone_menu,
            shortcut: ShortcutControl::new(mtm, texts.clone(), shortcut),
            restore,
            language,
            microphone,
            try_field,
            beeps,
            launch_at_login,
            open_welcome,
            welcome_help,
            zones,
        }
    }

    /// Les huit contrôles, dans l'ordre de tabulation et de lecture.
    fn tab_order(&self) -> Vec<Retained<NSView>> {
        let views: [&NSView; 8] = [
            &self.shortcut,
            &self.restore,
            &self.language,
            &self.microphone,
            &self.try_field,
            &self.beeps,
            &self.launch_at_login,
            &self.open_welcome,
        ];
        views.into_iter().map(|view| view.retain()).collect()
    }
}

/// Vrai si l'événement a été tapé par la dictée (marque `SYNTHETIC_KEY_TAG` de `vox-clavier`).
fn is_synthetic(event: &NSEvent) -> bool {
    event.CGEvent().is_some_and(|cg| {
        CGEvent::integer_value_field(Some(&cg), CGEventField::EventSourceUserData)
            == SYNTHETIC_KEY_TAG
    })
}

/// Les modificateurs d'un événement, pour `standard_key_action`.
fn key_flags(flags: NSEventModifierFlags) -> KeyFlags {
    KeyFlags {
        command: flags.contains(NSEventModifierFlags::Command),
        shift: flags.contains(NSEventModifierFlags::Shift),
        option: flags.contains(NSEventModifierFlags::Option),
        control: flags.contains(NSEventModifierFlags::Control),
        caps_lock: flags.contains(NSEventModifierFlags::CapsLock),
    }
}

/// Le sélecteur d'AppKit d'une action (`StandardKeyAction::selector`).
fn selector(action: StandardKeyAction) -> Sel {
    match action {
        StandardKeyAction::SelectAll => sel!(selectAll:),
        StandardKeyAction::Copy => sel!(copy:),
        StandardKeyAction::Paste => sel!(paste:),
        StandardKeyAction::Cut => sel!(cut:),
        StandardKeyAction::Undo => sel!(undo:),
        StandardKeyAction::Redo => sel!(redo:),
        StandardKeyAction::Close => sel!(performClose:),
    }
}

/// Un rectangle donné depuis le haut du contenu (AppKit compte depuis le bas).
fn frame(x: f64, top: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(x, CONTENT_HEIGHT - top - height),
        NSSize::new(width, height),
    )
}

/// Un groupe arrondi.
fn group(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSBox> {
    let shape = NSBox::new(mtm);
    shape.setBoxType(NSBoxType::Custom);
    shape.setTitlePosition(NSTitlePosition::NoTitle);
    shape.setCornerRadius(10.0);
    shape.setBorderWidth(1.0);
    shape.setBorderColor(&NSColor::separatorColor());
    shape.setFillColor(&NSColor::quaternarySystemFillColor());
    shape.setFrame(frame);
    shape.setAccessibilityElement(false);
    shape
}

/// Le libellé d'une ligne, dans la colonne des libellés.
fn row_label(mtm: MainThreadMarker, text: &str, top: f64) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    label.setTextColor(Some(&NSColor::labelColor()));
    label.setFrame(frame(INNER_X, top, LABEL_WIDTH, LINE_13));
    label.setAccessibilityElement(false);
    label
}

/// Un menu local de la colonne des contrôles, nommé `name`.
fn popup(mtm: MainThreadMarker, name: &NSString, id: &str) -> Retained<NSPopUpButton> {
    let popup = NSPopUpButton::initWithFrame_pullsDown(
        NSPopUpButton::alloc(mtm),
        NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(CONTROL_WIDTH, CONTROL_HEIGHT),
        ),
        false,
    );
    popup.setAccessibilityLabel(Some(name));
    popup.setAccessibilityIdentifier(Some(&NSString::from_str(id)));
    popup
}

/// La vue du contenu, de 560 × 580 pt.
fn content_view(mtm: MainThreadMarker) -> Retained<NSView> {
    let size = NSSize::new(CONTENT_WIDTH, CONTENT_HEIGHT);
    NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), size),
    )
}

/// La phrase d'aide de « Ouvrir l'accueil » : 11 pt, deux lignes, cachée à l'accessibilité (déjà l'aide du bouton).
fn help_label(mtm: MainThreadMarker, text: &NSString) -> Retained<NSTextField> {
    let help = NSTextField::wrappingLabelWithString(text, mtm);
    help.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    help.setTextColor(Some(&NSColor::labelColor()));
    help.setAccessibilityElement(false);
    help
}

/// Un bouton poussoir standard, à la largeur de son libellé, jamais bouton par défaut.
fn push_button(mtm: MainThreadMarker, title: &NSString, id: &str) -> Retained<NSButton> {
    let button = unsafe { NSButton::buttonWithTitle_target_action(title, None, None, mtm) };
    button.setAccessibilityIdentifier(Some(&NSString::from_str(id)));
    button
}

/// Le champ « Essai de la dictée » : éditable, retour à la ligne par mots, trois lignes visibles.
fn try_field(mtm: MainThreadMarker, name: &NSString) -> Retained<NSTextField> {
    let field = NSTextField::textFieldWithString(&NSString::new(), mtm);
    field.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    field.setTextColor(Some(&NSColor::labelColor()));
    field.setBackgroundColor(Some(&NSColor::controlBackgroundColor()));
    field.setEditable(true);
    field.setSelectable(true);
    field.setUsesSingleLineMode(false);
    field.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    if let Some(cell) = field.cell() {
        cell.setWraps(true);
        cell.setScrollable(false);
    }
    field.setAccessibilityLabel(Some(name));
    field.setAccessibilityIdentifier(Some(&NSString::from_str(
        accessibility_ids::SETTINGS_TRY_DICTATION,
    )));
    field
}

/// Une case à cocher, son libellé cliquable en entier.
fn checkbox(mtm: MainThreadMarker, title: &NSString, id: &str) -> Retained<NSButton> {
    let checkbox = unsafe { NSButton::checkboxWithTitle_target_action(title, None, None, mtm) };
    checkbox.setAccessibilityIdentifier(Some(&NSString::from_str(id)));
    checkbox
}

/// Une zone de message vide.
fn new_zone(mtm: MainThreadMarker, zone: MessageZone) -> Zone {
    let icon = NSImageView::new(mtm);
    if let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(WARNING_SYMBOL),
        None,
    ) {
        icon.setImage(Some(&image));
    }
    icon.setContentTintColor(Some(&NSColor::systemOrangeColor()));
    icon.setAccessibilityElement(false);
    icon.setHidden(true);
    let text = NSTextField::wrappingLabelWithString(&NSString::new(), mtm);
    text.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    text.setTextColor(Some(&NSColor::labelColor()));
    text.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    text.setMaximumNumberOfLines(zone.lines() as isize);
    text.setSelectable(false);
    text.setAccessibilityIdentifier(Some(&NSString::from_str(zone.id())));
    text.setHidden(true);
    Zone { icon, text }
}

/// Le contrôle « Raccourci » a sa largeur et sa hauteur de colonne.
const _: () =
    assert!(shortcut_control::WIDTH == CONTROL_WIDTH && shortcut_control::HEIGHT == CONTROL_HEIGHT);
