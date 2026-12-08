//! `SettingsWindow` : la fenêtre « Réglages », sous-classe de `NSWindow`. Une seule instance, créée à la première
//! ouverture et cachée à la fermeture ; contenu fixe de 560 × 580 pt, ni redimensionnable ni réductible ; quatre
//! groupes (le dernier : la section « Autorisations ») et six zones de message toujours réservées
//! (doc/changes/reglages-autorisations/ui-plan.md, « Taille et place »).
//!
//! Elle ne décide de rien : chaque contrôle poste le choix tel quel (`AdjustSettings`, `ShortcutRequests`,
//! `LaunchAtLoginRequests`) et la fenêtre montre ce que lui renvoient les cas d'usage par `AppKitSettingsDisplay`.
//! Elle garde aussi trois portes du clavier : les frappes simulées de la dictée (`SYNTHETIC_KEY_TAG`) ne vont qu'au
//! champ « Essai de la dictée » ; les raccourcis d'édition et ⌘W passent par `performKeyEquivalent:`, l'application
//! n'ayant aucune barre des menus ; pendant l'attente d'un geste, toute touche est laissée au contrôle « Raccourci ».
// exception: unsafe_code — appels d'AppKit par objc2 et sous-classe Objective-C de NSWindow (define_class!) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::hidden::hide_from_accessibility;
use crate::key_events::{is_from_dictation, key_flags};
use crate::listening_panel::announce;
use crate::main_thread::post;
use crate::permission_presentation::{
    BadgeTint, ButtonRow, FocusChange, badge_look, focus_after_show, sentence_text,
    settings_announcements,
};
use crate::settings_presentation::{
    MessageZone, StandardKeyAction, launch_at_login_notice_text, message_zone, microphone_label,
    row_name_text, settings_button_text, shortcut_notice_text, standard_key_action, state_text,
};
use crate::shortcut_control::{self, ShortcutControl};
use crate::tabbable::{TabbableButton, TabbablePopUpButton};
use crate::texts::{TextKey, Texts};
use crate::welcome_window::notify;
use application::adjust_settings::AdjustSettings;
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    LaunchAtLoginView, SettingsControl, SettingsView, ShortcutControlState, ShortcutControlView,
};
use application::shortcut_requests::ShortcutRequests;
use application::welcome_requests::WelcomeRequests;
use dispatch2::MainThreadBound;
use domain::settings::{
    Beeps, LaunchAtLogin, MicrophoneChoice, MicrophoneOptions, TranscribableLanguage,
};
use domain::welcome::{NewVersionNotice, PermissionsSection};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityTitleChangedNotification,
    NSAccessibilityValueChangedNotification, NSApplication,
    NSApplicationDidResignActiveNotification, NSBackingStoreType, NSBezelStyle, NSBox, NSBoxType,
    NSButton, NSButtonType, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSEvent,
    NSEventType, NSFont, NSImage, NSImageView, NSLineBreakMode, NSMenu, NSMenuDelegate, NSMenuItem,
    NSPopUpButton, NSResponder, NSTextField, NSTextView, NSTitlePosition, NSView, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSPoint, NSRect, NSSize, NSString};
