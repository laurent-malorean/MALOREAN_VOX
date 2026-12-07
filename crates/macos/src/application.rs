//! L'application AppKit : politique « accessoire » (aucune icône dans le Dock, aucune fenêtre principale ; l'icône de
//! la barre des menus est sa seule présence), puis sa boucle.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

/// L'application partagée, en politique « accessoire ».
#[must_use]
pub fn accessory_application(mtm: MainThreadMarker) -> Retained<NSApplication> {
    let application = NSApplication::sharedApplication(mtm);
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    application
}
