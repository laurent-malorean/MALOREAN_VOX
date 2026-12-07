//! La fenêtre « Réglages » réelle (AppKit), sans autorisation : une seule fenêtre, sa taille et sa grille, le focus
//! et la boucle de tabulation, ce que postent les contrôles, les messages sous leur contrôle, la fermeture. Le cas
//! d'usage `AdjustSettings` est réel, sur de faux ports (`reglages_faux`). Attendus : doc/changes/reglages/ui-plan.md
//! et technical-plan.md, étape 10.

use crate::reglages_faux::{Rig, microphone, read};
use crate::support::{find, french, pump_until};
use crate::{Case, test};
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::{
    LaunchAtLoginNotice, LaunchAtLoginView, SettingsControl, SettingsDisplay, ShortcutControlState,
    ShortcutControlView, ShortcutNotice,
};
use application::shortcut_requests::ShortcutInput;
use application::welcome_requests::WelcomeRequests;
use domain::dictation::Request;
use domain::interface_language::InterfaceLanguage;
use domain::settings::{Beeps, DictationLanguage, LaunchAtLogin, MicrophoneChoice};
use domain::shortcut::{DEFAULT_SHORTCUT, ShortcutRefusal};
use macos::accessibility_ids;
use macos::display::{AppKitDisplay, AppKitSettingsDisplay};
use macos::settings_presentation::MessageZone;
use macos::settings_window::{
    CONTENT_HEIGHT, CONTENT_WIDTH, CONTROL_WIDTH, SettingsWindow, TRY_FIELD_HEIGHT,
};
use macos::texts::{TextKey, Texts, lengthened, lengthened_by_30_percent};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSButton, NSControlStateValueOn, NSFont, NSMenuDelegate, NSPopUpButton,
    NSTextField, NSView, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use std::thread;

pub(crate) fn cases() -> Vec<Case> {
    let mut cases = window_cases();
    cases.extend(content_cases());
    cases.extend(message_cases());
    cases
}

/// La fenêtre : unicité, taille, identifiants, focus et tabulation.
fn window_cases() -> Vec<Case> {
    vec![
        test(
            "reglages::two_openings_give_one_window_brought_to_the_front",
            two_openings_give_one_window_brought_to_the_front,
        ),
        test(
            "reglages::the_window_is_560_by_580_points_and_neither_resizable_nor_minimizable",
            the_window_is_560_by_580_points_and_neither_resizable_nor_minimizable,
        ),
        test(
            "reglages::the_controls_of_the_column_are_296_points_wide",
            the_controls_of_the_column_are_296_points_wide,
        ),
        test(
            "reglages::the_fourteen_identifiers_are_in_the_window",
            the_fourteen_identifiers_are_in_the_window,
        ),
        test(
            "reglages::nothing_has_the_focus_at_opening_nor_at_reopening",
            nothing_has_the_focus_at_opening_nor_at_reopening,
        ),
        test(
            "reglages::the_first_tab_goes_to_the_shortcut_control",
            the_first_tab_goes_to_the_shortcut_control,
        ),
        test(
            "reglages::the_try_field_is_fifth_in_the_tab_loop",
            the_try_field_is_fifth_in_the_tab_loop,
        ),
    ]
}

/// Le contenu et les choix postés.
fn content_cases() -> Vec<Case> {
    vec![
        test(
            "reglages::the_content_shows_the_settings_in_memory",
            the_content_shows_the_settings_in_memory,
        ),
        test(
            "reglages::the_languages_keep_the_order_given_by_the_use_case",
            the_languages_keep_the_order_given_by_the_use_case,
        ),
        test(
            "reglages::the_microphones_show_macos_a_separator_and_the_numbered_or_disconnected_names",
            the_microphones_show_macos_a_separator_and_the_numbered_or_disconnected_names,
        ),
        test(
            "reglages::each_control_posts_its_choice_as_it_is",
            each_control_posts_its_choice_as_it_is,
        ),
        test(
            "reglages::the_launch_at_login_box_asks_macos_and_shows_its_answer",
            the_launch_at_login_box_asks_macos_and_shows_its_answer,
        ),
        test(
            "reglages::restore_and_open_welcome_post_their_request",
            restore_and_open_welcome_post_their_request,
        ),
    ]
}

