//! La fenêtre « Accueil » réelle (AppKit), sans autorisation : une seule instance, taille et grille, aucun bouton par
//! défaut ni focus à l'ouverture, mise à jour d'une fenêtre visible seulement, boutons masqués ou renommés sur place,
//! clics postés au cas d'usage, frappes de la dictée jetées, ⌘W, focus après une mise à jour, arbre d'accessibilité.
//! Le passage au premier plan, qui fait changer l'application active du Mac, est marqué non exécuté hors du lanceur.

use crate::support::{find, french, label, pump_until, texts, value};
use crate::{Case, mac, test};
use application::ports::WelcomeDisplay;
use application::welcome_requests::{WelcomeInput, WelcomeRequests};
use domain::interface_language::InterfaceLanguage;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut};
use domain::welcome::{
    AccessibilityHistory, WelcomeButton, WelcomeView, permissions_section, welcome_view,
};
use macos::accessibility_ids::{
    WELCOME, WELCOME_ACCESSIBILITY, WELCOME_ACCESSIBILITY_BUTTON, WELCOME_CONCLUSION,
    WELCOME_MICROPHONE, WELCOME_MICROPHONE_BUTTON, WELCOME_NEW_VERSION, WELCOME_TITLE,
};
use macos::application::accessory_application;
use macos::display::AppKitWelcomeDisplay;
use macos::welcome_window::WelcomeWindow;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSApplication, NSBackingStoreType, NSBox, NSButton, NSEvent, NSEventMask,
    NSEventModifierFlags, NSEventType, NSImageView, NSRunningApplication, NSView, NSWindow,
    NSWindowStyleMask, NSWorkspace,
};
use objc2_core_graphics::{CGEvent, CGEventField};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};
use std::sync::mpsc::Receiver;

const FOREGROUND: &str =
    "mac: fait passer une autre application au premier plan sur le Mac de développement";

pub(crate) fn cases() -> Vec<Case> {
    let mut cases = window_cases();
    cases.extend(behaviour_cases());
    cases
}

fn window_cases() -> Vec<Case> {
    vec![
        test(
            "accueil::two_openings_give_one_window_of_560_by_460_named_accueil",
            two_openings_give_one_window_of_560_by_460_named_accueil,
        ),
        test(
            "accueil::no_default_button_and_no_focus_at_opening_and_reopening",
            no_default_button_and_no_focus_at_opening_and_reopening,
        ),
        test(
            "accueil::the_tab_order_is_the_microphone_button_then_the_accessibility_button",
            the_tab_order_is_the_microphone_button_then_the_accessibility_button,
        ),
        test(
            "accueil::an_update_of_a_closed_or_never_opened_welcome_shows_nothing",
            an_update_of_a_closed_or_never_opened_welcome_shows_nothing,
        ),
        test(
            "accueil::an_update_changes_only_its_row_and_the_conclusion_keeps_its_frame",
            an_update_changes_only_its_row_and_the_conclusion_keeps_its_frame,
        ),
        test(
            "accueil::with_everything_granted_no_button_is_shown",
            with_everything_granted_no_button_is_shown,
        ),
    ]
}

fn behaviour_cases() -> Vec<Case> {
    vec![
        test(
            "accueil::a_click_posts_the_button_of_the_shown_view",
            a_click_posts_the_button_of_the_shown_view,
        ),
        test(
            "accueil::the_microphone_button_changes_its_title_in_place",
            the_microphone_button_changes_its_title_in_place,
        ),
        test(
            "accueil::a_dictation_keystroke_presses_no_button",
            a_dictation_keystroke_presses_no_button,
        ),
        test(
            "accueil::command_w_closes_the_welcome",
            command_w_closes_the_welcome,
        ),
        test(
            "accueil::the_focus_follows_the_buttons_after_an_update",
            the_focus_follows_the_buttons_after_an_update,
        ),
        test(
            "accueil::every_accessible_element_has_a_name_in_reading_order",
            every_accessible_element_has_a_name_in_reading_order,
        ),
        test(
            "accueil::the_grid_is_that_of_the_interface_plan",
            the_grid_is_that_of_the_interface_plan,
        ),
        test(
            "accueil::the_title_holds_on_one_line_and_everything_fits_in_the_six_languages",
            the_title_holds_on_one_line_and_everything_fits_in_the_six_languages,
        ),
        test(
            "accueil::the_display_posts_its_calls_to_the_main_thread",
            the_display_posts_its_calls_to_the_main_thread,
        ),
        mac(
            "accueil::an_opening_brings_the_welcome_to_the_front_of_the_settings",
            FOREGROUND,
            an_opening_brings_the_welcome_to_the_front_of_the_settings,
        ),
        mac(
            "accueil::a_section_update_never_brings_the_settings_to_the_front",
            FOREGROUND,
            a_section_update_never_brings_the_settings_to_the_front,
        ),
        mac(
            "accueil::an_update_never_brings_the_welcome_to_the_front",
            FOREGROUND,
            an_update_never_brings_the_welcome_to_the_front,
        ),
    ]
}

