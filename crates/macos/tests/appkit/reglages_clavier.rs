//! La fenêtre « Réglages » réelle et le clavier, sans autorisation : frappes simulées de la dictée (marque
//! `SYNTHETIC_KEY_TAG`), raccourcis d'édition et ⌘W, touches pendant l'attente d'un geste, clic ailleurs et perte du
//! premier plan. Les événements sont construits par le test et donnés à la fenêtre, comme AppKit le ferait.
//! Attendus : doc/changes/reglages/technical-plan.md, étape 10 et décision « Raccourcis d'édition du champ d'essai et
//! ⌘W ».

use crate::reglages_faux::Rig;
use crate::support::{key_event, mouse_down_at, pump_until};
use crate::{Case, test};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::shortcut_requests::ShortcutInput;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::settings::Beeps;
use domain::shortcut::DEFAULT_SHORTCUT;
use macos::settings_window::SettingsWindow;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationDidResignActiveNotification, NSEvent, NSEventModifierFlags,
    NSResponder, NSTextView, NSView,
};
use objc2_core_graphics::{CGEvent, CGEventField, CGEventFlags};
use objc2_foundation::{NSNotificationCenter, NSPoint, NSRange, NSString};
use std::cell::RefCell;

pub(crate) fn cases() -> Vec<Case> {
    vec![
        test(
            "reglages_clavier::a_marked_keystroke_changes_no_box_and_starts_no_wait",
            a_marked_keystroke_changes_no_box_and_starts_no_wait,
        ),
        test(
            "reglages_clavier::a_marked_keystroke_is_written_in_the_try_field_when_it_has_the_focus",
            a_marked_keystroke_is_written_in_the_try_field_when_it_has_the_focus,
        ),
        test(
            "reglages_clavier::a_marked_key_with_command_is_no_key_equivalent",
            a_marked_key_with_command_is_no_key_equivalent,
        ),
        test(
            "reglages_clavier::command_a_selects_all_and_command_z_undoes_then_shift_command_z_redoes",
            command_a_selects_all_and_command_z_undoes_then_shift_command_z_redoes,
        ),
        test(
            "reglages_clavier::copy_cut_and_paste_reach_the_first_responder",
            copy_cut_and_paste_reach_the_first_responder,
        ),
        test(
            "reglages_clavier::command_w_closes_the_window",
            command_w_closes_the_window,
        ),
        test(
            "reglages_clavier::while_waiting_the_window_leaves_every_key_to_the_shortcut_control",
            while_waiting_the_window_leaves_every_key_to_the_shortcut_control,
        ),
        test(
            "reglages_clavier::command_w_while_waiting_leaves_the_window_open",
            command_w_while_waiting_leaves_the_window_open,
        ),
        test(
            "reglages_clavier::a_click_elsewhere_while_waiting_cancels_the_wait_once",
            a_click_elsewhere_while_waiting_cancels_the_wait_once,
        ),
        test(
            "reglages_clavier::losing_the_front_while_waiting_cancels_the_wait",
            losing_the_front_while_waiting_cancels_the_wait,
        ),
    ]
}

/// Une frappe simulée par la dictée : code de touche 0, texte `text`, marque `SYNTHETIC_KEY_TAG`, aucun modificateur
/// sauf `flags` (comme `vox-clavier`).
fn marked(text: &str, flags: CGEventFlags, key_down: bool) -> Retained<NSEvent> {
    let event = CGEvent::new_keyboard_event(None, 0, key_down).expect("événement de CoreGraphics");
    let units: Vec<u16> = text.encode_utf16().collect();
    set_unicode(&event, &units);
    CGEvent::set_integer_value_field(
        Some(&event),
        CGEventField::EventSourceUserData,
        SYNTHETIC_KEY_TAG,
    );
    CGEvent::set_flags(Some(&event), flags);
    NSEvent::eventWithCGEvent(&event).expect("événement d'AppKit")
}

// exception: unsafe_code — texte d'un événement de CoreGraphics (pointeur et longueur, fonction non sûre) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "texte d'un événement de CoreGraphics")]
fn set_unicode(event: &CGEvent, units: &[u16]) {
    // SAFETY : `units` vit pendant l'appel ; sa longueur est donnée exactement.
    unsafe { CGEvent::keyboard_set_unicode_string(Some(event), units.len() as _, units.as_ptr()) };
}

/// Donne une pression et un relâchement marqués à la fenêtre.
fn type_marked(window: &SettingsWindow, text: &str) {
    window.sendEvent(&marked(text, CGEventFlags::empty(), true));
    window.sendEvent(&marked(text, CGEventFlags::empty(), false));
}

fn same(a: &AnyObject, b: &AnyObject) -> bool {
    std::ptr::eq(a, b)
}