/// Les messages, la fermeture, l'affichage depuis un autre fil, la place des traductions.
fn message_cases() -> Vec<Case> {
    vec![
        test(
            "reglages::a_save_failure_shows_under_its_control_and_stays_after_another_one",
            a_save_failure_shows_under_its_control_and_stays_after_another_one,
        ),
        test(
            "reglages::a_saved_change_removes_only_its_own_message",
            a_saved_change_removes_only_its_own_message,
        ),
        test(
            "reglages::the_shortcut_and_launch_messages_show_under_their_control",
            the_shortcut_and_launch_messages_show_under_their_control,
        ),
        test(
            "reglages::closing_cancels_the_wait_empties_the_try_field_and_removes_the_messages",
            closing_cancels_the_wait_empties_the_try_field_and_removes_the_messages,
        ),
        test(
            "reglages::the_try_field_is_empty_at_each_reopening_and_never_saved",
            the_try_field_is_empty_at_each_reopening_and_never_saved,
        ),
        test(
            "reglages::calls_from_another_thread_reach_the_open_window_in_order",
            calls_from_another_thread_reach_the_open_window_in_order,
        ),
        test(
            "reglages::a_closed_window_shows_nothing",
            a_closed_window_shows_nothing,
        ),
        test(
            "reglages::opening_the_microphone_menu_reads_the_list_again",
            opening_the_microphone_menu_reads_the_list_again,
        ),
        test(
            "reglages::a_microphone_list_read_after_closing_is_not_shown",
            a_microphone_list_read_after_closing_is_not_shown,
        ),
        test(
            "reglages::the_content_read_at_opening_leaves_a_wait_in_progress",
            the_content_read_at_opening_leaves_a_wait_in_progress,
        ),
        test(
            "reglages::before_being_attached_the_settings_open_nothing",
            before_being_attached_the_settings_open_nothing,
        ),
        test(
            "reglages::the_menu_settings_opens_the_settings_window",
            the_menu_settings_opens_the_settings_window,
        ),
        test(
            "reglages::an_empty_message_zone_is_out_of_the_accessibility_tree",
            an_empty_message_zone_is_out_of_the_accessibility_tree,
        ),
        test(
            "reglages::every_settings_text_lengthened_by_30_percent_fits_in_every_language",
            every_settings_text_lengthened_by_30_percent_fits_in_every_language,
        ),
    ]
}

/// L'élément d'identifiant `id` dans la fenêtre.
pub(crate) fn element(window: &SettingsWindow, id: &str) -> Retained<NSView> {
    let content = window.contentView().expect("contenu de la fenêtre");
    let found = find(&content, id);
    assert!(found.is_some(), "élément {id} absent de la fenêtre");
    found.expect("élément trouvé")
}

fn popup(window: &SettingsWindow, id: &str) -> Retained<NSPopUpButton> {
    element(window, id)
        .downcast::<NSPopUpButton>()
        .expect("menu local")
}

fn button(window: &SettingsWindow, id: &str) -> Retained<NSButton> {
    element(window, id).downcast::<NSButton>().expect("bouton")
}

fn titles(popup: &NSPopUpButton) -> Vec<String> {
    let menu = popup.menu().expect("menu");
    (0..menu.numberOfItems())
        .filter_map(|index| menu.itemAtIndex(index))
        .map(|item| {
            if item.isSeparatorItem() {
                "—".to_owned()
            } else {
                item.title().to_string()
            }
        })
        .collect()
}

/// Le texte montré dans une zone de message ; vide si la zone est vide (cachée).
fn zone(window: &SettingsWindow, zone: MessageZone) -> String {
    let text = window.zone_text(zone);
    if text.isHidden() {
        String::new()
    } else {
        text.stringValue().to_string()
    }
}