const fn permissions(
    microphone: PermissionState,
    accessibility: AccessibilityState,
) -> Permissions {
    Permissions {
        microphone,
        accessibility,
    }
}

const NOTHING_GRANTED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted);
const MICROPHONE_ONLY: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::NotGranted);
const ACCESSIBILITY_ONLY: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
const MICROPHONE_REFUSED: Permissions =
    permissions(PermissionState::Refused, AccessibilityState::NotGranted);
const ALL_GRANTED: Permissions = permissions(PermissionState::Granted, AccessibilityState::Granted);

fn view(permissions: Permissions) -> WelcomeView {
    welcome_view(
        &permissions,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    )
}

fn new_version_view() -> WelcomeView {
    welcome_view(
        &NOTHING_GRANTED,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    )
}

/// Une fenêtre d'accueil aux textes français, et la file où arrivent ses clics.
fn window(mtm: MainThreadMarker) -> (Retained<WelcomeWindow>, Receiver<WelcomeInput>) {
    let (requests, inputs) = WelcomeRequests::channel();
    (WelcomeWindow::new(mtm, french(), requests), inputs)
}

fn element(window: &WelcomeWindow, id: &str) -> Retained<NSView> {
    window.element(id).expect(id)
}

fn button(window: &WelcomeWindow, id: &str) -> Retained<NSButton> {
    element(window, id).downcast::<NSButton>().expect(id)
}

fn visible(view: &NSView) -> bool {
    !view.isHiddenOrHasHiddenAncestor()
}

fn focused(window: &WelcomeWindow) -> Option<String> {
    let responder = window.firstResponder()?;
    let view = responder.downcast::<NSView>().ok()?;
    view.accessibilityIdentifier().map(|id| id.to_string())
}

fn focus(window: &WelcomeWindow, id: &str) {
    let target = element(window, id);
    assert!(window.makeFirstResponder(Some(&target)), "focus sur {id}");
    assert_eq!(focused(window).as_deref(), Some(id));
}

fn welcome_windows(mtm: MainThreadMarker) -> usize {
    NSApplication::sharedApplication(mtm)
        .windows()
        .iter()
        .filter(|window| {
            window
                .accessibilityIdentifier()
                .is_some_and(|id| id.to_string() == WELCOME)
        })
        .count()
}

fn presses(inputs: &Receiver<WelcomeInput>) -> Vec<WelcomeInput> {
    inputs.try_iter().collect()
}

// @spec menu.proposer.accueil-double-clic
// @spec menu.proposer.accueil-et-dictee-refusee
fn two_openings_give_one_window_of_560_by_460_named_accueil(mtm: MainThreadMarker) {
    let (requests, _inputs) = WelcomeRequests::channel();
    let display = AppKitWelcomeDisplay::new(mtm, &french(), requests);

    display.open(view(NOTHING_GRANTED));
    display.open(view(NOTHING_GRANTED));

    assert!(pump_until(|| display
        .window(mtm)
        .is_some_and(|window| window.isVisible())));
    assert_eq!(welcome_windows(mtm), 1);
    let window = display.window(mtm).expect("fenêtre créée");
    let content = window.contentRectForFrameRect(window.frame()).size;
    assert_eq!((content.width, content.height), (560.0, 460.0));
    assert_eq!(window.title().to_string(), "Accueil");
    let style = window.styleMask();
    assert!(style.contains(NSWindowStyleMask::Titled | NSWindowStyleMask::Closable));
    assert!(!style.contains(NSWindowStyleMask::Resizable));
    assert!(!style.contains(NSWindowStyleMask::Miniaturizable));
    assert!(!window.isReleasedWhenClosed());
}

