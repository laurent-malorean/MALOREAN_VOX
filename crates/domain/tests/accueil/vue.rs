//! Ce que montre l'accueil (`welcome_view`) et son ouverture au lancement (`opens_at_launch`) : état et bouton de
//! chaque ligne, message de nouvelle version, conclusion. Partie 1 des critères de niveau 2, décidés ici.

use crate::common::{ALL_GRANTED, MICROPHONE_ONLY, NOTHING_GRANTED, permissions, shortcut};
use domain::permission::{AccessibilityState, PermissionState};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut};
use domain::welcome::{
    AccessibilityHistory, Conclusion, NewVersionNotice, PermissionRow, RowState, WelcomeButton,
    WelcomeView, opens_at_launch, welcome_view,
};

const GRANTED: PermissionRow = PermissionRow {
    state: RowState::Granted,
    button: None,
};

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

fn first_install(permissions: domain::permission::Permissions) -> WelcomeView {
    welcome_view(
        &permissions,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    )
}

fn ready_with(chosen: &DictationShortcut) -> Conclusion {
    welcome_view(&ALL_GRANTED, AccessibilityHistory::NeverGranted, chosen).conclusion
}

// @spec accueil.montrer-au-lancement.les-deux-manquantes
// @spec accueil.guider.sans-bouton-par-defaut
#[test]
fn with_nothing_granted_both_rows_offer_their_button_and_the_conclusion_is_empty() {
    // La vue entière est écrite : elle n'a aucun autre champ, donc ni bouton par défaut ni focus.
    assert_eq!(
        first_install(NOTHING_GRANTED),
        WelcomeView {
            microphone: not_granted(WelcomeButton::AskMicrophone),
            accessibility: not_granted(WelcomeButton::OpenAccessibilitySettings),
            new_version: NewVersionNotice::Hidden,
            conclusion: Conclusion::Empty,
        }
    );
    assert!(opens_at_launch(&NOTHING_GRANTED));
}