fn first_responder_is(window: &SettingsWindow, view: &NSView) -> bool {
    window.firstResponder().is_some_and(|responder| {
        std::ptr::eq(
            std::ptr::from_ref::<objc2::runtime::AnyObject>(responder.as_ref()),
            std::ptr::from_ref::<objc2::runtime::AnyObject>(view.as_ref()),
        )
    })
}

fn first_responder_is_window(window: &SettingsWindow) -> bool {
    window.firstResponder().is_some_and(|responder| {
        std::ptr::eq(
            std::ptr::from_ref::<objc2::runtime::AnyObject>(responder.as_ref()),
            std::ptr::from_ref::<objc2::runtime::AnyObject>(window.as_ref()),
        )
    })
}

const SAVE_FAILED: &str = "Impossible d'enregistrer les réglages.";

fn two_openings_give_one_window_brought_to_the_front(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);

    let first = rig.open(mtm);
    first.orderOut(None);
    let second = rig.open(mtm);

    assert!(std::ptr::eq(&*first, &*second), "une seule fenêtre");
    assert!(second.isVisible(), "ramenée à l'écran");
    second.close();
}

fn the_window_is_560_by_580_points_and_neither_resizable_nor_minimizable(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);

    let content = window.contentView().expect("contenu").frame();
    assert_eq!(
        (content.size.width, content.size.height),
        (CONTENT_WIDTH, CONTENT_HEIGHT)
    );
    assert_eq!((CONTENT_WIDTH, CONTENT_HEIGHT), (560.0, 580.0));
    let style = window.styleMask();
    assert!(style.contains(NSWindowStyleMask::Titled | NSWindowStyleMask::Closable));
    assert!(!style.contains(NSWindowStyleMask::Resizable));
    assert!(!style.contains(NSWindowStyleMask::Miniaturizable));
    assert_eq!(window.title().to_string(), "Réglages");
    assert_eq!(
        window.accessibilityIdentifier().map(|id| id.to_string()),
        Some(accessibility_ids::SETTINGS.to_owned())
    );
    window.close();
}

fn the_controls_of_the_column_are_296_points_wide(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let content = window.contentView().expect("contenu").frame();

    for id in [
        accessibility_ids::SETTINGS_SHORTCUT,
        accessibility_ids::SETTINGS_LANGUAGE,
        accessibility_ids::SETTINGS_MICROPHONE,
        accessibility_ids::SETTINGS_TRY_DICTATION,
    ] {
        let frame = element(&window, id).frame();
        assert_eq!(frame.size.width, 296.0, "{id}");
        assert_eq!(frame.origin.x, 228.0, "{id} : arête gauche de la colonne");
        assert!(frame.origin.y >= 0.0 && frame.origin.y + frame.size.height <= content.size.height);
    }
    assert_eq!(CONTROL_WIDTH, 296.0);
    let try_field = element(&window, accessibility_ids::SETTINGS_TRY_DICTATION).frame();
    assert_eq!(try_field.size.height, TRY_FIELD_HEIGHT);
    assert_eq!(TRY_FIELD_HEIGHT, 60.0);
    window.close();
}

fn the_fourteen_identifiers_are_in_the_window(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);

    for id in accessibility_ids::ALL
        .into_iter()
        .filter(|id| id.starts_with("vox.reglages."))
    {
        let _ = element(&window, id);
    }
    window.close();
}

fn nothing_has_the_focus_at_opening_nor_at_reopening(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    assert!(
        first_responder_is_window(&window),
        "aucun focus à l'ouverture"
    );

    window.makeFirstResponder(Some(window.try_field()));
    window.close();
    let window = rig.open(mtm);

    assert!(
        first_responder_is_window(&window),
        "aucun focus à la réouverture"
    );
    window.close();
}

fn the_first_tab_goes_to_the_shortcut_control(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);

    window.selectNextKeyView(None);

    assert!(first_responder_is(&window, window.shortcut_control()));
    window.close();
}

