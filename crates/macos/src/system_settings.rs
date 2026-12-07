//! `WorkspaceSystemSettings` : l'adaptateur du port de l'ouverture des Réglages système. Ouvre la page « Micro » ou
//! « Accessibilité » de « Confidentialité et sécurité » par `NSWorkspace.openURL`. Pour l'accessibilité,
//! l'application s'inscrit d'abord dans la liste par `AXIsProcessTrustedWithOptions` avec demande : sans cela, une
//! application non signée n'y figure pas et l'utilisateur devrait l'ajouter avec « + » ; macOS peut alors montrer sa
//! propre demande au-dessus de la page (doc/changes/accueil/technical-plan.md, « Décisions sur les points ouverts du
//! QA »). Rien n'est fait sans un clic de l'utilisateur.
// exception: unsafe_code — appel de AXIsProcessTrustedWithOptions et lecture de la constante kAXTrustedCheckOptionPrompt (ApplicationServices), ouverture d'une adresse par NSWorkspace — revoir: 2027-03-01
#![expect(
    unsafe_code,
    reason = "fonction C et constante d'ApplicationServices, NSWorkspace"
)]

use application::ports::{SystemSettingsOpener, SystemSettingsUnavailable};
use domain::welcome::SystemSettingsPage;
use objc2::rc::Retained;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};
use std::ffi::c_void;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    /// Vrai si le processus a l'autorisation accessibilité ; avec la demande, inscrit le processus dans la liste
    /// « Accessibilité » des Réglages système et laisse macOS montrer sa demande.
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    /// Clé de l'option « montrer la demande » (`CFStringRef`).
    static kAXTrustedCheckOptionPrompt: *const c_void;
}

/// L'adresse de la page des Réglages système, source unique des adresses de l'accueil.
#[must_use]
pub const fn system_settings_url(page: SystemSettingsPage) -> &'static str {
    match page {
        SystemSettingsPage::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        SystemSettingsPage::Accessibility => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
    }
}

/// Le résultat de l'ouverture pour la réponse de `NSWorkspace.openURL` (vrai : page ouverte).
///
/// # Errors
/// `SystemSettingsUnavailable` si macOS n'a pas ouvert la page.
pub const fn opening_result(opened: bool) -> Result<(), SystemSettingsUnavailable> {
    if opened {
        Ok(())
    } else {
        Err(SystemSettingsUnavailable)
    }
}

/// L'ouvreur des Réglages système de macOS.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceSystemSettings;

impl SystemSettingsOpener for WorkspaceSystemSettings {
    fn open(&self, page: SystemSettingsPage) -> Result<(), SystemSettingsUnavailable> {
        if page == SystemSettingsPage::Accessibility {
            enrol_in_accessibility_list();
        }
        let address = NSString::from_str(system_settings_url(page));
        let Some(url) = NSURL::URLWithString(&address) else {
            return opening_result(false);
        };
        opening_result(NSWorkspace::sharedWorkspace().openURL(&url))
    }
}

/// Inscrit l'application dans la liste « Accessibilité » des Réglages système (interrupteur désactivé) ; macOS peut
/// montrer sa demande. Le résultat (autorisation déjà accordée ou non) n'est pas utilisé : l'état est lu par le suivi
/// des autorisations.
fn enrol_in_accessibility_list() {
    // SAFETY : constante de chaîne d'ApplicationServices, initialisée au chargement du cadre lié ; c'est un
    // `CFStringRef`, relié sans conversion à `NSString`. Constante absente : rien n'est demandé, la page s'ouvre seule.
    let key = unsafe { kAXTrustedCheckOptionPrompt }.cast::<NSString>();
    // SAFETY : pointeur non nul vers une chaîne constante, valide tant que le cadre est chargé.
    let Some(key) = (unsafe { key.as_ref() }) else {
        return;
    };
    let prompt = NSNumber::new_bool(true);
    let options: Retained<NSDictionary<NSString, NSNumber>> =
        NSDictionary::from_slices(&[key], &[&*prompt]);
    // SAFETY : `NSDictionary` est relié sans conversion à `CFDictionaryRef` ; le dictionnaire vit jusqu'à la fin de
    // l'appel, qui ne le garde pas.
    let _ = unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) };
}