// @spec accueil.guider.etats
// @spec accueil.guider.bouton-absent-si-accordee
#[test]
fn a_granted_microphone_has_no_button_and_a_missing_accessibility_offers_its_settings() {
    let view = first_install(MICROPHONE_ONLY);

    assert_eq!(view.microphone, GRANTED);
    assert_eq!(
        view.accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
    assert_eq!(view.conclusion, Conclusion::Empty);
}

// @spec accueil.guider.etats-inverses
#[test]
fn a_refused_microphone_offers_its_settings_and_a_granted_accessibility_has_no_button() {
    let view = first_install(permissions(
        PermissionState::Refused,
        AccessibilityState::Granted,
    ));

    assert_eq!(
        view.microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    assert_eq!(view.accessibility, GRANTED);
    assert_eq!(view.conclusion, Conclusion::Empty);
}

// @spec accueil.montrer-au-lancement.autorisation-manquante
#[test]
fn the_welcome_opens_at_launch_when_accessibility_is_missing() {
    for microphone in [
        PermissionState::NeverAsked,
        PermissionState::Refused,
        PermissionState::Granted,
    ] {
        assert!(opens_at_launch(&permissions(
            microphone,
            AccessibilityState::NotGranted
        )));
    }
}

// @spec accueil.montrer-au-lancement.micro-manquant
#[test]
fn the_welcome_opens_at_launch_when_only_the_microphone_is_missing() {
    for microphone in [PermissionState::NeverAsked, PermissionState::Refused] {
        assert!(opens_at_launch(&permissions(
            microphone,
            AccessibilityState::Granted
        )));
    }
}

// @spec accueil.montrer-au-lancement.tout-accorde
#[test]
fn the_welcome_does_not_open_at_launch_when_both_are_granted() {
    assert!(!opens_at_launch(&ALL_GRANTED));
}

// @spec accueil.nouvelle-version.message
#[test]
fn granted_before_and_accessibility_missing_shows_the_new_version_notice() {
    let view = welcome_view(
        &MICROPHONE_ONLY,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );

    assert_eq!(view.new_version, NewVersionNotice::Shown);
    assert_eq!(
        view.accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
}

// @spec accueil.nouvelle-version.premiere-installation
#[test]
fn never_granted_hides_the_new_version_notice() {
    assert_eq!(
        first_install(MICROPHONE_ONLY).new_version,
        NewVersionNotice::Hidden
    );
}

// @spec accueil.nouvelle-version.micro-aussi-manquant
#[test]
fn the_new_version_notice_comes_with_the_microphone_button_when_it_is_missing_too() {
    let view = welcome_view(
        &NOTHING_GRANTED,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );

    assert_eq!(view.new_version, NewVersionNotice::Shown);
    assert_eq!(view.microphone, not_granted(WelcomeButton::AskMicrophone));
}

// @spec accueil.nouvelle-version.accessibilite-accordee
#[test]
fn granted_before_with_accessibility_granted_hides_the_notice_and_still_opens() {
    let refused_microphone = permissions(PermissionState::Refused, AccessibilityState::Granted);

    let view = welcome_view(
        &refused_microphone,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );

    assert_eq!(view.new_version, NewVersionNotice::Hidden);
    assert!(opens_at_launch(&refused_microphone));
}

// @spec accueil.nouvelle-version.reautorisee
#[test]
fn once_accessibility_is_granted_again_the_notice_goes_and_the_row_is_granted() {
    let before = welcome_view(
        &NOTHING_GRANTED,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );
    let after = welcome_view(
        &permissions(PermissionState::NeverAsked, AccessibilityState::Granted),
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );

    assert_eq!(before.new_version, NewVersionNotice::Shown);
    assert_eq!(after.new_version, NewVersionNotice::Hidden);
    assert_eq!(after.accessibility, GRANTED);
}

// @spec accueil.conclure.pret
// @spec accueil.conclure.deja-pret
#[test]
fn with_both_granted_the_conclusion_taps_the_default_shortcut() {
    let view = first_install(ALL_GRANTED);

    assert_eq!(view.conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
    assert_eq!(view.conclusion, Conclusion::Tap(shortcut("Cmd droite")));
    assert_eq!(view.microphone, GRANTED);
    assert_eq!(view.accessibility, GRANTED);
    assert_eq!(view.new_version, NewVersionNotice::Hidden);
}

// @spec accueil.conclure.raccourci-choisi
#[test]
fn a_function_key_is_pressed() {
    assert_eq!(
        ready_with(&shortcut("F5")),
        Conclusion::Press(shortcut("F5"))
    );
}

// @spec accueil.conclure.combinaison
#[test]
fn a_combination_is_pressed() {
    assert_eq!(
        ready_with(&shortcut("Ctrl+Shift+D")),
        Conclusion::Press(shortcut("Ctrl+Shift+D"))
    );
}

// @spec accueil.conclure.touche-seule
#[test]
fn a_single_modifier_key_is_tapped() {
    assert_eq!(
        ready_with(&shortcut("Option gauche")),
        Conclusion::Tap(shortcut("Option gauche"))
    );
}

// @spec accueil.conclure.raccourci-le-plus-long
#[test]
fn the_longest_shortcut_is_pressed_whole() {
    let longest = shortcut("Ctrl+Option+Shift+Cmd+F5");

    assert_eq!(ready_with(&longest), Conclusion::Press(longest));
}

// @spec accueil.conclure.vide-tant-qu-il-manque
#[test]
fn the_conclusion_is_empty_while_a_permission_is_missing() {
    for missing in [
        NOTHING_GRANTED,
        MICROPHONE_ONLY,
        permissions(PermissionState::Refused, AccessibilityState::Granted),
        permissions(PermissionState::NeverAsked, AccessibilityState::Granted),
    ] {
        assert_eq!(
            welcome_view(
                &missing,
                AccessibilityHistory::GrantedBefore,
                &shortcut("F5")
            )
            .conclusion,
            Conclusion::Empty,
            "{missing:?}"
        );
    }
}