fn the_try_field_is_fifth_in_the_tab_loop(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let order = window.tab_order();
    let ids: Vec<String> = order
        .iter()
        .map(|view| {
            view.accessibilityIdentifier()
                .map(|id| id.to_string())
                .unwrap_or_default()
        })
        .collect();

    assert_eq!(
        ids,
        [
            accessibility_ids::SETTINGS_SHORTCUT,
            accessibility_ids::SETTINGS_RESTORE_SHORTCUT,
            accessibility_ids::SETTINGS_LANGUAGE,
            accessibility_ids::SETTINGS_MICROPHONE,
            accessibility_ids::SETTINGS_TRY_DICTATION,
            accessibility_ids::SETTINGS_BEEPS,
            accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN,
            accessibility_ids::SETTINGS_OPEN_WELCOME,
        ]
    );
    for (view, next) in order.iter().zip(order.iter().cycle().skip(1)) {
        let following = next_key_view(view).expect("vue suivante");
        assert!(
            std::ptr::eq(&*following, &**next),
            "boucle de tabulation : après {:?}, {:?}",
            view.accessibilityIdentifier(),
            following.class()
        );
    }
    window.close();
}

fn the_content_shows_the_settings_in_memory(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    rig.settings.set_beeps(Beeps::On);
    let window = rig.open(mtm);

    assert_eq!(window.shortcut_control().text(), "⌘ droite");
    let beeps = button(&window, accessibility_ids::SETTINGS_BEEPS);
    assert_eq!(beeps.state(), NSControlStateValueOn);
    assert_eq!(
        beeps.title().to_string(),
        "Bips au début et à la fin de la dictée"
    );
    let launch = button(&window, accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN);
    assert_ne!(launch.state(), NSControlStateValueOn);
    assert_eq!(
        launch.title().to_string(),
        "Lancer à l'ouverture de session"
    );
    let languages = popup(&window, accessibility_ids::SETTINGS_LANGUAGE);
    assert!(
        pump_until(|| titles(&languages).len() == 3),
        "langues lues à l'ouverture"
    );
    assert_eq!(
        languages
            .titleOfSelectedItem()
            .map(|title| title.to_string()),
        Some("Français (France)".to_owned())
    );
    window.close();
}

fn the_languages_keep_the_order_given_by_the_use_case(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let languages = popup(&window, accessibility_ids::SETTINGS_LANGUAGE);

    assert!(pump_until(|| titles(&languages).len() == 3));

    // Tri fait par le cas d'usage (alphabétique), jamais refait par la fenêtre.
    let view = rig.settings.settings_view();
    let given: Vec<String> = view
        .languages
        .iter()
        .map(|known| known.name.clone())
        .collect();
    assert_eq!(titles(&languages), given);
    assert_eq!(
        given,
        [
            "Deutsch (Deutschland)",
            "English (United States)",
            "Français (France)"
        ]
    );
    window.close();
}

fn the_microphones_show_macos_a_separator_and_the_numbered_or_disconnected_names(
    mtm: MainThreadMarker,
) {
    let rig = Rig::new(mtm, false);
    *rig.microphones.lock().expect("verrou") = vec![
        microphone("micro-usb-1", "Micro USB"),
        microphone("micro-usb-2", "Micro USB"),
    ];
    rig.settings
        .choose_microphone(MicrophoneChoice::Chosen(microphone(
            "casque-bt-1",
            "Casque Bluetooth",
        )));
    let window = rig.open(mtm);
    let microphones = popup(&window, accessibility_ids::SETTINGS_MICROPHONE);

    let expected = [
        "Micro de macOS",
        "—",
        "Micro USB",
        "Micro USB (2)",
        "Casque Bluetooth (débranché)",
    ];
    assert!(
        pump_until(|| titles(&microphones) == expected),
        "{:?}",
        titles(&microphones)
    );
    assert_eq!(
        microphones
            .titleOfSelectedItem()
            .map(|title| title.to_string()),
        Some("Casque Bluetooth (débranché)".to_owned())
    );
    assert_eq!(
        microphones.toolTip().map(|tip| tip.to_string()),
        Some("Casque Bluetooth (débranché)".to_owned())
    );
    window.close();
}