// @spec accueil.guider.sans-bouton-par-defaut
fn no_default_button_and_no_focus_at_opening_and_reopening(mtm: MainThreadMarker) {
    let (window, inputs) = window(mtm);

    window.open(view(NOTHING_GRANTED));

    for id in [WELCOME_MICROPHONE_BUTTON, WELCOME_ACCESSIBILITY_BUTTON] {
        assert_eq!(button(&window, id).keyEquivalent().to_string(), "", "{id}");
    }
    assert!(window.defaultButtonCell().is_none());
    assert!(window.initialFirstResponder().is_none());
    assert_eq!(focused(&window), None);
    focus(&window, WELCOME_MICROPHONE_BUTTON);
    window.open(view(NOTHING_GRANTED));
    assert_eq!(focused(&window), None);
    // Un Retour machinal, à l'ouverture, ne demande rien.
    assert!(!window.performKeyEquivalent(&key_event(mtm, "\r", 36, NSEventModifierFlags::empty())));
    assert_eq!(presses(&inputs), []);
}

// exception: unsafe_code — lecture de la vue suivante d'AppKit (nextKeyView, non sûre dans objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "nextKeyView par objc2")]
fn the_tab_order_is_the_microphone_button_then_the_accessibility_button(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);

    window.open(view(NOTHING_GRANTED));

    let microphone = button(&window, WELCOME_MICROPHONE_BUTTON);
    let accessibility = button(&window, WELCOME_ACCESSIBILITY_BUTTON);
    // SAFETY : lecture d'une propriété d'une vue vivante, sur le fil principal.
    let next = unsafe { microphone.nextKeyView() }.expect("vue suivante du bouton du micro");
    assert!(std::ptr::eq(&*next, &**accessibility as &NSView));
}

// @spec accueil.suivre.ferme-pendant-le-suivi
// @spec accueil.conclure.ferme-par-l-utilisateur
fn an_update_of_a_closed_or_never_opened_welcome_shows_nothing(mtm: MainThreadMarker) {
    let (requests, _inputs) = WelcomeRequests::channel();
    let display = AppKitWelcomeDisplay::new(mtm, &french(), requests);
    display.show(view(ALL_GRANTED));
    assert!(!pump_until(|| display.window(mtm).is_some()));

    let (window, _inputs) = window(mtm);
    window.open(view(MICROPHONE_ONLY));
    window.performClose(None);
    assert!(!window.isVisible());
    window.show(view(ALL_GRANTED));
    assert!(!window.isVisible());
    // Rouverte, elle montre la vue de l'ouverture, pas celle reçue fermée.
    window.open(view(MICROPHONE_ONLY));
    assert!(visible(&element(&window, WELCOME_ACCESSIBILITY_BUTTON)));
    assert!(!visible(&element(&window, WELCOME_CONCLUSION)));
}

fn an_update_changes_only_its_row_and_the_conclusion_keeps_its_frame(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);
    window.open(view(NOTHING_GRANTED));
    let accessibility = element(&window, WELCOME_ACCESSIBILITY);
    let sentence = value(&accessibility);
    let accessibility_button = button(&window, WELCOME_ACCESSIBILITY_BUTTON);
    let title = accessibility_button.title().to_string();
    let conclusion = element(&window, WELCOME_CONCLUSION).frame();
    let top = element(&window, WELCOME_MICROPHONE).frame();

    window.show(view(MICROPHONE_ONLY));

    assert_eq!(
        value(&element(&window, WELCOME_MICROPHONE)),
        "Micro : accordée. Pour entendre votre voix."
    );
    assert!(!visible(&element(&window, WELCOME_MICROPHONE_BUTTON)));
    assert_eq!(value(&accessibility), sentence);
    assert_eq!(accessibility_button.title().to_string(), title);
    assert!(visible(&accessibility_button));
    assert_eq!(element(&window, WELCOME_CONCLUSION).frame(), conclusion);
    assert_eq!(
        element(&window, WELCOME_MICROPHONE).frame().origin.y,
        top.origin.y
    );
    // La ligne du micro raccourcit : la ligne de l'accessibilité remonte.
    assert!(accessibility_button.frame().origin.y > 0.0);
}

