//! Outils des tests d'AppKit : textes français, éléments cherchés par leur identifiant d'accessibilité (comme le
//! pilote du niveau 4), boucle principale tournée jusqu'à une condition, au plus 5 s.

use domain::interface_language::InterfaceLanguage;
use macos::listening_panel::ListeningPanel;
use macos::texts::Texts;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSView};
use objc2_foundation::{NSDate, NSNumber, NSRect, NSRunLoop, NSString};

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

fn find(view: &NSView, id: &str) -> Option<Retained<NSView>> {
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
