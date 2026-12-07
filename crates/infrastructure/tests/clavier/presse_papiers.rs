//! Garde statique de la règle `ecriture.sans-presse-papiers` : le programme de la frappe ne cite aucun accès au
//! presse-papiers. Ne remplace pas les preuves de niveau 3 (presse-papiers relevé avant et après la frappe).

/// Source de `vox-clavier`, seul programme qui tape.
const VOX_CLAVIER: &str = include_str!("../../swift/vox-clavier.swift");

// @rule ecriture.sans-presse-papiers
#[test]
fn the_typing_program_never_names_the_clipboard() {
    assert!(
        VOX_CLAVIER.contains("CGEvent"),
        "la source lue est bien celle de vox-clavier"
    );
    for access in [
        "NSPasteboard",
        "UIPasteboard",
        "pbcopy",
        "pbpaste",
        "Pasteboard",
    ] {
        assert!(!VOX_CLAVIER.contains(access), "vox-clavier cite {access}");
    }
}
