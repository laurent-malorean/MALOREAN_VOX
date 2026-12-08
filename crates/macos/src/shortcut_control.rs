//! `ShortcutControl` : le contrôle « Raccourci » des Réglages (296 × 24 pt), dessiné comme un champ arrondi non
//! éditable, patron des enregistreurs de Clavier › Raccourcis. Il ne décide de rien : un clic ou Espace au repos
//! demande l'attente d'un geste (`ShortcutRequests::begin_capture`, à l'heure de l'événement), un second clic pendant
//! l'attente l'annule ; pendant l'attente il avale toute touche, le geste étant lu par l'écoute du clavier
//! (`WatchShortcut`). Il montre ce que décide le cas d'usage (`show`).
// exception: unsafe_code — appels d'AppKit par objc2 et sous-classe Objective-C de NSView (define_class!) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels d'AppKit par objc2")]

use crate::accessibility_ids;
use crate::hidden::hide_from_accessibility;
use crate::settings_presentation::shortcut_label;
use crate::texts::{TextKey, Texts};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::shortcut_requests::ShortcutRequests;
use domain::keyboard::KeyTime;
use domain::shortcut::DEFAULT_SHORTCUT;
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSBezierPath, NSColor, NSEvent,
    NSEventModifierFlags, NSFont, NSLineBreakMode, NSResponder, NSTextAlignment, NSTextField,
    NSView,
};
use objc2_foundation::{NSPoint, NSProcessInfo, NSRect, NSSize, NSString, ns_string};
use std::cell::{Cell, RefCell};

/// Largeur du contrôle, en points (colonne des contrôles).
pub const WIDTH: f64 = 296.0;
/// Hauteur du contrôle, en points.
pub const HEIGHT: f64 = 24.0;
/// Rayon des coins.
const RADIUS: f64 = 6.0;
/// Épaisseur du contour d'attente.
const WAITING_BORDER: f64 = 3.0;
/// Marge du texte à gauche et à droite.
const TEXT_MARGIN: f64 = 8.0;
/// Hauteur de la ligne de texte (13 pt).
const TEXT_HEIGHT: f64 = 16.0;
/// Code de la touche Espace.
const SPACE_KEY_CODE: u16 = 49;

/// Ce que garde le contrôle.
#[derive(Debug)]
pub struct ShortcutControlIvars {
    texts: Texts,
    requests: ShortcutRequests,
    waiting: Cell<bool>,
    text: RefCell<String>,
    label: Retained<NSTextField>,
}

define_class!(
    /// Le contrôle « Raccourci ».
    #[unsafe(super(NSView, NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxShortcutControl"]
    #[ivars = ShortcutControlIvars]
    #[derive(Debug)]
    pub struct ShortcutControl;

    impl ShortcutControl {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        /// Toujours dans la boucle de tabulation, quel que soit le réglage « Navigation au clavier » de macOS.
        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            true
        }

        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            false
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                window.makeFirstResponder(Some(self));
            }
            self.pressed(event_time(event));
        }

        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            if self.ivars().waiting.get() {
                return;
            }
            if event.keyCode() == SPACE_KEY_CODE && !has_modifiers(event) {
                self.pressed(event_time(event));
                return;
            }
            let _: () = unsafe { msg_send![super(self), keyDown: event] };
        }

        #[unsafe(method(performKeyEquivalent:))]
        fn perform_key_equivalent(&self, event: &NSEvent) -> bool {
            // Pendant l'attente, toute touche est un geste : aucun équivalent clavier ne part.
            self.ivars().waiting.get()
                || unsafe { msg_send![super(self), performKeyEquivalent: event] }
        }

        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_perform_press(&self) -> bool {
            self.pressed(now());
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            let waiting = self.ivars().waiting.get();
            let width = if waiting { WAITING_BORDER } else { 1.0 };
            let path = rounded(self.bounds(), width / 2.0);
            NSColor::controlBackgroundColor().setFill();
            path.fill();
            let border = if waiting {
                NSColor::controlAccentColor()
            } else {
                NSColor::separatorColor()
            };
            border.setStroke();
            path.setLineWidth(width);
            path.stroke();
        }

        #[unsafe(method(drawFocusRingMask))]
        fn draw_focus_ring_mask(&self) {
            rounded(self.bounds(), 0.0).fill();
        }

        #[unsafe(method(focusRingMaskBounds))]
        fn focus_ring_mask_bounds(&self) -> NSRect {
            self.bounds()
        }
    }
);

