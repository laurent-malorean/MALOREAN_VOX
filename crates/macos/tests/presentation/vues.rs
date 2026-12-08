//! Ce que montrent le panneau d'écoute, l'icône et le menu pour chaque vue décidée par le domaine.

use application::dictation_requests::{DictationInput, DictationRequests};
use domain::dictation::{IconState, Notice, PanelView, Request};
use macos::presentation::{Glyph, IconLook, MenuAction, PanelContent, notice_text};
use macos::texts::TextKey;

#[test]
fn a_hidden_panel_has_no_content() {
    assert_eq!(PanelContent::of(PanelView::Hidden), None);
}

// Appui de dictee.montrer-le-demarrage.sans-voyant (prouvé au niveau 2) : la vue du démarrage n'a pas de voyant.
#[test]
fn starting_shows_the_bars_without_the_indicator() {
    assert_eq!(
        PanelContent::of(PanelView::Starting),
        Some(PanelContent::Bars { indicator: false })
    );
}

#[test]
fn listening_shows_the_indicator_and_the_bars() {
    assert_eq!(
        PanelContent::of(PanelView::Listening),
        Some(PanelContent::Bars { indicator: true })
    );
}

#[test]
fn preparing_shows_the_progress_indicator_and_its_text_which_is_not_a_message() {
    assert_eq!(
        PanelContent::of(PanelView::Preparing),
        Some(PanelContent::Text {
            glyph: Glyph::Progress,
            text: TextKey::Preparing,
            message: false,
        })
    );
}

#[test]
fn a_notice_shows_the_warning_and_its_message() {
    for (notice, text) in [
        (Notice::PreparationFailed, TextKey::PreparationFailed),
        (Notice::DictationStopped, TextKey::DictationStopped),
        (Notice::NoMicrophone, TextKey::NoMicrophone),
        (Notice::SecureInputRefused, TextKey::SecureInputRefused),
        (Notice::WriteFailed, TextKey::WriteFailed),
        (Notice::WriteInterrupted, TextKey::WriteInterrupted),
    ] {
        assert_eq!(notice_text(notice), text);
        assert_eq!(
            PanelContent::of(PanelView::Notice(notice)),
            Some(PanelContent::Text {
                glyph: Glyph::Warning,
                text,
                message: true,
            })
        );
    }
}

#[test]
fn at_rest_the_icon_is_the_outlined_microphone_and_the_menu_starts() {
    assert_eq!(
        IconLook::of(IconState::Idle),
        IconLook {
            symbol: "mic",
            description: TextKey::IconIdle,
            menu_label: TextKey::MenuStart,
            menu_action: MenuAction::Start,
        }
    );
}

#[test]
fn while_dictating_the_icon_is_the_filled_microphone_and_the_menu_stops() {
    assert_eq!(
        IconLook::of(IconState::Dictating),
        IconLook {
            symbol: "mic.and.signal.meter.fill",
            description: TextKey::IconDictating,
            menu_label: TextKey::MenuStop,
            menu_action: MenuAction::Stop,
        }
    );
}

#[test]
fn the_menu_sends_start_or_stop_never_toggle() {
    let (requests, inputs) = DictationRequests::channel();

    MenuAction::Start.send(&requests);
    MenuAction::Stop.send(&requests);

    let received: Vec<DictationInput> = inputs.try_iter().collect();
    assert_eq!(
        received,
        [
            DictationInput::Request(Request::Start),
            DictationInput::Request(Request::Stop)
        ]
    );
}