// @spec accueil.guider.sans-bouton-si-tout-accorde
fn with_everything_granted_no_button_is_shown(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);

    window.open(view(ALL_GRANTED));

    assert!(!visible(&element(&window, WELCOME_MICROPHONE_BUTTON)));
    assert!(!visible(&element(&window, WELCOME_ACCESSIBILITY_BUTTON)));
    assert!(!visible(&element(&window, WELCOME_NEW_VERSION)));
    let conclusion = element(&window, WELCOME_CONCLUSION);
    assert!(visible(&conclusion));
    assert_eq!(
        value(&conclusion),
        "Tout est prêt : tapotez ⌘ droite pour dicter."
    );
}

fn a_click_posts_the_button_of_the_shown_view(mtm: MainThreadMarker) {
    let (window, inputs) = window(mtm);
    window.open(view(NOTHING_GRANTED));

    button(&window, WELCOME_MICROPHONE_BUTTON).accessibilityPerformPress();
    button(&window, WELCOME_ACCESSIBILITY_BUTTON).accessibilityPerformPress();
    window.show(view(MICROPHONE_REFUSED));
    button(&window, WELCOME_MICROPHONE_BUTTON).accessibilityPerformPress();

    assert_eq!(
        presses(&inputs),
        [
            WelcomeInput::Press(WelcomeButton::AskMicrophone),
            WelcomeInput::Press(WelcomeButton::OpenAccessibilitySettings),
            WelcomeInput::Press(WelcomeButton::OpenMicrophoneSettings),
        ]
    );
}

// @spec accueil.guider.micro-refuse-a-la-demande
fn the_microphone_button_changes_its_title_in_place(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);
    window.open(view(NOTHING_GRANTED));
    let before = button(&window, WELCOME_MICROPHONE_BUTTON);
    assert_eq!(before.title().to_string(), "Autoriser le micro");

    window.show(view(MICROPHONE_REFUSED));

    let after = button(&window, WELCOME_MICROPHONE_BUTTON);
    assert!(std::ptr::eq(&*before, &*after));
    assert_eq!(after.title().to_string(), "Ouvrir les réglages du micro");
    assert_eq!(label(&after), "Ouvrir les réglages du micro");
    assert!(visible(&after));
    assert_eq!(
        value(&element(&window, WELCOME_MICROPHONE)),
        "Micro : non accordée. Pour entendre votre voix."
    );
}

/// Un événement clavier d'AppKit : `characters`, touche `code`, modificateurs `flags`.
fn key_event(
    mtm: MainThreadMarker,
    characters: &str,
    code: u16,
    flags: NSEventModifierFlags,
) -> Retained<NSEvent> {
    let _ = mtm;
    let characters = NSString::from_str(characters);
    NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        NSEventType::KeyDown,
        NSPoint::new(0.0, 0.0),
        flags,
        0.0,
        0,
        None,
        &characters,
        &characters,
        false,
        code,
    )
    .expect("événement clavier")
}

/// Une frappe de la touche `code` venue de Quartz, marquée `tag` comme celles de `vox-clavier`.
fn tagged_key(code: u16, tag: i64) -> Retained<NSEvent> {
    let event = CGEvent::new_keyboard_event(None, code, true).expect("événement Quartz");
    CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, tag);
    NSEvent::eventWithCGEvent(&event).expect("événement d'AppKit")
}