fn each_control_posts_its_choice_as_it_is(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let languages = popup(&window, accessibility_ids::SETTINGS_LANGUAGE);
    let microphones = popup(&window, accessibility_ids::SETTINGS_MICROPHONE);
    assert!(pump_until(
        || titles(&languages).len() == 3 && titles(&microphones).len() == 3
    ));

    click(&button(&window, accessibility_ids::SETTINGS_BEEPS));
    languages.selectItemAtIndex(0);
    choose(&languages);
    microphones.selectItemAtIndex(2);
    choose(&microphones);

    let settings = rig.settings.current();
    assert_eq!(settings.beeps, Beeps::On);
    assert_eq!(
        settings.dictation_language,
        Some(DictationLanguage("de-DE".to_owned()))
    );
    assert_eq!(
        settings.microphone,
        MicrophoneChoice::Chosen(microphone("micro-usb-1", "Micro USB"))
    );
    assert_eq!(
        read(&rig.written).len(),
        3,
        "trois changements, trois enregistrements"
    );
    window.close();
}

/// Envoie l'action d'un menu local, comme le choix d'un élément.
// exception: unsafe_code — envoi de l'action d'un contrôle d'AppKit (méthode non sûre générée par objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "action d'un contrôle d'AppKit")]
fn choose(popup: &NSPopUpButton) {
    // SAFETY : l'action et la cible sont celles posées par la fenêtre, qui vit pendant l'appel.
    let sent = unsafe { popup.sendAction_to(popup.action(), popup.target().as_deref()) };
    assert!(sent, "action du menu local envoyée");
}

/// Un clic sur un bouton ou une case, comme celui de l'utilisateur.
// exception: unsafe_code — clic simulé d'AppKit (performClick:, méthode non sûre générée par objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "clic simulé d'AppKit")]
fn click(button: &NSButton) {
    // SAFETY : le bouton appartient à la fenêtre ouverte ; son action est celle posée par la fenêtre.
    unsafe { button.performClick(None) };
}

fn the_launch_at_login_box_asks_macos_and_shows_its_answer(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let launch = button(&window, accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN);

    click(&launch);

    assert!(pump_until(|| read(&rig.login_calls) == ["register"]));
    assert!(pump_until(|| launch.state() == NSControlStateValueOn));
    assert_eq!(zone(&window, MessageZone::LaunchAtLogin), "");
    window.close();
}

fn restore_and_open_welcome_post_their_request(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    rig.shortcut_inputs();

    click(&button(
        &window,
        accessibility_ids::SETTINGS_RESTORE_SHORTCUT,
    ));
    click(&button(&window, accessibility_ids::SETTINGS_OPEN_WELCOME));

    {
        let received = rig.shortcut_inputs();
        assert!(
            matches!(received.as_slice(), [ShortcutInput::RestoreDefault]),
            "{received:?}"
        );
    }
    let received: Vec<DictationInput> = rig.dictation.try_iter().collect();
    assert_eq!(received, [DictationInput::Request(Request::OpenWelcome)]);
    let open_welcome = element(&window, accessibility_ids::SETTINGS_OPEN_WELCOME);
    assert_eq!(
        open_welcome
            .accessibilityHelp()
            .map(|help| help.to_string()),
        Some("Autorisations micro et accessibilité".to_owned())
    );
    window.close();
}

fn a_save_failure_shows_under_its_control_and_stays_after_another_one(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, true);
    let window = rig.open(mtm);
    let languages = popup(&window, accessibility_ids::SETTINGS_LANGUAGE);
    assert!(pump_until(|| titles(&languages).len() == 3));

    languages.selectItemAtIndex(1);
    choose(&languages);
    assert!(pump_until(
        || zone(&window, MessageZone::Language) == SAVE_FAILED
    ));
    click(&button(&window, accessibility_ids::SETTINGS_BEEPS));
    assert!(pump_until(
        || zone(&window, MessageZone::Beeps) == SAVE_FAILED
    ));

    assert_eq!(
        zone(&window, MessageZone::Language),
        SAVE_FAILED,
        "le premier message reste"
    );
    assert_eq!(zone(&window, MessageZone::Microphone), "");
    assert_eq!(zone(&window, MessageZone::Shortcut), "");
    assert_eq!(
        rig.settings.current().beeps,
        Beeps::On,
        "appliqué même non enregistré"
    );
    window.close();
}

