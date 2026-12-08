//! L'activation de l'application devant une autre : l'accueil et les Réglages la demandent de la même façon.

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;

/// Passe l'application au premier plan, devant l'application active. L'activation coopérative (`activate`) ne le fait
/// pas quand la demande ne vient pas d'un geste de l'utilisateur sur cette application (accueil ouvert sur une dictée
/// refusée, Réglages ouverts par l'accessibilité, vu au niveau 4) : seule la demande d'Apple qui ignore les autres
/// applications le fait encore.
pub fn bring_to_front(mtm: MainThreadMarker) {
    // exception: deprecated — activateIgnoringOtherApps, seule activation qui passe devant l'application active (activate échoue, vu au niveau 3) — revoir: 2027-03-01
    #[expect(
        deprecated,
        reason = "seule activation qui passe devant l'application active"
    )]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}