impl ShortcutControl {
    /// Le contrôle au repos, qui montre « ⌘ droite » et envoie ses demandes à `requests`.
    #[must_use]
    pub fn new(mtm: MainThreadMarker, texts: Texts, requests: ShortcutRequests) -> Retained<Self> {
        let label = NSTextField::labelWithString(ns_string!(""), mtm);
        label.setFont(Some(&NSFont::systemFontOfSize(13.0)));
        label.setTextColor(Some(&NSColor::labelColor()));
        label.setAlignment(NSTextAlignment::Center);
        label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
        hide_from_accessibility(&label);
        label.setFrame(NSRect::new(
            NSPoint::new(TEXT_MARGIN, (HEIGHT - TEXT_HEIGHT) / 2.0),
            NSSize::new(WIDTH - 2.0 * TEXT_MARGIN, TEXT_HEIGHT),
        ));
        let name = NSString::from_str(texts.get(TextKey::SettingsShortcut));
        let help = NSString::from_str(texts.get(TextKey::SettingsShortcutHelp));
        let this = Self::alloc(mtm).set_ivars(ShortcutControlIvars {
            texts,
            requests,
            waiting: Cell::new(false),
            text: RefCell::new(String::new()),
            label,
        });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, HEIGHT));
        let control: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
        control.addSubview(&control.ivars().label);
        control.setAccessibilityElement(true);
        control.setAccessibilityRole(Some(unsafe { NSAccessibilityButtonRole }));
        control.setAccessibilityLabel(Some(&name));
        control.setAccessibilityHelp(Some(&help));
        control.setAccessibilityIdentifier(Some(&NSString::from_str(
            accessibility_ids::SETTINGS_SHORTCUT,
        )));
        control.show(&ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        });
        control
    }

    /// Montre le raccourci en vigueur, ou « Pressez un raccourci… » pendant l'attente d'un geste. Le message éventuel
    /// est montré par la fenêtre, dans sa zone.
    pub fn show(&self, view: &ShortcutControlView) {
        let ivars = self.ivars();
        let waiting = view.state == ShortcutControlState::Waiting;
        let text = if waiting {
            ivars.texts.get(TextKey::SettingsShortcutWaiting).to_owned()
        } else {
            shortcut_label(&view.shortcut, &ivars.texts)
        };
        ivars.waiting.set(waiting);
        let string = NSString::from_str(&text);
        ivars.label.setStringValue(&string);
        unsafe { self.setAccessibilityValue(Some(&string)) };
        ivars.text.replace(text);
        self.setNeedsDisplay(true);
    }

    /// Vrai pendant l'attente d'un geste.
    #[must_use]
    pub fn is_waiting(&self) -> bool {
        self.ivars().waiting.get()
    }

    /// Le texte affiché.
    #[must_use]
    pub fn text(&self) -> String {
        self.ivars().text.borrow().clone()
    }

    /// Clic, Espace ou pression par l'accessibilité : attendre un geste depuis `since`, ou annuler l'attente.
    fn pressed(&self, since: KeyTime) {
        let ivars = self.ivars();
        if ivars.waiting.get() {
            ivars.requests.cancel_capture();
        } else {
            ivars.requests.begin_capture(since);
        }
    }
}

/// L'heure d'un événement d'AppKit, en nanosecondes depuis le démarrage du Mac (même base que l'écoute du clavier).
fn event_time(event: &NSEvent) -> KeyTime {
    seconds_to_key_time(event.timestamp())
}

/// L'heure présente, même base (pression par l'accessibilité, sans événement).
fn now() -> KeyTime {
    seconds_to_key_time(NSProcessInfo::processInfo().systemUptime())
}

// exception: clippy::cast_possible_truncation, clippy::cast_sign_loss — secondes depuis le démarrage, positives et bien en deçà de u64::MAX nanosecondes — revoir: 2027-03-01
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "secondes depuis le démarrage, positives et bien en deçà de u64::MAX nanosecondes"
)]
fn seconds_to_key_time(seconds: f64) -> KeyTime {
    KeyTime::from_nanos((seconds * 1e9).round() as u64)
}

/// Vrai si l'événement porte ⌘, ⌥, ⌃ ou ⇧ (le verrouillage des majuscules ne compte pas).
fn has_modifiers(event: &NSEvent) -> bool {
    event.modifierFlags().intersects(
        NSEventModifierFlags::Command
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Shift,
    )
}

/// Le rectangle arrondi du contrôle, rentré de `inset`.
fn rounded(bounds: NSRect, inset: f64) -> Retained<NSBezierPath> {
    let rect = NSRect::new(
        NSPoint::new(bounds.origin.x + inset, bounds.origin.y + inset),
        NSSize::new(
            2.0f64.mul_add(-inset, bounds.size.width),
            2.0f64.mul_add(-inset, bounds.size.height),
        ),
    );
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, RADIUS, RADIUS)
}
