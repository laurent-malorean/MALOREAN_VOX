//! Exigences `raccourci.refuser-une-touche-de-texte`, `raccourci.refuser-une-touche-speciale-seule` et
//! `raccourci.refuser-un-geste-hors-des-formes` : le domaine refuse le geste et dit pourquoi ; le message et le
//! raccourci de dictée gardé reviennent au cas d'usage.

use crate::common::{CMD_LEFT, Capture, OPTION_LEFT, SHIFT_LEFT, f, function, letter};
use domain::keyboard::{Key, NamedKey};
use domain::shortcut::{DictationShortcut, ShortcutRefusal};

/// Attente commencée à 1 000 ms ; le geste suit.
fn refusal_of(modifiers: &[domain::keyboard::SidedModifier], key: Key) -> ShortcutRefusal {
    let mut capture = Capture::since(1_000);
    capture.chord(modifiers, key, 2_000);
    match capture.only_gesture() {
        Err(refusal) => refusal,
        Ok(shortcut) => panic!("{shortcut:?} accepté au lieu d'être refusé"),
    }
}

fn named(key: NamedKey) -> Key {
    Key::Named(key)
}

// @spec raccourci.refuser-une-touche-de-texte.lettre
#[test]
fn shift_a_would_type_text() {
    assert_eq!(
        refusal_of(&[SHIFT_LEFT], letter('a')),
        ShortcutRefusal::TypesText
    );
}

// @spec raccourci.refuser-une-touche-de-texte.seule
#[test]
fn a_alone_would_type_text() {
    assert_eq!(refusal_of(&[], letter('a')), ShortcutRefusal::TypesText);
}

// @spec raccourci.refuser-une-touche-de-texte.option
#[test]
fn option_e_would_type_text() {
    assert_eq!(
        refusal_of(&[OPTION_LEFT], letter('e')),
        ShortcutRefusal::TypesText
    );
}

// @spec raccourci.refuser-une-touche-de-texte.maj-et-option
#[test]
fn shift_option_a_would_type_text() {
    assert_eq!(
        refusal_of(&[SHIFT_LEFT, OPTION_LEFT], letter('a')),
        ShortcutRefusal::TypesText
    );
}

// @spec raccourci.refuser-une-touche-de-texte.chiffre
#[test]
fn a_digit_alone_would_type_text_from_the_top_row_or_the_keypad() {
    // 1 de la rangée du haut et 5 du pavé numérique donnent tous deux leur chiffre.
    assert_eq!(refusal_of(&[], letter('1')), ShortcutRefusal::TypesText);
    assert_eq!(refusal_of(&[], letter('5')), ShortcutRefusal::TypesText);
}

// @spec raccourci.refuser-une-touche-de-texte.lettre-accentuee
#[test]
fn an_accented_letter_alone_would_type_text() {
    assert_eq!(refusal_of(&[], letter('é')), ShortcutRefusal::TypesText);
}

// @spec raccourci.refuser-une-touche-speciale-seule.echap-seule
#[test]
fn escape_alone_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[], named(NamedKey::Escape)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.espace-avec-maj
#[test]
fn shift_space_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[SHIFT_LEFT], named(NamedKey::Space)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.retour-seul
#[test]
fn return_alone_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[], named(NamedKey::Return)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.tab-avec-option
#[test]
fn option_tab_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[OPTION_LEFT], named(NamedKey::Tab)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.fleche-avec-option
#[test]
fn option_left_arrow_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[OPTION_LEFT], named(NamedKey::LeftArrow)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option
#[test]
fn shift_option_space_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[SHIFT_LEFT, OPTION_LEFT], named(NamedKey::Space)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

// @spec raccourci.refuser-une-touche-speciale-seule.fleche-seule
#[test]
fn up_arrow_alone_cannot_serve_alone() {
    assert_eq!(
        refusal_of(&[], named(NamedKey::UpArrow)),
        ShortcutRefusal::SpecialKeyAlone
    );
}