use std::cell::{Cell, RefCell};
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
/// Écart sous un contrôle avant sa zone de message.
const ZONE_GAP: f64 = 2.0;
/// Hauteur d'une zone de message d'une ligne, et de deux lignes.
const ZONE_ONE_LINE: f64 = 16.0;
const ZONE_TWO_LINES: f64 = 30.0;
/// Pas entre deux contrôles d'un groupe : contrôle, écart, zone d'une ligne, 4 pt.
const STEP: f64 = CONTROL_HEIGHT + ZONE_GAP + ZONE_ONE_LINE + 4.0;
/// Marge haute d'un groupe avant son premier contrôle.
const GROUP_TOP_MARGIN: f64 = 8.0;
/// Écart entre deux groupes.
const GROUP_GAP: f64 = 16.0;
/// Hauteur des quatre groupes : « Raccourci », « Langue et micro », « Sons et démarrage », « Autorisations ».
const GROUP_HEIGHTS: [f64; 4] = [86.0, 172.0, 116.0, 117.0];
/// Haut de chaque groupe, depuis le haut du contenu : marge, puis chaque groupe et l'écart qui le suit.
const GROUP_TOPS: [f64; 4] = group_tops();
const fn group_tops() -> [f64; 4] {
    let mut tops = [MARGIN; 4];
    let mut index = 1;
    while index < 4 {
        tops[index] = tops[index - 1] + GROUP_HEIGHTS[index - 1] + GROUP_GAP;
        index += 1;
    }
    tops
}
/// Hauteur d'une ligne d'autorisation, et trait d'un pixel entre les deux.
const ROW_HEIGHT: f64 = 40.0;
const SEPARATOR_HEIGHT: f64 = 1.0;
/// Pastille d'état : côté, et distance de son bord gauche à celui du nom.
const BADGE_SIDE: f64 = 16.0;
const NAME_OFFSET: f64 = 20.0;
/// Colonne du nom et de l'état d'une ligne d'autorisation.
const NAME_WIDTH: f64 = 164.0;
/// Les groupes, les marges et l'écart tiennent dans la fenêtre : 579 pt dans 580 pt.
const _: () = assert!(
    GROUP_TOPS[3] + GROUP_HEIGHTS[3] + MARGIN <= CONTENT_HEIGHT,
    "les groupes dépassent la fenêtre"
);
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
    /// La file de l'accueil, où les boutons de la section « Autorisations » postent leur clic.
    pub welcome: WelcomeRequests,
}

/// Une ligne de la section « Autorisations » : pastille, nom, état écrit, bouton, et la phrase de la ligne, seul élément
/// lu par l'accessibilité (invisible : texte transparent sur le nom et l'état, qu'elle remplace pour VoiceOver).
#[derive(Debug)]
struct PermissionRowViews {
    badge: Retained<NSImageView>,
    sentence: Retained<NSTextField>,
    name: Retained<NSTextField>,
    state: Retained<NSTextField>,
    button: Retained<NSButton>,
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
    /// Une zone de message, sur toute la largeur utile du groupe : haut.
    Zone(MessageZone, f64),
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
    zones: Vec<Zone>,
    microphone_permission: PermissionRowViews,
    accessibility_permission: PermissionRowViews,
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
    /// La dernière section « Autorisations » montrée, fenêtre visible ou non.
    section: Cell<Option<PermissionsSection>>,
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

        #[unsafe(method(pressMicrophonePermission:))]
        fn press_microphone_permission(&self, _sender: Option<&AnyObject>) {
            self.pressed(ButtonRow::Microphone);
        }