fn focus(window: &SettingsWindow, view: &NSView) {
    assert!(window.makeFirstResponder(Some(view)), "focus donné");
}

/// L'éditeur du champ d'essai, quand il a le focus.
fn editor(window: &SettingsWindow) -> Retained<NSTextView> {
    window
        .firstResponder()
        .expect("premier répondeur")
        .downcast::<NSTextView>()
        .expect("éditeur de champ")
}

fn waiting(window: &SettingsWindow) {
    window.show_shortcut_control(&ShortcutControlView {
        shortcut: DEFAULT_SHORTCUT,
        state: ShortcutControlState::Waiting,
        notice: None,
    });
}

fn command(characters: &str, code: u16) -> Retained<NSEvent> {
    key_event(characters, code, NSEventModifierFlags::Command, 1.0)
}

fn a_marked_keystroke_changes_no_box_and_starts_no_wait(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let beeps = window.tab_order()[5].clone();
    focus(&window, &beeps);

    type_marked(&window, " ");
    focus(&window, window.shortcut_control());
    rig.shortcut_inputs();
    type_marked(&window, " ");

    assert_eq!(rig.settings.beeps(), Beeps::Off, "case des bips inchangée");
    assert!(rig.shortcut_inputs().is_empty(), "aucune attente demandée");
    window.sendEvent(&key_event(" ", 49, NSEventModifierFlags::empty(), 2.0));
    assert!(
        matches!(
            rig.shortcut_inputs()[..],
            [ShortcutInput::BeginCapture { .. }]
        ),
        "une vraie pression d'Espace, elle, passe"
    );
    window.close();
}

fn a_marked_keystroke_is_written_in_the_try_field_when_it_has_the_focus(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    focus(&window, window.try_field());

    type_marked(&window, "Bonjour à tous.");

    assert_eq!(editor(&window).string().to_string(), "Bonjour à tous.");
    window.close();
}

fn a_marked_key_with_command_is_no_key_equivalent(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour"));
    focus(&window, window.try_field());
    let editor = editor(&window);
    editor.setSelectedRange(NSRange::new(7, 0));

    let taken = window.performKeyEquivalent(&marked("a", CGEventFlags::MaskCommand, true));

    assert!(
        !taken,
        "une frappe de la dictée n'est jamais un équivalent clavier"
    );
    assert_eq!(
        editor.selectedRange(),
        NSRange::new(7, 0),
        "rien n'est sélectionné"
    );
    window.close();
}

fn command_a_selects_all_and_command_z_undoes_then_shift_command_z_redoes(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour le monde"));
    focus(&window, window.try_field());
    let editor = editor(&window);

    assert!(window.performKeyEquivalent(&command("a", 0)));
    assert_eq!(
        editor.selectedRange(),
        NSRange::new(0, 16),
        "tout le texte sélectionné"
    );
    window.sendEvent(&key_event("Salut", 0, NSEventModifierFlags::empty(), 1.0));
    assert_eq!(editor.string().to_string(), "Salut");
    assert!(window.performKeyEquivalent(&command("z", 6)));
    assert_eq!(
        editor.string().to_string(),
        "Bonjour le monde",
        "⌘Z défait l'insertion"
    );
    let redo = key_event(
        "z",
        6,
        NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
        1.0,
    );
    assert!(window.performKeyEquivalent(&redo));
    assert_eq!(editor.string().to_string(), "Salut", "⇧⌘Z la refait");
    window.close();
}

define_class!(
    /// Répondeur espion : relève les actions d'édition qu'il reçoit, sans toucher au presse-papiers du Mac.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxTestEditSpy"]
    #[ivars = RefCell<Vec<&'static str>>]
    #[derive(Debug)]
    struct EditSpy;

    impl EditSpy {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts(&self) -> bool {
            true
        }

        #[unsafe(method(copy:))]
        fn copy(&self, _sender: Option<&AnyObject>) {
            self.ivars().borrow_mut().push("copy:");
        }

        #[unsafe(method(cut:))]
        fn cut(&self, _sender: Option<&AnyObject>) {
            self.ivars().borrow_mut().push("cut:");
        }

        #[unsafe(method(paste:))]
        fn paste(&self, _sender: Option<&AnyObject>) {
            self.ivars().borrow_mut().push("paste:");
        }
    }
);

// exception: unsafe_code — initialisation de la classe Objective-C de l'espion (NSView init) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "init de NSView par objc2")]
fn edit_spy(mtm: MainThreadMarker) -> Retained<EditSpy> {
    let this = EditSpy::alloc(mtm).set_ivars(RefCell::new(Vec::new()));
    // SAFETY : `init` de NSView, sur un objet alloué et doté de ses variables.
    unsafe { msg_send![super(this), init] }
}