// @spec accueil.guider.frappe-de-la-dictee
fn a_dictation_keystroke_presses_no_button(mtm: MainThreadMarker) {
    let (window, inputs) = window(mtm);
    window.open(view(NOTHING_GRANTED));
    focus(&window, WELCOME_MICROPHONE_BUTTON);

    // Espace, Retour, « a » tapés par l'écriture de la dictée.
    for code in [49, 36, 0] {
        window.sendEvent(&tagged_key(code, SYNTHETIC_KEY_TAG));
    }

    assert_eq!(presses(&inputs), []);
    assert_eq!(focused(&window).as_deref(), Some(WELCOME_MICROPHONE_BUTTON));
    // Témoin : la même frappe d'Espace sans la marque actionne le bouton qui a le focus.
    window.sendEvent(&tagged_key(49, 0));
    assert!(pump_until(|| !presses(&inputs).is_empty()));
}

// @spec accueil.guider.cmd-w-ferme
fn command_w_closes_the_welcome(mtm: MainThreadMarker) {
    let (window, inputs) = window(mtm);
    window.open(view(NOTHING_GRANTED));

    assert!(!window.performKeyEquivalent(&key_event(mtm, "q", 12, NSEventModifierFlags::Command)));
    assert!(window.isVisible());
    assert!(window.performKeyEquivalent(&key_event(mtm, "w", 13, NSEventModifierFlags::Command)));

    assert!(!window.isVisible());
    assert_eq!(presses(&inputs), []);
}

// @spec accueil.guider.focus-apres-mise-a-jour
fn the_focus_follows_the_buttons_after_an_update(mtm: MainThreadMarker) {
    let cases = [
        (
            NOTHING_GRANTED,
            WELCOME_MICROPHONE_BUTTON,
            MICROPHONE_ONLY,
            Some(WELCOME_ACCESSIBILITY_BUTTON),
        ),
        (
            NOTHING_GRANTED,
            WELCOME_ACCESSIBILITY_BUTTON,
            ACCESSIBILITY_ONLY,
            Some(WELCOME_MICROPHONE_BUTTON),
        ),
        (
            MICROPHONE_ONLY,
            WELCOME_ACCESSIBILITY_BUTTON,
            ALL_GRANTED,
            None,
        ),
        (
            NOTHING_GRANTED,
            WELCOME_MICROPHONE_BUTTON,
            MICROPHONE_REFUSED,
            Some(WELCOME_MICROPHONE_BUTTON),
        ),
        (
            NOTHING_GRANTED,
            WELCOME_ACCESSIBILITY_BUTTON,
            MICROPHONE_ONLY,
            Some(WELCOME_ACCESSIBILITY_BUTTON),
        ),
    ];
    for (before, with_focus, after, expected) in cases {
        let (window, _inputs) = window(mtm);
        window.open(view(before));
        focus(&window, with_focus);

        window.show(view(after));

        assert_eq!(
            focused(&window).as_deref(),
            expected,
            "{with_focus} puis {after:?}"
        );
        for id in [WELCOME_MICROPHONE_BUTTON, WELCOME_ACCESSIBILITY_BUTTON] {
            if focused(&window).as_deref() == Some(id) {
                assert!(visible(&element(&window, id)), "{id} masqué avec le focus");
            }
        }
        window.close();
    }
    let (window, _inputs) = window(mtm);
    window.open(view(MICROPHONE_REFUSED));
    focus(&window, WELCOME_MICROPHONE_BUTTON);
    window.show(view(MICROPHONE_REFUSED));
    assert_eq!(focused(&window).as_deref(), Some(WELCOME_MICROPHONE_BUTTON));
}

/// Les éléments nommés visibles de la fenêtre (ceux qui portent un identifiant), dans l'ordre des vues ; les autres
/// vues visibles (pictogrammes, cadres, séparateur) doivent être cachées à l'accessibilité.
fn accessible(view: &NSView, found: &mut Vec<Retained<NSView>>) {
    for child in view.subviews().iter() {
        if child.isHiddenOrHasHiddenAncestor() {
            continue;
        }
        if child
            .accessibilityIdentifier()
            .is_some_and(|id| !id.to_string().is_empty())
        {
            found.push(child.clone());
        } else if child.clone().downcast::<NSImageView>().is_ok()
            || child.clone().downcast::<NSBox>().is_ok()
        {
            assert!(!child.isAccessibilityElement(), "décor lu : {child:?}");
            continue;
        }
        accessible(&child, found);
    }
}