fn a_saved_change_removes_only_its_own_message(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window.show_save_failed(SettingsControl::Language);
    window.show_save_failed(SettingsControl::Microphone);

    window.show_saved(SettingsControl::Language);

    assert_eq!(zone(&window, MessageZone::Language), "");
    assert_eq!(zone(&window, MessageZone::Microphone), SAVE_FAILED);
    let text = window.zone_text(MessageZone::Microphone);
    assert_eq!(
        text.accessibilityIdentifier().map(|id| id.to_string()),
        Some(accessibility_ids::SETTINGS_MICROPHONE_MESSAGE.to_owned())
    );
    assert_eq!(
        text.accessibilityLabel().map(|label| label.to_string()),
        Some(SAVE_FAILED.to_owned())
    );
    window.close();
}

fn the_shortcut_and_launch_messages_show_under_their_control(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);

    window.show_shortcut_control(&ShortcutControlView {
        shortcut: DEFAULT_SHORTCUT,
        state: ShortcutControlState::Waiting,
        notice: Some(ShortcutNotice::Refused(ShortcutRefusal::TypesText)),
    });
    window.show_launch_at_login(&LaunchAtLoginView {
        state: LaunchAtLogin::Off,
        notice: Some(LaunchAtLoginNotice::EnableFailed),
    });

    assert_eq!(
        zone(&window, MessageZone::Shortcut),
        "Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃."
    );
    assert_eq!(window.shortcut_control().text(), "Pressez un raccourci…");
    assert_eq!(
        zone(&window, MessageZone::LaunchAtLogin),
        "Impossible d'activer le lancement à l'ouverture de session."
    );
    window.show_launch_at_login(&LaunchAtLoginView {
        state: LaunchAtLogin::On,
        notice: None,
    });
    assert_eq!(zone(&window, MessageZone::LaunchAtLogin), "");
    window.close();
}

fn closing_cancels_the_wait_empties_the_try_field_and_removes_the_messages(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window.show_shortcut_control(&ShortcutControlView {
        shortcut: DEFAULT_SHORTCUT,
        state: ShortcutControlState::Waiting,
        notice: Some(ShortcutNotice::Refused(ShortcutRefusal::NotAShortcut)),
    });
    window.show_save_failed(SettingsControl::Beeps);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour."));
    rig.shortcut_inputs();

    window.close();

    assert!(!window.isVisible());
    {
        let received = rig.shortcut_inputs();
        assert!(
            matches!(received.as_slice(), [ShortcutInput::CancelCapture]),
            "{received:?}"
        );
    }
    assert_eq!(window.try_field().stringValue().to_string(), "");
    for message in MessageZone::ALL {
        assert_eq!(zone(&window, message), "", "{message:?}");
    }
    assert!(!window.shortcut_control().is_waiting());
}

// @spec reglages.recevoir-la-dictee.essai-jamais-enregistre
fn the_try_field_is_empty_at_each_reopening_and_never_saved(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour."));

    window.close();
    let window = rig.open(mtm);
    assert_eq!(window.try_field().stringValue().to_string(), "");
    window
        .try_field()
        .setStringValue(&NSString::from_str("Bonjour."));
    window.close();
    let window = rig.open(mtm);

    assert_eq!(window.try_field().stringValue().to_string(), "");
    assert!(read(&rig.written).is_empty(), "rien n'est enregistré");
    window.close();
}

fn calls_from_another_thread_reach_the_open_window_in_order(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let display = rig.display.clone();

    let sender = thread::spawn(move || {
        display.show_save_failed(SettingsControl::Microphone);
        display.show_saved(SettingsControl::Microphone);
        display.show_save_failed(SettingsControl::Microphone);
    });
    assert!(sender.join().is_ok());

    assert!(pump_until(
        || zone(&window, MessageZone::Microphone) == SAVE_FAILED
    ));
    window.close();
}