        #[unsafe(method(pressAccessibilityPermission:))]
        fn press_accessibility_permission(&self, _sender: Option<&AnyObject>) {
            self.pressed(ButtonRow::Accessibility);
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
            section: Cell::new(None),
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
        crate::activation::bring_to_front(self.mtm());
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

    /// Montre la section « Autorisations » : état, bouton et phrase de chaque ligne, message de nouvelle version. Fenêtre
    /// visible : un bouton masqué passe le focus à l'autre bouton visible, sinon à la fenêtre ; le titre d'un bouton qui
    /// change est signalé ; une ligne dont l'état change est annoncée, sauf si l'accueil, visible, l'annonce déjà.
    /// N'active pas l'application et ne ramène pas la fenêtre devant.
    pub fn show_permissions(&self, section: &PermissionsSection) {
        let ivars = self.ivars();
        let visible = self.isVisible();
        let previous = ivars.section.get();
        if visible {
            match focus_after_show(self.focused_row(), section) {
                FocusChange::Keep => {}
                FocusChange::Move(row) => {
                    self.makeFirstResponder(Some(&self.permission_row(row).button));
                }
                FocusChange::Clear => {
                    self.makeFirstResponder(None);
                }
            }
        }
        let titles = ButtonRow::ALL.map(|row| self.permission_row(row).button.title().to_string());
        for row in ButtonRow::ALL {
            self.show_permission_row(row, section);
        }
        self.show_zone(
            MessageZone::Accessibility,
            (section.new_version == NewVersionNotice::Shown).then_some(TextKey::WelcomeNewVersion),
        );
        ivars.section.set(Some(*section));
        self.link_key_views();
        if !visible {
            return;
        }
        for (row, title) in ButtonRow::ALL.into_iter().zip(titles) {
            let button = &self.permission_row(row).button;
            if !button.isHidden() && button.title().to_string() != title {
                notify(button, unsafe { NSAccessibilityTitleChangedNotification });
            }
        }
        let welcome_visible = self.welcome_is_visible();
        for row in settings_announcements(visible, welcome_visible, previous.as_ref(), section) {
            let sentence = &self.permission_row(row).sentence;
            notify(sentence, unsafe { NSAccessibilityValueChangedNotification });
            announce(
                self.mtm(),
                &NSString::from_str(ivars.texts.get(sentence_text(row, row.state(section)))),
            );
        }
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

    /// Les contrôles, dans l'ordre de tabulation : les sept des Réglages, puis les boutons visibles de la section
    /// « Autorisations » (lus par les tests).
    #[must_use]
    pub fn tab_order(&self) -> Vec<Retained<NSView>> {
        self.ivars().controls.tab_order()
    }

    /// La vue de texte d'une zone de message (lue par les tests).
    #[must_use]
    pub fn zone_text(&self, zone: MessageZone) -> &NSTextField {
        &self.ivars().controls.zones[zone.index()].text
    }

    /// Les vues d'une ligne de la section « Autorisations » (lues par les tests).
    #[must_use]
    pub fn permission_views(
        &self,
        row: ButtonRow,
    ) -> (&NSImageView, &NSTextField, &NSTextField, &NSButton) {
        let views = self.permission_row(row);
        (&views.badge, &views.name, &views.state, &views.button)
    }

    fn permission_row(&self, row: ButtonRow) -> &PermissionRowViews {
        let controls = &self.ivars().controls;
        match row {
            ButtonRow::Microphone => &controls.microphone_permission,
            ButtonRow::Accessibility => &controls.accessibility_permission,
        }
    }

    /// La ligne dont le bouton a le focus, s'il y en a une.
    fn focused_row(&self) -> Option<ButtonRow> {
        let responder = self.firstResponder()?;
        ButtonRow::ALL.into_iter().find(|row| {
            let button: &NSResponder = &self.permission_row(*row).button;
            std::ptr::eq(&*responder, button)
        })
    }

    /// Un clic sur le bouton de `row` : la demande du bouton de la dernière section montrée, postée à l'accueil.
    fn pressed(&self, row: ButtonRow) {
        let ivars = self.ivars();
        if let Some(button) = ivars.section.get().and_then(|section| row.button(&section)) {
            ivars.inputs.welcome.press(button);
        }
    }

    /// Vrai si la fenêtre de l'accueil est visible.
    fn welcome_is_visible(&self) -> bool {
        NSApplication::sharedApplication(self.mtm())
            .windows()
            .iter()
            .any(|window| {
                window.isVisible()
                    && window
                        .accessibilityIdentifier()
                        .is_some_and(|id| id.to_string() == accessibility_ids::WELCOME)
            })
    }

    /// Montre une ligne : pastille, état écrit, phrase, bouton (titre, présence, place).
    fn show_permission_row(&self, row: ButtonRow, section: &PermissionsSection) {
        let texts = &self.ivars().texts;
        let views = self.permission_row(row);
        let state = row.state(section);
        let look = badge_look(state);
        views.badge.setImage(
            NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(look.symbol),
                None,
            )
            .as_deref(),
        );
        let tint = match look.tint {
            BadgeTint::Green => NSColor::systemGreenColor(),
            BadgeTint::Orange => NSColor::systemOrangeColor(),
        };
        views.badge.setContentTintColor(Some(&tint));
        views
            .state
            .setStringValue(&NSString::from_str(texts.get(state_text(row, state))));
        let sentence = NSString::from_str(texts.get(sentence_text(row, state)));
        views.sentence.setStringValue(&sentence);
        match row.button(section) {
            Some(button) => {
                views
                    .button
                    .setTitle(&NSString::from_str(texts.get(settings_button_text(button))));
                views.button.setAccessibilityLabel(Some(&NSString::from_str(
                    texts.get(settings_button_text(button)),
                )));
                let width = views.button.fittingSize().width;
                let top = row_top(row) + (ROW_HEIGHT - CONTROL_HEIGHT) / 2.0;
                views.button.setFrame(frame(
                    INNER_X + INNER_WIDTH - width,
                    top,
                    width,
                    CONTROL_HEIGHT,
                ));
                views.button.setHidden(false);
            }
            None => views.button.setHidden(true),
        }
    }

    /// Annule l'attente d'un geste, retire les messages transitoires, vide le champ d'essai. Le message de nouvelle
    /// version n'est pas transitoire : il suit l'état des autorisations.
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
        for zone in MessageZone::ALL
            .into_iter()
            .filter(|zone| *zone != MessageZone::Accessibility)
        {
            self.show_zone(zone, None);
        }
    }