#[test]
fn the_other_arrows_cannot_serve_alone_either() {
    for arrow in [NamedKey::RightArrow, NamedKey::DownArrow] {
        assert_eq!(
            refusal_of(&[], named(arrow)),
            ShortcutRefusal::SpecialKeyAlone
        );
    }
}

// @spec raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes
#[test]
fn two_modifiers_tapped_together_are_not_a_shortcut() {
    let mut capture = Capture::since(1_000);
    capture.press_modifier(CMD_LEFT, 2_000);
    capture.press_modifier(SHIFT_LEFT, 2_000);
    capture.release_modifier(SHIFT_LEFT, 2_200);
    capture.release_modifier(CMD_LEFT, 2_200);

    assert_eq!(capture.only_gesture(), Err(ShortcutRefusal::NotAShortcut));
}

#[test]
fn both_command_keys_tapped_together_are_not_a_shortcut() {
    let mut capture = Capture::since(1_000);
    capture.press_modifier(CMD_LEFT, 2_000);
    capture.press_modifier(crate::common::CMD_RIGHT, 2_010);
    capture.release_modifier(crate::common::CMD_RIGHT, 2_100);
    capture.release_modifier(CMD_LEFT, 2_110);

    assert_eq!(capture.only_gesture(), Err(ShortcutRefusal::NotAShortcut));
}

// @spec raccourci.refuser-un-geste-hors-des-formes.suppr-seule
#[test]
fn delete_alone_is_not_a_shortcut() {
    assert_eq!(
        refusal_of(&[], named(NamedKey::Delete)),
        ShortcutRefusal::NotAShortcut
    );
}

// @spec raccourci.refuser-un-geste-hors-des-formes.f13
#[test]
fn f13_is_not_a_shortcut_and_the_wait_goes_on() {
    let mut capture = Capture::since(1_000);
    capture.chord(&[], f(13), 2_000);
    capture.chord(&[], f(5), 3_000);

    assert_eq!(
        capture.gestures(),
        [Err(ShortcutRefusal::NotAShortcut), Ok(function(5, &[]))]
    );
}

// @spec raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule
#[test]
fn a_comma_alone_is_not_a_shortcut() {
    assert_eq!(refusal_of(&[], letter(',')), ShortcutRefusal::NotAShortcut);
}

// @spec raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd
#[test]
fn command_f19_is_not_a_shortcut() {
    assert_eq!(
        refusal_of(&[CMD_LEFT], f(19)),
        ShortcutRefusal::NotAShortcut
    );
}

#[test]
fn f12_is_the_last_function_key_accepted_and_f13_to_f19_are_refused_with_any_modifiers() {
    assert_eq!(
        DictationShortcut::from_gesture(f(12), domain::keyboard::Modifiers::NONE),
        Ok(function(12, &[]))
    );
    for number in 13..=19 {
        for modifiers in [&[][..], &[SHIFT_LEFT][..], &[CMD_LEFT, OPTION_LEFT][..]] {
            assert_eq!(
                refusal_of(modifiers, f(number)),
                ShortcutRefusal::NotAShortcut,
                "F{number}"
            );
        }
    }
}

#[test]
fn a_key_without_character_nor_name_is_not_a_shortcut_even_with_command() {
    assert_eq!(refusal_of(&[], Key::Unknown), ShortcutRefusal::NotAShortcut);
    assert_eq!(
        refusal_of(&[CMD_LEFT], Key::Unknown),
        ShortcutRefusal::NotAShortcut
    );
}

#[test]
fn a_refused_gesture_leaves_the_wait_open_for_the_next_one() {
    let mut capture = Capture::since(1_000);
    capture.chord(&[SHIFT_LEFT], letter('a'), 2_000);
    capture.chord(&[], named(NamedKey::Escape), 3_000);
    capture.chord(&[], f(5), 4_000);

    assert_eq!(
        capture.gestures(),
        [
            Err(ShortcutRefusal::TypesText),
            Err(ShortcutRefusal::SpecialKeyAlone),
            Ok(function(5, &[])),
        ]
    );
}