fn a_closed_window_shows_nothing(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window.close();

    rig.display.show_save_failed(SettingsControl::Language);
    assert!(pump_until(|| true));

    assert_eq!(zone(&window, MessageZone::Language), "");
    assert!(!window.isVisible());
}

fn opening_the_microphone_menu_reads_the_list_again(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let microphones = popup(&window, accessibility_ids::SETTINGS_MICROPHONE);
    assert!(pump_until(|| titles(&microphones).len() == 3));
    rig.microphones
        .lock()
        .expect("verrou")
        .push(microphone("micro-lea", "Micro de Léa 🎙"));

    let menu = microphones.menu().expect("menu");
    let delegate = menu.delegate().expect("délégué du menu");
    delegate.menuWillOpen(&menu);

    assert!(
        pump_until(|| titles(&microphones).len() == 4),
        "{:?}",
        titles(&microphones)
    );
    assert_eq!(titles(&microphones)[3], "Micro de Léa 🎙");
    window.close();
}

fn the_menu_settings_opens_the_settings_window(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let (requests, _inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(
        mtm,
        &french(),
        requests,
        rig.display.clone(),
        WelcomeRequests::channel().0,
    );

    application::ports::DictationDisplay::open_settings(&display);

    assert!(pump_until(|| rig
        .display
        .window(mtm)
        .is_some_and(|window| window.isVisible())));
    if let Some(window) = rig.display.window(mtm) {
        window.close();
    }
}

/// La vue qui suit `view` dans la boucle de tabulation.
// exception: unsafe_code — lecture de nextKeyView (méthode non sûre générée par objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "lecture d'AppKit")]
fn next_key_view(view: &NSView) -> Option<Retained<NSView>> {
    // SAFETY : la vue appartient à la fenêtre ouverte.
    unsafe { view.nextKeyView() }
}

fn an_empty_message_zone_is_out_of_the_accessibility_tree(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);

    for message in MessageZone::ALL {
        let text = window.zone_text(message);
        assert!(text.isHidden(), "{message:?} vide et cachée");
        assert!(text.accessibilityLabel().is_none(), "{message:?} sans nom");
    }
    window.show_save_failed(SettingsControl::Shortcut);
    assert!(!window.zone_text(MessageZone::Shortcut).isHidden());
    window.close();
}

/// Les messages de chaque zone.
const ZONE_MESSAGES: [(MessageZone, &[TextKey]); 5] = [
    (
        MessageZone::Shortcut,
        &[
            TextKey::ShortcutTypesText,
            TextKey::ShortcutSpecialKeyAlone,
            TextKey::ShortcutNotAShortcut,
            TextKey::ShortcutTakenByMacos,
            TextKey::SaveFailed,
        ],
    ),
    (MessageZone::Language, &[TextKey::SaveFailed]),
    (MessageZone::Microphone, &[TextKey::SaveFailed]),
    (MessageZone::Beeps, &[TextKey::SaveFailed]),
    (
        MessageZone::LaunchAtLogin,
        &[
            TextKey::EnableLaunchAtLoginFailed,
            TextKey::DisableLaunchAtLoginFailed,
        ],
    ),
];

/// `text` allongé de 30 %.
fn long(text: &str) -> String {
    lengthened(text, lengthened_by_30_percent(text.chars().count()))
}

/// La taille d'un texte de `size` pt sur une ligne.
fn one_line(mtm: MainThreadMarker, text: &str, size: f64) -> f64 {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(size)));
    label.intrinsicContentSize().width
}

/// La hauteur que demande `field` pour montrer `text` dans sa largeur.
fn needed_height(field: &NSTextField, text: &str) -> f64 {
    field.setStringValue(&NSString::from_str(text));
    let width = field.frame().size.width;
    field
        .cell()
        .expect("cellule du texte")
        .cellSizeForBounds(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(width, 1000.0),
        ))
        .height
}

