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
    assert_eq!(accessibility_ids::MENU_WELCOME, "vox.menu.accueil");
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

#[test]
fn the_welcome_identifiers_are_the_eight_of_the_plan_and_among_all() {
    let welcome = [
        (accessibility_ids::WELCOME, "vox.accueil"),
        (accessibility_ids::WELCOME_TITLE, "vox.accueil.titre"),
        (accessibility_ids::WELCOME_MICROPHONE, "vox.accueil.micro"),
        (
            accessibility_ids::WELCOME_MICROPHONE_BUTTON,
            "vox.accueil.micro.bouton",
        ),
        (
            accessibility_ids::WELCOME_ACCESSIBILITY,
            "vox.accueil.accessibilite",
        ),
        (
            accessibility_ids::WELCOME_ACCESSIBILITY_BUTTON,
            "vox.accueil.accessibilite.bouton",
        ),
        (
            accessibility_ids::WELCOME_NEW_VERSION,
            "vox.accueil.nouvelle-version",
        ),
        (
            accessibility_ids::WELCOME_CONCLUSION,
            "vox.accueil.conclusion",
        ),
    ];
    for (id, expected) in welcome {
        assert_eq!(id, expected);
        assert!(accessibility_ids::ALL.contains(&id), "{id} absent de ALL");
    }
}