fn copy_cut_and_paste_reach_the_first_responder(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let spy = edit_spy(mtm);
    window.contentView().expect("contenu").addSubview(&spy);
    focus(&window, &spy);

    for (characters, code) in [("c", 8), ("x", 7), ("v", 9)] {
        assert!(
            window.performKeyEquivalent(&command(characters, code)),
            "⌘{characters}"
        );
    }

    assert_eq!(*spy.ivars().borrow(), ["copy:", "cut:", "paste:"]);
    spy.removeFromSuperview();
    window.close();
}

fn command_w_closes_the_window(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour."));
    focus(&window, window.try_field());

    assert!(window.performKeyEquivalent(&command("w", 13)));

    assert!(!window.isVisible(), "⌘W ferme les Réglages");
    assert_eq!(window.try_field().stringValue().to_string(), "");
}

fn while_waiting_the_window_leaves_every_key_to_the_shortcut_control(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour."));
    focus(&window, window.shortcut_control());
    waiting(&window);
    rig.shortcut_inputs();

    for (characters, code) in [("\t", 48), ("\u{1b}", 53), ("\r", 36)] {
        window.sendEvent(&key_event(
            characters,
            code,
            NSEventModifierFlags::empty(),
            3.0,
        ));
    }
    for (characters, code) in [("w", 13), ("v", 9)] {
        assert!(
            window.performKeyEquivalent(&command(characters, code)),
            "⌘{characters} avalé"
        );
    }

    assert!(window.isVisible(), "la fenêtre reste ouverte");
    let responder = window.firstResponder().expect("premier répondeur");
    assert!(
        same(&responder, window.shortcut_control()),
        "le focus ne bouge pas"
    );
    assert_eq!(window.try_field().stringValue().to_string(), "Bonjour.");
    assert!(
        rig.shortcut_inputs().is_empty(),
        "le geste est lu par l'écoute du clavier"
    );
    window.close();
}

// @spec raccourci.choisir.cmd-w-pendant-l-attente
fn command_w_while_waiting_leaves_the_window_open(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    focus(&window, window.shortcut_control());
    waiting(&window);

    let event = command("w", 13);
    let taken = window.performKeyEquivalent(&event);
    window.sendEvent(&event);

    assert!(taken, "⌘W est un geste du contrôle « Raccourci »");
    assert!(window.isVisible(), "les Réglages restent ouverts");
    window.close();
}

fn a_click_elsewhere_while_waiting_cancels_the_wait_once(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    rig.shortcut_inputs();
    let number = window.windowNumber();
    window.sendEvent(&mouse_down_at(NSPoint::new(8.0, 8.0), number, 3.0));
    assert!(
        rig.shortcut_inputs().is_empty(),
        "hors attente, un clic n'annule rien"
    );
    waiting(&window);

    window.sendEvent(&mouse_down_at(NSPoint::new(8.0, 8.0), number, 4.0));
    {
        let received = rig.shortcut_inputs();
        assert!(
            matches!(received.as_slice(), [ShortcutInput::CancelCapture]),
            "clic ailleurs : {received:?}"
        );
    }
    let shortcut = window.shortcut_control().frame();
    let on_control = NSPoint::new(shortcut.origin.x + 10.0, shortcut.origin.y + 10.0);
    window.sendEvent(&mouse_down_at(on_control, number, 5.0));

    {
        let received = rig.shortcut_inputs();
        assert!(
            matches!(received.as_slice(), [ShortcutInput::CancelCapture]),
            "le second clic sur le contrôle n'annule qu'une fois, par le contrôle : {received:?}"
        );
    }
    window.close();
}

fn losing_the_front_while_waiting_cancels_the_wait(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    rig.shortcut_inputs();
    let application = NSApplication::sharedApplication(mtm);
    let post = || post_resign_active(&application);

    post();
    assert!(rig.shortcut_inputs().is_empty(), "hors attente, rien");
    waiting(&window);
    post();

    assert!(pump_until(|| true));
    {
        let received = rig.shortcut_inputs();
        assert!(
            matches!(received.as_slice(), [ShortcutInput::CancelCapture]),
            "{received:?}"
        );
    }
    window.close();
}

/// Annonce, comme AppKit, que l'application a perdu le premier plan.
// exception: unsafe_code — constante d'AppKit et envoi d'une notification (fonctions non sûres générées par objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "notification d'AppKit")]
fn post_resign_active(application: &NSApplication) {
    // SAFETY : nom de notification d'AppKit, toujours défini ; l'application vit pendant l'appel.
    unsafe {
        NSNotificationCenter::defaultCenter().postNotificationName_object(
            NSApplicationDidResignActiveNotification,
            Some(application),
        );
    }
}