    /// Vrai pour une frappe simulée de la dictée hors du champ d'essai : elle est jetée.
    fn dropped(&self, event: &NSEvent) -> bool {
        is_from_dictation(event) && !self.try_field_has_focus()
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
        if is_from_dictation(event) {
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
        // Couper ou copier sans rien de sélectionné ne fait rien (comme l'élément de menu grisé de toute application) :
        // envoyé tel quel, l'éditeur de champ viderait le presse-papiers (vu au niveau 4).
        let nothing_selected = responder
            .downcast_ref::<NSTextView>()
            .is_some_and(|editor| editor.selectedRange().length == 0);
        if nothing_selected && matches!(action, StandardKeyAction::Cut | StandardKeyAction::Copy) {
            return Some(true);
        }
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
                if appears && self.isVisible() && zone != MessageZone::Accessibility {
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
    /// « Micro », « Essai de la dictée », case des bips, case du lancement, puis les boutons visibles de la section
    /// « Autorisations ». Posée après chaque présentation et chaque mise à jour de la section : sans premier répondeur initial, AppKit construit sa propre boucle à la première.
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
        let actions: [(&NSButton, Sel); 5] = [
            (
                &controls.microphone_permission.button,
                sel!(pressMicrophonePermission:),
            ),
            (
                &controls.accessibility_permission.button,
                sel!(pressAccessibilityPermission:),
            ),
            (&controls.restore, sel!(restoreShortcut:)),
            (&controls.beeps, sel!(switchBeeps:)),
            (&controls.launch_at_login, sel!(switchLaunchAtLogin:)),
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
        for (top, height) in GROUP_TOPS.into_iter().zip(GROUP_HEIGHTS) {
            content.addSubview(&group(
                mtm,
                frame(MARGIN, top, CONTENT_WIDTH - 2.0 * MARGIN, height),
            ));
        }
        // Dans un groupe : contrôle, écart de 2 pt, zone d'une ligne, 4 pt, contrôle suivant (pas de `STEP`).
        let [shortcut_top, language_top, sounds_top, _] =
            GROUP_TOPS.map(|top| top + GROUP_TOP_MARGIN);
        let microphone_top = language_top + STEP;
        let try_top = microphone_top + STEP;
        let launch_top = sounds_top + STEP;
        let zone_below = |top: f64| top + CONTROL_HEIGHT + ZONE_GAP;
        let label_beside = |top: f64| top + (CONTROL_HEIGHT - LINE_13) / 2.0;
        let rows = [
            (TextKey::SettingsShortcut, label_beside(shortcut_top)),
            (TextKey::SettingsLanguage, label_beside(language_top)),
            (TextKey::SettingsMicrophone, label_beside(microphone_top)),
            (TextKey::SettingsTryDictation, try_top + 2.0),
        ];
        for (key, top) in rows {
            content.addSubview(&row_label(mtm, texts.get(key), top));
        }
        let places = [
            Place::Column(&controls.shortcut, shortcut_top, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Shortcut, zone_below(shortcut_top)),
            Place::Right(&controls.restore, shortcut_top + CONTROL_HEIGHT + 22.0),
            Place::Column(&controls.language, language_top, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Language, zone_below(language_top)),
            Place::Column(&controls.microphone, microphone_top, CONTROL_HEIGHT),
            Place::Zone(MessageZone::Microphone, zone_below(microphone_top)),
            Place::Column(&controls.try_field, try_top, TRY_FIELD_HEIGHT),
            Place::Full(&controls.beeps, sounds_top),
            Place::Zone(MessageZone::Beeps, zone_below(sounds_top)),
            Place::Full(&controls.launch_at_login, launch_top),
            Place::Zone(MessageZone::LaunchAtLogin, zone_below(launch_top)),
            Place::Zone(
                MessageZone::Accessibility,
                GROUP_TOPS[3] + 2.0 * ROW_HEIGHT + SEPARATOR_HEIGHT + ZONE_GAP,
            ),
        ];
        for place in places {
            self.place(content, place);
        }
        self.place_permission_rows(content);
    }

    /// Les deux lignes d'autorisation et le trait qui les sépare ; le bouton prend sa place à chaque mise à jour.
    fn place_permission_rows(&self, content: &NSView) {
        let separator = new_box(
            self.mtm(),
            frame(
                INNER_X,
                GROUP_TOPS[3] + ROW_HEIGHT,
                INNER_WIDTH,
                SEPARATOR_HEIGHT,
            ),
        );
        content.addSubview(&separator);
        for row in ButtonRow::ALL {
            let views = self.permission_row(row);
            let top = row_top(row);
            views.badge.setFrame(frame(
                INNER_X,
                top + (ROW_HEIGHT - BADGE_SIDE) / 2.0,
                BADGE_SIDE,
                BADGE_SIDE,
            ));
            views
                .name
                .setFrame(frame(INNER_X + NAME_OFFSET, top + 3.0, NAME_WIDTH, LINE_13));
            views.state.setFrame(frame(
                INNER_X + NAME_OFFSET,
                top + 22.0,
                NAME_WIDTH,
                LINE_11,
            ));
            views
                .sentence
                .setFrame(frame(INNER_X + NAME_OFFSET, top + 3.0, NAME_WIDTH, 33.0));
            for view in [
                views.badge.as_ref() as &NSView,
                views.sentence.as_ref(),
                views.name.as_ref(),
                views.state.as_ref(),
                views.button.as_ref(),
            ] {
                content.addSubview(view);
            }
        }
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
            Place::Zone(zone, top) => self.place_zone(content, zone, top),
        }
    }

    fn place_zone(&self, content: &NSView, zone: MessageZone, top: f64) {
        let (x, width) = (INNER_X, INNER_WIDTH);
        let shown = &self.ivars().controls.zones[zone.index()];
        let height = match zone.lines() {
            1 => ZONE_ONE_LINE,
            _ => ZONE_TWO_LINES,
        };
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
        let zones = MessageZone::ALL
            .into_iter()
            .map(|zone| new_zone(mtm, zone))
            .collect();
        let (microphone_permission, accessibility_permission) = permission_rows(mtm, texts);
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
            zones,
            microphone_permission,
            accessibility_permission,
        }
    }

    /// Les sept contrôles, puis les boutons visibles de la section « Autorisations » : l'ordre de tabulation et de
    /// lecture.
    fn tab_order(&self) -> Vec<Retained<NSView>> {
        let views: [&NSView; 7] = [
            &self.shortcut,
            &self.restore,
            &self.language,
            &self.microphone,
            &self.try_field,
            &self.beeps,
            &self.launch_at_login,
        ];
        let mut order: Vec<Retained<NSView>> =
            views.into_iter().map(|view| view.retain()).collect();
        order.extend(
            [&self.microphone_permission, &self.accessibility_permission]
                .into_iter()
                .filter(|views| !views.button.isHidden())
                .map(|views| views.button.retain().into_super().into_super()),
        );
        order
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

/// Le haut d'une ligne d'autorisation, depuis le haut du contenu : la seconde est sous le trait d'un pixel.
fn row_top(row: ButtonRow) -> f64 {
    match row {
        ButtonRow::Microphone => GROUP_TOPS[3],
        ButtonRow::Accessibility => GROUP_TOPS[3] + ROW_HEIGHT + SEPARATOR_HEIGHT,
    }
}

/// Le trait d'un pixel de la section : rempli de `separatorColor`, hors de l'arbre d'accessibilité.
fn new_box(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSBox> {
    let line = NSBox::new(mtm);
    line.setBoxType(NSBoxType::Custom);
    line.setTitlePosition(NSTitlePosition::NoTitle);
    line.setBorderWidth(0.0);
    line.setFillColor(&NSColor::separatorColor());
    line.setFrame(frame);
    line.setAccessibilityElement(false);
    line
}

/// Les deux lignes d'autorisation de la section, vides.
fn permission_rows(
    mtm: MainThreadMarker,
    texts: &Texts,
) -> (PermissionRowViews, PermissionRowViews) {
    let microphone = permission_row(
        mtm,
        texts,
        ButtonRow::Microphone,
        accessibility_ids::SETTINGS_PERMISSION_MICROPHONE,
        accessibility_ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
    );
    let accessibility = permission_row(
        mtm,
        texts,
        ButtonRow::Accessibility,
        accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY,
        accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
    );
    (microphone, accessibility)
}

/// Une ligne d'autorisation vide : le nom, élément de lecture qui porte la phrase de la ligne ; la pastille, l'état et
/// le trait sont cachés à l'accessibilité ; le bouton est masqué jusqu'à la première mise à jour.
fn permission_row(
    mtm: MainThreadMarker,
    texts: &Texts,
    row: ButtonRow,
    id: &str,
    button_id: &str,
) -> PermissionRowViews {
    let badge = NSImageView::new(mtm);
    hide_from_accessibility(&badge);
    let label = |text: &str, size: f64| {
        let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
        label.setFont(Some(&NSFont::systemFontOfSize(size)));
        label.setTextColor(Some(&NSColor::labelColor()));
        label.setLineBreakMode(NSLineBreakMode::ByClipping);
        label
    };
    let name = label(texts.get(row_name_text(row)), 13.0);
    hide_from_accessibility(&name);
    let sentence = label("", 11.0);
    sentence.setTextColor(Some(&NSColor::clearColor()));
    sentence.setSelectable(false);
    sentence.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    sentence.setAccessibilityIdentifier(Some(&NSString::from_str(id)));
    let state = label("", 11.0);
    hide_from_accessibility(&state);
    let button = push_button(mtm, &NSString::new(), button_id);
    button.setBezelStyle(NSBezelStyle::Push);
    button.setRefusesFirstResponder(false);
    button.setHidden(true);
    PermissionRowViews {
        badge,
        sentence,
        name,
        state,
        button,
    }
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
    hide_from_accessibility(&label);
    label
}

/// Un menu local de la colonne des contrôles, nommé `name`.
fn popup(mtm: MainThreadMarker, name: &NSString, id: &str) -> Retained<NSPopUpButton> {
    let popup = TabbablePopUpButton::new(
        mtm,
        NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(CONTROL_WIDTH, CONTROL_HEIGHT),
        ),
    )
    .into_super();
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

/// Un bouton poussoir standard, à la largeur de son libellé, jamais bouton par défaut.
fn push_button(mtm: MainThreadMarker, title: &NSString, id: &str) -> Retained<NSButton> {
    let button = TabbableButton::new(mtm).into_super();
    button.setTitle(title);
    button.setBezelStyle(NSBezelStyle::Push);
    button.setButtonType(NSButtonType::MomentaryPushIn);
    button.sizeToFit();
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
    let checkbox = TabbableButton::new(mtm).into_super();
    checkbox.setTitle(title);
    checkbox.setButtonType(NSButtonType::Switch);
    checkbox.sizeToFit();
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
    hide_from_accessibility(&icon);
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