fn accessible_elements(window: &WelcomeWindow) -> Vec<Retained<NSView>> {
    let mut found = Vec::new();
    accessible(&window.contentView().expect("contenu"), &mut found);
    found
}

fn name(view: &NSView) -> String {
    let named = label(view);
    if named.is_empty() { value(view) } else { named }
}

// @spec accueil.guider.lu-par-l-accessibilite
fn every_accessible_element_has_a_name_in_reading_order(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);

    window.open(new_version_view());
    let ids: Vec<String> = accessible_elements(&window)
        .iter()
        .map(|view| {
            assert!(!name(view).is_empty(), "nom vide : {view:?}");
            view.accessibilityIdentifier()
                .map(|id| id.to_string())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(
        ids,
        [
            WELCOME_TITLE,
            WELCOME_MICROPHONE,
            WELCOME_MICROPHONE_BUTTON,
            WELCOME_ACCESSIBILITY,
            WELCOME_NEW_VERSION,
            WELCOME_ACCESSIBILITY_BUTTON,
        ]
    );
    assert_eq!(
        window
            .accessibilityIdentifier()
            .map(|id| id.to_string())
            .as_deref(),
        Some(WELCOME)
    );
    assert_eq!(
        window
            .accessibilityTitle()
            .map(|t| t.to_string())
            .as_deref(),
        Some("Accueil")
    );

    window.show(view(ALL_GRANTED));
    let texts: Vec<String> = accessible_elements(&window)
        .iter()
        .map(|v| name(v))
        .collect();
    assert_eq!(
        texts,
        [
            "Bienvenue dans MALOREAN_VOX",
            "Micro : accordée. Pour entendre votre voix.",
            "Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres \
             applications.",
            "Tout est prêt : tapotez ⌘ droite pour dicter.",
        ]
    );
}

fn the_grid_is_that_of_the_interface_plan(mtm: MainThreadMarker) {
    let (window, _inputs) = window(mtm);
    window.open(new_version_view());

    for id in [WELCOME_MICROPHONE, WELCOME_ACCESSIBILITY] {
        let frame = element(&window, id).frame();
        assert_eq!((frame.origin.x, frame.size.width), (64.0, 460.0), "{id}");
    }
    // Texte de l'encadré : 460 pt moins ses marges de 8 pt, son pictogramme de 12 pt et l'écart de 4 pt.
    let notice = element(&window, WELCOME_NEW_VERSION).frame();
    assert_eq!((notice.origin.x, notice.size.width), (88.0, 428.0));
    for id in [WELCOME_MICROPHONE_BUTTON, WELCOME_ACCESSIBILITY_BUTTON] {
        let frame = element(&window, id).frame();
        assert!(frame.size.height >= 24.0, "{id} : {frame:?}");
        assert!(
            (frame.origin.x - 64.0).abs() <= 8.0,
            "{id} aligné à gauche : {frame:?}"
        );
    }
    let conclusion = element(&window, WELCOME_CONCLUSION).frame();
    assert_eq!(
        (
            conclusion.origin.x,
            conclusion.origin.y,
            conclusion.size.width,
            conclusion.size.height
        ),
        (20.0, 20.0, 520.0, 32.0)
    );
    let title = element(&window, WELCOME_TITLE).frame();
    assert_eq!((title.origin.x, title.size.width), (20.0, 520.0));
    // Tout tient dans la fenêtre, au-dessus de la conclusion.
    let lowest = element(&window, WELCOME_ACCESSIBILITY_BUTTON)
        .frame()
        .origin
        .y;
    assert!(
        lowest >= 20.0 + 32.0,
        "bouton de l'accessibilité à {lowest}"
    );
    let highest = title.origin.y + title.size.height;
    assert!(highest <= 460.0);

    window.show(view(ALL_GRANTED));
    assert_eq!(element(&window, WELCOME_CONCLUSION).frame(), conclusion);
}

fn the_title_holds_on_one_line_and_everything_fits_in_the_six_languages(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let (requests, _inputs) = WelcomeRequests::channel();
        let window = WelcomeWindow::new(mtm, texts(language), requests);
        window.open(new_version_view());
        let title = element(&window, WELCOME_TITLE);
        let frame = title.frame();
        assert_eq!(frame.size.height, 24.0, "{}", language.tag());
        assert!(title.fittingSize().width <= 520.0, "{}", language.tag());
        // Pire cas (micro jamais demandé, encadré « Nouvelle version ») : tout tient au-dessus de la conclusion.
        let lowest = element(&window, WELCOME_ACCESSIBILITY_BUTTON)
            .frame()
            .origin
            .y;
        assert!(
            lowest >= 20.0 + 32.0,
            "{} : bouton à {lowest}",
            language.tag()
        );
        window.close();
    }
}

