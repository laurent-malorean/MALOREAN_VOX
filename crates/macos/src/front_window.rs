//! Le cadre de la première fenêtre ordinaire (couche 0) de l'application au premier plan, lu dans la liste des
//! fenêtres de macOS. Seuls le numéro du processus, la couche et le cadre sont lus : aucune autorisation n'est
//! demandée (le nom des fenêtres, seul protégé, n'est pas lu).
// exception: unsafe_code — liste des fenêtres de Core Graphics vue comme un tableau de Foundation (passerelle sans copie d'Apple)
#![expect(unsafe_code, reason = "passerelle entre Core Foundation et Foundation")]

use crate::panel_layout::{Rect, ScreenFrame, from_top_left};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSWorkspace;
use objc2_core_foundation::CFArray;
use objc2_core_graphics::{CGWindowListCopyWindowInfo, CGWindowListOption, kCGNullWindowID};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, ns_string};

/// Le cadre, en coordonnées d'AppKit, de la fenêtre de l'application au premier plan ; `None` si elle n'en a pas à
/// l'écran (ou s'il n'y a ni application au premier plan, ni écran).
#[must_use]
pub fn front_window_frame(screens: &[ScreenFrame]) -> Option<Rect> {
    let main_height = screens.first()?.frame.height;
    let pid = NSWorkspace::sharedWorkspace()
        .frontmostApplication()?
        .processIdentifier();
    let windows = CGWindowListCopyWindowInfo(
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements,
        kCGNullWindowID,
    )?;
    // SAFETY : un `CFArray` de Core Foundation est un `NSArray` (passerelle sans copie) ; ses éléments sont des
    // dictionnaires de description de fenêtre.
    let windows: &NSArray<NSDictionary<NSString, AnyObject>> =
        unsafe { &*std::ptr::from_ref::<CFArray>(&windows).cast() };
    windows
        .iter()
        .find(|window| {
            number(window, ns_string!("kCGWindowOwnerPID")) == Some(f64::from(pid))
                && number(window, ns_string!("kCGWindowLayer")) == Some(0.0)
        })
        .and_then(|window| bounds(&window))
        .map(|frame| from_top_left(frame, main_height))
}

/// Le nombre rangé sous `key`.
fn number(dictionary: &NSDictionary<NSString, AnyObject>, key: &NSString) -> Option<f64> {
    let value: Retained<AnyObject> = dictionary.objectForKey(key)?;
    value
        .downcast::<NSNumber>()
        .ok()
        .map(|number| number.doubleValue())
}

/// Le cadre de la fenêtre, mesuré depuis le coin haut gauche de l'écran principal.
fn bounds(window: &NSDictionary<NSString, AnyObject>) -> Option<Rect> {
    let bounds = window
        .objectForKey(ns_string!("kCGWindowBounds"))?
        .downcast::<NSDictionary>()
        .ok()?;
    // SAFETY : le dictionnaire du cadre a des clés texte et des valeurs nombre (CGRectCreateDictionaryRepresentation).
    let bounds: &NSDictionary<NSString, AnyObject> = unsafe { bounds.cast_unchecked() };
    Some(Rect {
        x: number(bounds, ns_string!("X"))?,
        y: number(bounds, ns_string!("Y"))?,
        width: number(bounds, ns_string!("Width"))?,
        height: number(bounds, ns_string!("Height"))?,
    })
}
