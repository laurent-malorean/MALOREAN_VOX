//! L'application AppKit : politique « accessoire » (aucune icône dans le Dock, aucune fenêtre principale ; l'icône de
//! la barre des menus est sa seule présence), puis sa boucle.

use domain::interface_language::InterfaceLanguage;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use objc2_foundation::NSLocale;

/// L'application partagée, en politique « accessoire ».
#[must_use]
pub fn accessory_application(mtm: MainThreadMarker) -> Retained<NSApplication> {
    let application = NSApplication::sharedApplication(mtm);
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    application
}

/// Les langues préférées du Mac, dans l'ordre (`fr-FR`, `en-US`…), telles que les voit ce processus (l'argument
/// `-AppleLanguages` compris).
#[must_use]
pub fn preferred_languages() -> Vec<String> {
    NSLocale::preferredLanguages()
        .iter()
        .map(|language| language.to_string())
        .collect()
}

/// La langue de l'interface d'après les langues préférées du Mac.
#[must_use]
pub fn interface_language() -> InterfaceLanguage {
    let languages = preferred_languages();
    let tags: Vec<&str> = languages.iter().map(String::as_str).collect();
    InterfaceLanguage::from_preferred_languages(&tags)
}