fn the_display_posts_its_calls_to_the_main_thread(mtm: MainThreadMarker) {
    let (requests, _inputs) = WelcomeRequests::channel();
    let display = AppKitWelcomeDisplay::new(mtm, &french(), requests);
    let from_welcome = display.clone();

    let sender = std::thread::spawn(move || {
        from_welcome.open(view(MICROPHONE_ONLY));
        from_welcome.show(view(ALL_GRANTED));
    });
    assert!(sender.join().is_ok());

    let shown = || {
        display.window(mtm).is_some_and(|window| {
            window
                .element(WELCOME_CONCLUSION)
                .is_some_and(|conclusion| visible(&conclusion))
        })
    };
    assert!(pump_until(shown), "la mise à jour suit l'ouverture");
}

/// Distribue les événements d'AppKit (activation de l'application comprise, que la seule boucle ne livre pas)
/// jusqu'à ce que `done` soit vrai ; faux au bout de 5 s.
fn events_until(mtm: MainThreadMarker, done: impl Fn() -> bool) -> bool {
    events_during(mtm, 500, done)
}

/// Distribue les événements d'AppKit pendant `turns` tours de 10 ms au plus, ou jusqu'à ce que `done` soit vrai.
// exception: unsafe_code — mode de boucle par défaut d'AppKit (constante d'Apple, non sûre dans objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "constante NSDefaultRunLoopMode par objc2")]
fn events_during(mtm: MainThreadMarker, turns: usize, done: impl Fn() -> bool) -> bool {
    let application = NSApplication::sharedApplication(mtm);
    application.finishLaunching();
    for _ in 0..turns {
        if done() {
            return true;
        }
        let until = NSDate::dateWithTimeIntervalSinceNow(0.01);
        // SAFETY : lecture d'une constante d'Apple.
        let mode = unsafe { NSDefaultRunLoopMode };
        if let Some(event) = application.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&until),
            mode,
            true,
        ) {
            application.sendEvent(&event);
        }
    }
    done()
}

/// Fait passer le Finder au premier plan et attend que MALOREAN_VOX ne soit plus active.
fn another_application_in_front(mtm: MainThreadMarker) {
    let finder = NSRunningApplication::runningApplicationsWithBundleIdentifier(
        &NSString::from_str("com.apple.finder"),
    );
    let finder = finder.firstObject().expect("Finder lancé");
    // exception: deprecated — activateWithOptions, seule demande d'activation d'une autre application — revoir: 2027-03-01
    #[expect(
        deprecated,
        reason = "seule demande d'activation d'une autre application"
    )]
    let asked = finder.activateWithOptions(
        objc2_app_kit::NSApplicationActivationOptions::ActivateIgnoringOtherApps,
    );
    assert!(asked);
    let application = NSApplication::sharedApplication(mtm);
    assert!(events_until(mtm, || !application.isActive()
        && !front_is_this_application()));
}

fn front_is_this_application() -> bool {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .is_some_and(|front| {
            front.processIdentifier()
                == NSRunningApplication::currentApplication().processIdentifier()
        })
}

