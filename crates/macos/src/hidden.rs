//! Cacher à l'accessibilité un libellé ou une image purement décoratifs. Sur macOS 26, un contrôle à cellule
//! (`NSTextField`, `NSImageView`) se montre à l'accessibilité par sa cellule : `setAccessibilityElement(false)` sur la
//! vue seule ne le cache pas (mesuré : le texte et l'image restent lus). Il faut le dire aussi à la cellule.

use objc2_app_kit::{NSAccessibility, NSControl};

/// Cache `control` et sa cellule à l'accessibilité.
pub fn hide_from_accessibility(control: &NSControl) {
    control.setAccessibilityElement(false);
    if let Some(cell) = control.cell() {
        cell.setAccessibilityElement(false);
    }
}
