//! Outils des tests d'AppKit : textes français, éléments cherchés par leur identifiant d'accessibilité (comme le
//! pilote du niveau 4), boucle principale tournée jusqu'à une condition, au plus 5 s.

use domain::interface_language::InterfaceLanguage;
use macos::listening_panel::ListeningPanel;
use macos::texts::Texts;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSApplication, NSApplicationDelegate, NSApplicationTerminateReply, NSEvent,
    NSEventModifierFlags, NSEventType, NSView,
};
use objc2_foundation::{
    NSDate, NSNumber, NSObject, NSObjectProtocol, NSPoint, NSRect, NSRunLoop, NSString,
};
use std::cell::Cell;

/// Nombre de tours de la boucle principale, de 10 ms au plus chacun : 5 s en tout.
const PUMP_TURNS: usize = 500;

pub(crate) fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).expect("catalogue lisible")
}

pub(crate) fn french() -> Texts {
    texts(InterfaceLanguage::French)
}

/// L'élément d'identifiant d'accessibilité `id` dans le panneau, s'il y est.
pub(crate) fn element(panel: &ListeningPanel, id: &str) -> Option<Retained<NSView>> {
    find(&*panel.window().contentView()?, id)
}

/// L'élément d'identifiant d'accessibilité `id` sous `view`, s'il y est.
pub(crate) fn find(view: &NSView, id: &str) -> Option<Retained<NSView>> {
    view.subviews().iter().find_map(|child| {
        if child
            .accessibilityIdentifier()
            .map(|id| id.to_string())
            .unwrap_or_default()
            == id
        {
            Some(child)
        } else {
            find(&child, id)
        }
    })
}

/// La valeur d'accessibilité d'un élément, en texte.
pub(crate) fn value(view: &NSView) -> String {
    let Some(value) = view.accessibilityValue() else {
        return String::new();
    };
    match value.downcast::<NSNumber>() {
        Ok(number) => number.stringValue().to_string(),
        Err(value) => value
            .downcast::<NSString>()
            .map(|text| text.to_string())
            .unwrap_or_default(),
    }
}

/// Le nom d'accessibilité d'un élément.
pub(crate) fn label(view: &NSView) -> String {
    view.accessibilityLabel()
        .map(|label| label.to_string())
        .unwrap_or_default()
}

/// `inner` est entièrement dans `outer`.
pub(crate) fn inside(inner: NSRect, outer: NSRect) -> bool {
    inner.origin.x >= outer.origin.x
        && inner.origin.y >= outer.origin.y
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
}

/// Fait tourner la boucle principale (et la file principale) jusqu'à ce que `done` soit vrai ; faux au bout de 5 s.
pub(crate) fn pump_until(done: impl Fn() -> bool) -> bool {
    let run_loop = NSRunLoop::mainRunLoop();
    for _ in 0..PUMP_TURNS {
        if done() {
            return true;
        }
        run_loop.runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.01));
    }
    done()
}

/// Fait tourner la boucle principale pendant `turns` tours de 10 ms, puis rend la main : laisse passer le travail posté
/// sur le fil principal, pour vérifier qu'il n'a rien changé.
pub(crate) fn pump_turns(turns: usize) {
    let run_loop = NSRunLoop::mainRunLoop();
    for _ in 0..turns {
        run_loop.runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.01));
    }
}

define_class!(
    /// Témoin de la fin de l'application : délégué qui compte les demandes de fin faites à AppKit et les annule.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MaloreanVoxTestQuitWitness"]
    #[ivars = Cell<usize>]
    #[derive(Debug)]
    pub(crate) struct QuitWitness;

    unsafe impl NSObjectProtocol for QuitWitness {}

    unsafe impl NSApplicationDelegate for QuitWitness {
        #[unsafe(method(applicationShouldTerminate:))]
        fn should_terminate(&self, _sender: &NSApplication) -> NSApplicationTerminateReply {
            self.ivars().set(self.ivars().get() + 1);
            NSApplicationTerminateReply::TerminateCancel
        }
    }
);

impl QuitWitness {
    /// Le témoin, posé comme délégué de l'application partagée.
    // exception: unsafe_code — initialisation de la classe Objective-C du témoin (NSObject init), comme la cible du menu — revoir: 2027-03-01
    #[expect(unsafe_code, reason = "init de NSObject par objc2")]
    pub(crate) fn install(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Cell::new(0));
        // SAFETY : `init` de NSObject, sur un objet alloué et doté de ses variables.
        let witness: Retained<Self> = unsafe { msg_send![super(this), init] };
        NSApplication::sharedApplication(mtm)
            .setDelegate(Some(ProtocolObject::from_ref(&*witness)));
        witness
    }

    /// Le nombre de demandes de fin reçues.
    pub(crate) fn asked(&self) -> usize {
        self.ivars().get()
    }

    /// Retire le témoin de l'application partagée.
    pub(crate) fn uninstall(&self, mtm: MainThreadMarker) {
        NSApplication::sharedApplication(mtm).setDelegate(None);
    }
}

/// Une pression de touche d'AppKit : `characters` (aussi sans modificateurs), code de touche `code`, à `timestamp`
/// secondes depuis le démarrage du Mac. Fenêtre 0 : l'événement est donné à la main, pas par la file d'AppKit.
pub(crate) fn key_event(
    characters: &str,
    code: u16,
    flags: NSEventModifierFlags,
    timestamp: f64,
) -> Retained<NSEvent> {
    let characters = NSString::from_str(characters);
    NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        NSEventType::KeyDown,
        NSPoint::new(0.0, 0.0),
        flags,
        timestamp,
        0,
        None,
        &characters,
        &characters,
        false,
        code,
    )
    .expect("événement clavier")
}

/// Un clic gauche d'AppKit à `timestamp` secondes depuis le démarrage du Mac, au point `(0, 0)` de la fenêtre 0.
pub(crate) fn mouse_down(timestamp: f64) -> Retained<NSEvent> {
    mouse_down_at(NSPoint::new(0.0, 0.0), 0, timestamp)
}

/// Un clic gauche d'AppKit au point `location` de la fenêtre `window`, à `timestamp` secondes.
pub(crate) fn mouse_down_at(location: NSPoint, window: isize, timestamp: f64) -> Retained<NSEvent> {
    NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDown,
        location,
        NSEventModifierFlags::empty(),
        timestamp,
        window,
        None,
        0,
        1,
        1.0,
    )
    .expect("événement de la souris")
}