// @spec accueil.guider.premier-plan-a-l-ouverture
// @spec menu.proposer.accueil-deja-ouvert
// exception: unsafe_code — création d'une fenêtre ordinaire d'AppKit (init non sûr dans objc2), à la place des Réglages — revoir: 2027-03-01
#[expect(unsafe_code, reason = "init de NSWindow par objc2")]
fn an_opening_brings_the_welcome_to_the_front_of_the_settings(mtm: MainThreadMarker) {
    let application = accessory_application(mtm);
    // Une fenêtre ordinaire de l'application tient la place des Réglages.
    // SAFETY : initialisation d'une fenêtre neuve, sur le fil principal.
    let settings = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(480.0, 300.0)),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    settings.setTitle(&NSString::from_str("Réglages"));
    settings.makeKeyAndOrderFront(None);
    let (requests, _inputs) = WelcomeRequests::channel();
    let display = AppKitWelcomeDisplay::new(mtm, &french(), requests);

    for case in ["jamais ouvert", "ouvert puis fermé", "caché derrière"] {
        if case == "ouvert puis fermé" {
            display.window(mtm).expect("ouvert").performClose(None);
        }
        another_application_in_front(mtm);

        display.open(view(NOTHING_GRANTED));

        assert!(
            events_until(mtm, front_is_this_application),
            "{case} : premier plan"
        );
        let window = display.window(mtm).expect("fenêtre créée");
        assert!(
            events_until(mtm, || window.isKeyWindow()),
            "{case} : fenêtre clé"
        );
        let ordered = application.orderedWindows();
        let first = ordered.firstObject().expect("fenêtres ordonnées");
        assert!(
            std::ptr::eq(&*first, &**window as &NSWindow),
            "{case} : devant les Réglages"
        );
        assert_eq!(welcome_windows(mtm), 1, "{case}");
        assert_eq!(focused(&window), None, "{case} : aucun focus");
    }
    settings.orderOut(None);
}

// @spec reglages.montrer-les-autorisations.suivi-micro
fn a_section_update_never_brings_the_settings_to_the_front(mtm: MainThreadMarker) {
    let _application = accessory_application(mtm);
    let rig = crate::reglages_faux::Rig::new(mtm, false);
    let window = rig.open(mtm);
    let refused = permissions_section(&MICROPHONE_REFUSED, AccessibilityHistory::NeverGranted);
    window.show_permissions(&refused);
    assert!(events_until(mtm, front_is_this_application));
    another_application_in_front(mtm);

    window.show_permissions(&permissions_section(
        &ALL_GRANTED,
        AccessibilityHistory::NeverGranted,
    ));

    let sentence = || {
        find(
            &window.contentView().expect("contenu"),
            macos::accessibility_ids::SETTINGS_PERMISSION_MICROPHONE,
        )
        .is_some_and(|sentence| value(&sentence) == "Micro : accordée. Pour entendre votre voix.")
    };
    assert!(events_until(mtm, sentence));
    events_during(mtm, 50, || false);
    assert!(!front_is_this_application());
    assert!(!NSApplication::sharedApplication(mtm).isActive());
    assert!(!window.isKeyWindow());
    assert!(
        window
            .firstResponder()
            .is_none_or(|responder| { responder.downcast::<NSButton>().is_err() }),
        "aucun bouton n'a pris le focus"
    );
}

// @spec accueil.suivre.mise-a-jour-sans-premier-plan
fn an_update_never_brings_the_welcome_to_the_front(mtm: MainThreadMarker) {
    let _application = accessory_application(mtm);
    let (requests, _inputs) = WelcomeRequests::channel();
    let display = AppKitWelcomeDisplay::new(mtm, &french(), requests);
    display.open(view(MICROPHONE_ONLY));
    assert!(events_until(mtm, front_is_this_application));
    another_application_in_front(mtm);

    display.show(view(ALL_GRANTED));
    let f5 = DictationShortcut::from_stored("F5").expect("F5");
    display.show(welcome_view(
        &ALL_GRANTED,
        AccessibilityHistory::NeverGranted,
        &f5,
    ));

    let window = display.window(mtm).expect("fenêtre créée");
    let conclusion = || {
        window
            .element(WELCOME_CONCLUSION)
            .is_some_and(|c| value(&c) == "Tout est prêt : pressez F5 pour dicter.")
    };
    assert!(events_until(mtm, conclusion));
    // Une demi-seconde de plus, pour laisser à une activation éventuelle le temps d'arriver.
    events_during(mtm, 50, || false);
    assert!(!front_is_this_application());
    assert!(!NSApplication::sharedApplication(mtm).isActive());
    assert!(!window.isKeyWindow());
}
