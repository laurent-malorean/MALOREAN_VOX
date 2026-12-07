//! Identifiants d'accessibilité fixes, cherchés par le pilote des tests du niveau 4.

use macos::accessibility_ids;

#[test]
fn the_accessibility_identifiers_are_the_fixed_ones_of_the_plan() {
    assert_eq!(accessibility_ids::LISTENING_PANEL, "vox.panneau-d-ecoute");
    assert_eq!(
        accessibility_ids::LISTENING_INDICATOR,
        "vox.voyant-d-ecoute"
    );
    assert_eq!(accessibility_ids::MIC_LEVEL, "vox.niveau-du-micro");
    assert_eq!(accessibility_ids::MESSAGE, "vox.message");
    assert_eq!(accessibility_ids::STATUS_ICON, "vox.icone");
    assert_eq!(accessibility_ids::MENU_DICTATE, "vox.menu.dicter");
    assert_eq!(accessibility_ids::MENU_SETTINGS, "vox.menu.reglages");
    assert_eq!(accessibility_ids::MENU_QUIT, "vox.menu.quitter");
}

#[test]
fn the_accessibility_identifiers_are_distinct() {
    for (i, a) in accessibility_ids::ALL.iter().enumerate() {
        for b in &accessibility_ids::ALL[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
