//! Exigence `raccourci.retablir` : « Rétablir le raccourci par défaut » fait de « ⌘ droite » tapoté le raccourci de
//! dictée, comme un geste accepté. Le domaine donne ce raccourci et sa reconnaissance ; le cas d'usage l'applique.

use crate::common::{CMD_RIGHT, Keyboard, f, function};
use domain::keyboard::{Key, Modifiers};
use domain::shortcut::{
    DEFAULT_SHORTCUT, DictationShortcut, SystemShortcut, effective_dictation_shortcut,
    is_taken_by_macos,
};

/// Le raccourci rétabli, depuis un raccourci de dictée choisi « F5 ».
fn restored_from_f5() -> DictationShortcut {
    let chosen = function(5, &[]);
    assert_ne!(chosen, DEFAULT_SHORTCUT);
    DEFAULT_SHORTCUT
}

// @spec raccourci.retablir.defaut
#[test]
fn restoring_makes_right_command_tapped_the_shortcut_again() {
    let restored = restored_from_f5();

    assert_eq!(restored.to_stored(), "Cmd droite");
    let mut keyboard = Keyboard::new(restored);
    keyboard.press(f(5), 1_000);
    keyboard.release(f(5), 1_050);
    assert_eq!(keyboard.toggles(), 0);
    keyboard.tap_modifier(CMD_RIGHT, 2_000, 100);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.retablir.deja-par-defaut
#[test]
fn restoring_when_already_by_default_is_accepted_without_refusal_and_still_toggles() {
    // Rien de ce que macOS prend ne peut retirer « ⌘ droite » : une touche seule n'est jamais un raccourci de macOS.
    let every_macos_shortcut = [
        SystemShortcut {
            key: Key::Modifier(CMD_RIGHT),
            modifiers: Modifiers::NONE,
            enabled: true,
        },
        SystemShortcut {
            key: f(5),
            modifiers: Modifiers::NONE,
            enabled: true,
        },
    ];

    assert_eq!(
        DictationShortcut::from_gesture(Key::Modifier(CMD_RIGHT), Modifiers::NONE),
        Ok(DEFAULT_SHORTCUT)
    );
    assert!(!is_taken_by_macos(&DEFAULT_SHORTCUT, &every_macos_shortcut));
    assert_eq!(
        effective_dictation_shortcut(Some(&DEFAULT_SHORTCUT), &every_macos_shortcut),
        DEFAULT_SHORTCUT
    );
    let mut keyboard = Keyboard::new(DEFAULT_SHORTCUT);
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 100);
    assert_eq!(keyboard.toggles(), 1);
}