fn every_settings_text_lengthened_by_30_percent_fits_in_every_language(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let texts = crate::support::texts(language);
        let tag = language.tag();
        let rig = Rig::with_texts(mtm, texts.clone(), false);
        let window = rig.open(mtm);
        for (message, keys) in ZONE_MESSAGES {
            let field = window.zone_text(message);
            for key in keys {
                let needed = needed_height(field, &long(texts.get(*key)));
                assert!(
                    needed <= field.frame().size.height,
                    "{key:?} sous {message:?} en {tag} : {needed} pt"
                );
            }
        }
        assert_fits_in_a_line(mtm, &texts, tag);
        window.close();
    }
}

/// Les libellés, l'attente, les cases et les boutons, allongés de 30 %, tiennent dans leur largeur.
fn assert_fits_in_a_line(mtm: MainThreadMarker, texts: &Texts, tag: &str) {
    for key in [
        TextKey::SettingsShortcut,
        TextKey::SettingsLanguage,
        TextKey::SettingsMicrophone,
        TextKey::SettingsTryDictation,
    ] {
        let width = one_line(mtm, &long(texts.get(key)), 13.0);
        assert!(width <= 180.0, "{key:?} en {tag} : {width} pt");
    }
    let waiting = one_line(
        mtm,
        &long(texts.get(TextKey::SettingsShortcutWaiting)),
        13.0,
    );
    assert!(waiting <= 296.0 - 16.0, "attente en {tag} : {waiting} pt");
    for key in [TextKey::SettingsBeeps, TextKey::SettingsLaunchAtLogin] {
        let width = one_line(mtm, &long(texts.get(key)), 13.0) + 22.0;
        assert!(width <= 488.0, "{key:?} en {tag} : {width} pt");
    }
    let restore = one_line(
        mtm,
        &long(texts.get(TextKey::SettingsRestoreShortcut)),
        13.0,
    ) + 20.0;
    assert!(restore <= 488.0, "« Rétablir » en {tag} : {restore} pt");
    let button = one_line(mtm, &long(texts.get(TextKey::SettingsOpenWelcome)), 13.0) + 20.0;
    let help = one_line(
        mtm,
        &long(texts.get(TextKey::SettingsOpenWelcomeHelp)),
        11.0,
    );
    assert!(
        help <= 2.0 * (488.0 - button - 12.0),
        "aide de l'accueil en {tag} : {help} pt"
    );
}

fn a_microphone_list_read_after_closing_is_not_shown(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    let microphones = popup(&window, accessibility_ids::SETTINGS_MICROPHONE);
    assert!(pump_until(|| titles(&microphones).len() == 3));
    rig.microphones
        .lock()
        .expect("verrou")
        .push(microphone("micro-lea", "Micro de Léa 🎙"));
    let menu = microphones.menu().expect("menu");

    menu.delegate()
        .expect("délégué du menu")
        .menuWillOpen(&menu);
    window.close();

    assert!(
        !pump_until(|| titles(&microphones).len() == 4),
        "liste arrivée après la fermeture, pas montrée"
    );
}

fn the_content_read_at_opening_leaves_a_wait_in_progress(mtm: MainThreadMarker) {
    let rig = Rig::new(mtm, false);
    let window = rig.open(mtm);
    window.show_shortcut_control(&ShortcutControlView {
        shortcut: DEFAULT_SHORTCUT,
        state: ShortcutControlState::Waiting,
        notice: None,
    });

    window.show_settings(&rig.settings.settings_view());

    assert!(
        window.shortcut_control().is_waiting(),
        "l'attente vient du cas d'usage du raccourci"
    );
    assert_eq!(window.shortcut_control().text(), "Pressez un raccourci…");
    window.close();
}

fn before_being_attached_the_settings_open_nothing(mtm: MainThreadMarker) {
    let display = AppKitSettingsDisplay::new(mtm);

    display.open(mtm);
    display.show_save_failed(SettingsControl::Beeps);

    assert!(pump_until(|| true));
    assert!(
        display.window(mtm).is_none(),
        "aucune fenêtre sans ce qu'il faut pour la créer"
    );
}
