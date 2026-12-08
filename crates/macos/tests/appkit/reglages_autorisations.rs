//! La section « Autorisations » de la fenêtre « Réglages » réelle (AppKit) et sa mise en page : cadres mesurés, textes
//! lus par l'accessibilité, boucle de tabulation, focus après une mise à jour, frappes de la dictée, annonces. Le cas
//! d'usage `AdjustSettings` est réel, sur de faux ports (`reglages_faux`) ; la section est donnée à la fenêtre comme
//! le fait l'affichage des Réglages. Attendus : doc/changes/reglages-autorisations/ui-plan.md et spec-extract.md.
//! Les essais qui demandent un réglage du Mac (« Navigation au clavier ») ou le premier plan sont marqués non exécutés
//! hors du lanceur.

use crate::reglages::element;
use crate::reglages_faux::Rig;
use crate::support::{find, label, pump_turns, texts, value};
use crate::{Case, mac, test};
use application::welcome_requests::WelcomeInput;
use domain::interface_language::InterfaceLanguage;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::welcome::{
    AccessibilityHistory, PermissionsSection, WelcomeButton, permissions_section,
};
use macos::accessibility_ids as ids;
use macos::permission_presentation::ButtonRow;
use macos::settings_presentation::MessageZone;
use macos::settings_window::{CONTENT_HEIGHT, CONTENT_WIDTH, SettingsWindow};
use macos::texts::{TextKey, lengthened, lengthened_by_30_percent};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua,
    NSAppearanceNameDarkAqua, NSAttributedStringNSStringDrawing, NSBezelStyle, NSBox, NSButton,
    NSColor, NSEvent, NSEventModifierFlags, NSEventType, NSImageView, NSTextField, NSTextView,
    NSView,
};
use objc2_core_graphics::{CGEvent, CGEventField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const KEYBOARD: &str =
    "mac: demande de basculer le réglage « Navigation au clavier » du Mac de développement";

pub(crate) fn cases() -> Vec<Case> {
    let mut cases = layout_cases();
    cases.extend(accessibility_cases());
    cases.extend(behaviour_cases());
    cases
}

fn layout_cases() -> Vec<Case> {
    vec![
        test(
            "autorisations::the_content_is_560_by_580_in_every_state_and_language",
            the_content_is_560_by_580_in_every_state_and_language,
        ),
        test(
            "autorisations::the_message_zones_at_rest_are_488_wide_and_16_or_30_high",
            the_message_zones_at_rest_are_488_wide_and_16_or_30_high,
        ),
        test(
            "autorisations::every_message_holds_on_its_lines_in_the_six_languages",
            every_message_holds_on_its_lines_in_the_six_languages,
        ),
        test(
            "autorisations::a_message_moves_nothing",
            a_message_moves_nothing,
        ),
        test(
            "autorisations::the_gaps_are_22_inside_a_group_and_16_between_groups",
            the_gaps_are_22_inside_a_group_and_16_between_groups,
        ),
        test(
            "autorisations::the_restore_button_is_22_below_the_shortcut_and_right_aligned",
            the_restore_button_is_22_below_the_shortcut_and_right_aligned,
        ),
        test(
            "autorisations::the_grid_and_the_group_order_are_unchanged",
            the_grid_and_the_group_order_are_unchanged,
        ),
        test(
            "autorisations::the_section_measures_520_by_117_with_two_rows_of_40",
            the_section_measures_520_by_117_with_two_rows_of_40,
        ),
        test(
            "autorisations::the_names_states_and_buttons_hold_in_the_six_languages_lengthened",
            the_names_states_and_buttons_hold_in_the_six_languages_lengthened,
        ),
        test(
            "autorisations::a_state_change_moves_nothing_outside_the_two_rows",
            a_state_change_moves_nothing_outside_the_two_rows,
        ),
        test(
            "autorisations::the_section_uses_the_system_tokens_in_both_appearances",
            the_section_uses_the_system_tokens_in_both_appearances,
        ),
    ]
}

fn accessibility_cases() -> Vec<Case> {
    vec![
        test(
            "autorisations::the_sentences_are_the_elements_read_and_the_decor_is_hidden",
            the_sentences_are_the_elements_read_and_the_decor_is_hidden,
        ),
        test(
            "autorisations::the_button_names_are_their_titles_and_unique_in_the_window",
            the_button_names_are_their_titles_and_unique_in_the_window,
        ),
        test(
            "autorisations::the_tab_order_ends_with_the_visible_buttons_of_the_section",
            the_tab_order_ends_with_the_visible_buttons_of_the_section,
        ),
        test(
            "autorisations::a_removed_button_leaves_the_tree_and_the_tab_loop",
            a_removed_button_leaves_the_tree_and_the_tab_loop,
        ),
    ]
}

fn behaviour_cases() -> Vec<Case> {
    vec![
        test(
            "autorisations::no_button_of_the_section_is_default_or_focused_at_opening",
            no_button_of_the_section_is_default_or_focused_at_opening,
        ),
        test(
            "autorisations::the_focus_follows_the_buttons_after_an_update",
            the_focus_follows_the_buttons_after_an_update,
        ),
        test(
            "autorisations::a_click_posts_the_button_of_the_shown_section_to_the_welcome",
            a_click_posts_the_button_of_the_shown_section_to_the_welcome,
        ),
        test(
            "autorisations::a_dictation_keystroke_presses_no_button_of_the_section",
            a_dictation_keystroke_presses_no_button_of_the_section,
        ),
        test(
            "autorisations::the_new_version_message_survives_a_reopening",
            the_new_version_message_survives_a_reopening,
        ),
        test(
            "autorisations::a_closed_window_shows_the_last_section_at_its_reopening",
            a_closed_window_shows_the_last_section_at_its_reopening,
        ),
        mac(
            "autorisations::tab_reaches_each_button_then_space_presses_it",
            KEYBOARD,
            tab_reaches_each_button_then_space_presses_it,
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

fn section(permissions: Permissions) -> PermissionsSection {
    permissions_section(&permissions, AccessibilityHistory::NeverGranted)
}

fn nothing() -> PermissionsSection {
    section(permissions(
        PermissionState::NeverAsked,
        AccessibilityState::NotGranted,
    ))
}

/// La vue la plus chargée : micro jamais demandé, accessibilité non accordée, message de nouvelle version.
fn loaded() -> PermissionsSection {
    permissions_section(
        &permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted),
        AccessibilityHistory::GrantedBefore,
    )
}

fn microphone_only() -> PermissionsSection {
    section(permissions(
        PermissionState::Granted,
        AccessibilityState::NotGranted,
    ))
}

fn accessibility_only() -> PermissionsSection {
    section(permissions(
        PermissionState::NeverAsked,
        AccessibilityState::Granted,
    ))
}

fn refused_only() -> PermissionsSection {
    section(permissions(
        PermissionState::Refused,
        AccessibilityState::Granted,
    ))
}

fn granted() -> PermissionsSection {
    section(permissions(
        PermissionState::Granted,
        AccessibilityState::Granted,
    ))
}

/// Les états de la fenêtre mesurée : tout accordé, le plus chargé, micro refusé seul.
fn states() -> [PermissionsSection; 3] {
    [granted(), loaded(), refused_only()]
}

/// Le haut d'un cadre, depuis le haut du contenu (AppKit compte depuis le bas).
fn top(frame: NSRect) -> f64 {
    CONTENT_HEIGHT - frame.origin.y - frame.size.height
}

fn bottom(frame: NSRect) -> f64 {
    top(frame) + frame.size.height
}

fn right(frame: NSRect) -> f64 {
    frame.origin.x + frame.size.width
}

fn window_with(
    mtm: MainThreadMarker,
    language: InterfaceLanguage,
) -> (Rig, Retained<SettingsWindow>) {
    let rig = Rig::with_texts(mtm, texts(language), false);
    let window = rig.open(mtm);
    (rig, window)
}

fn opened(mtm: MainThreadMarker) -> (Rig, Retained<SettingsWindow>) {
    window_with(mtm, InterfaceLanguage::French)
}

fn content(window: &SettingsWindow) -> Retained<NSView> {
    window.contentView().expect("contenu de la fenêtre")
}

/// Les groupes arrondis, de haut en bas.
fn groups(window: &SettingsWindow) -> Vec<NSRect> {
    content(window)
        .subviews()
        .iter()
        .filter(|view| {
            view.clone()
                .downcast::<NSBox>()
                .is_ok_and(|b| b.cornerRadius() > 0.0)
        })
        .map(|view| view.frame())
        .collect()
}

fn button(window: &SettingsWindow, id: &str) -> Retained<NSButton> {
    element(window, id).downcast::<NSButton>().expect(id)
}

fn visible(view: &NSView) -> bool {
    !view.isHiddenOrHasHiddenAncestor()
}

fn focused(window: &SettingsWindow) -> Option<String> {
    let responder = window.firstResponder()?;
    let view = responder.downcast::<NSView>().ok()?;
    view.accessibilityIdentifier().map(|id| id.to_string())
}

fn focus(window: &SettingsWindow, id: &str) {
    let target = element(window, id);
    assert!(window.makeFirstResponder(Some(&target)), "focus sur {id}");
    assert_eq!(focused(window).as_deref(), Some(id));
}

/// Les demandes de l'accueil postées par les boutons : celles du clic, sans l'ouverture des Réglages.
fn presses(rig: &Rig) -> Vec<WelcomeInput> {
    rig.welcome
        .try_iter()
        .filter(|input| matches!(input, WelcomeInput::Press(_)))
        .collect()
}

/// Les cadres de tous les éléments de la fenêtre, dans l'ordre des vues, et le cadre de la fenêtre.
fn frames(window: &SettingsWindow) -> Vec<NSRect> {
    fn walk(view: &NSView, found: &mut Vec<NSRect>) {
        for child in view.subviews().iter() {
            found.push(child.frame());
            walk(&child, found);
        }
    }
    let mut found = vec![window.frame()];
    walk(&content(window), &mut found);
    found
}

fn long(text: &str) -> String {
    lengthened(text, lengthened_by_30_percent(text.chars().count()))
}

/// La largeur d'un texte sur une ligne.
fn one_line(text: &NSTextField) -> f64 {
    text.attributedStringValue().size().width
}

// @spec reglages.mettre-en-page.taille-de-la-fenetre
fn the_content_is_560_by_580_in_every_state_and_language(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        for lengthened_texts in [false, true] {
            let (_rig, window) = window_with(mtm, language);
            for state in states() {
                if lengthened_texts {
                    for row in ButtonRow::ALL {
                        let (_, name, state_label, _) = window.permission_views(row);
                        name.setStringValue(&NSString::from_str(&long(
                            &name.stringValue().to_string(),
                        )));
                        state_label.setStringValue(&NSString::from_str(&long(
                            &state_label.stringValue().to_string(),
                        )));
                    }
                }
                window.show_permissions(&state);
                let size = content(&window).frame().size;
                assert_eq!(
                    (size.width, size.height),
                    (CONTENT_WIDTH, CONTENT_HEIGHT),
                    "{} {state:?}",
                    language.tag()
                );
                assert_eq!((CONTENT_WIDTH, CONTENT_HEIGHT), (560.0, 580.0));
                let whole = window.frame().size;
                assert!(
                    whole.height <= 616.0 && whole.width == CONTENT_WIDTH,
                    "contenu et barre de titre : {} pt",
                    whole.height
                );
            }
            window.close();
        }
    }
}

// @spec reglages.mettre-en-page.zones-de-message-au-repos
fn the_message_zones_at_rest_are_488_wide_and_16_or_30_high(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let (_rig, window) = window_with(mtm, language);
        let groups = groups(&window);
        let inner_left = groups[0].origin.x + 16.0;
        for zone in MessageZone::ALL {
            let text = window.zone_text(zone).frame();
            // Le pictogramme (12 pt) et son écart (4 pt) précèdent le texte : la zone commence au bord du contenu.
            let width = right(text) - (text.origin.x - 16.0);
            assert_eq!(width, 488.0, "{zone:?} en {}", language.tag());
            assert_eq!(
                text.origin.x - 16.0,
                inner_left,
                "{zone:?} : bord du groupe"
            );
            let expected = match zone {
                MessageZone::LaunchAtLogin | MessageZone::Accessibility => 30.0,
                _ => 16.0,
            };
            assert_eq!(text.size.height, expected, "{zone:?}");
        }
        window.close();
    }
}

/// Les messages de chaque zone : une ligne sous les quatre contrôles, deux au plus sous les deux autres.
const MESSAGES: [(MessageZone, &[TextKey], f64); 6] = [
    (
        MessageZone::Shortcut,
        &[
            TextKey::ShortcutTypesText,
            TextKey::ShortcutSpecialKeyAlone,
            TextKey::ShortcutNotAShortcut,
            TextKey::ShortcutTakenByMacos,
            TextKey::SaveFailed,
        ],
        472.0,
    ),
    (MessageZone::Language, &[TextKey::SaveFailed], 472.0),
    (MessageZone::Microphone, &[TextKey::SaveFailed], 472.0),
    (MessageZone::Beeps, &[TextKey::SaveFailed], 472.0),
    (
        MessageZone::LaunchAtLogin,
        &[
            TextKey::EnableLaunchAtLoginFailed,
            TextKey::DisableLaunchAtLoginFailed,
        ],
        944.0,
    ),
    (
        MessageZone::Accessibility,
        &[TextKey::WelcomeNewVersion],
        944.0,
    ),
];

// @spec reglages.mettre-en-page.message-sur-une-ligne
fn every_message_holds_on_its_lines_in_the_six_languages(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let (_rig, window) = window_with(mtm, language);
        for (zone, keys, available) in MESSAGES {
            let field = window.zone_text(zone);
            for key in keys {
                field.setStringValue(&NSString::from_str(&long(texts.get(*key))));
                let width = one_line(field);
                assert!(
                    width <= available,
                    "{key:?} sous {zone:?} en {} : {width} pt pour {available} pt",
                    language.tag()
                );
            }
        }
        window.close();
    }
}

/// Montre le message de `zone` par la méthode de la fenêtre qui lui correspond.
fn show_message(window: &SettingsWindow, zone: MessageZone) {
    use application::ports::{LaunchAtLoginNotice, LaunchAtLoginView, SettingsControl};
    use domain::settings::LaunchAtLogin;
    match zone {
        MessageZone::Shortcut => window.show_save_failed(SettingsControl::Shortcut),
        MessageZone::Language => window.show_save_failed(SettingsControl::Language),
        MessageZone::Microphone => window.show_save_failed(SettingsControl::Microphone),
        MessageZone::Beeps => window.show_save_failed(SettingsControl::Beeps),
        MessageZone::LaunchAtLogin => window.show_launch_at_login(&LaunchAtLoginView {
            state: LaunchAtLogin::Off,
            notice: Some(LaunchAtLoginNotice::EnableFailed),
        }),
        MessageZone::Accessibility => window.show_permissions(&loaded()),
    }
}

fn hide_message(window: &SettingsWindow, zone: MessageZone) {
    use application::ports::{LaunchAtLoginView, SettingsControl};
    use domain::settings::LaunchAtLogin;
    match zone {
        MessageZone::Shortcut => window.show_saved(SettingsControl::Shortcut),
        MessageZone::Language => window.show_saved(SettingsControl::Language),
        MessageZone::Microphone => window.show_saved(SettingsControl::Microphone),
        MessageZone::Beeps => window.show_saved(SettingsControl::Beeps),
        MessageZone::LaunchAtLogin => window.show_launch_at_login(&LaunchAtLoginView {
            state: LaunchAtLogin::Off,
            notice: None,
        }),
        MessageZone::Accessibility => window.show_permissions(&nothing()),
    }
}

// @spec reglages.mettre-en-page.message-ne-deplace-rien
fn a_message_moves_nothing(mtm: MainThreadMarker) {
    for zone in MessageZone::ALL {
        let (_rig, window) = opened(mtm);
        window.show_permissions(&nothing());
        let before = frames(&window);

        show_message(&window, zone);
        let during = frames(&window);
        hide_message(&window, zone);
        let after = frames(&window);

        assert_eq!(during, before, "pendant le message sous {zone:?}");
        assert_eq!(after, before, "après le message sous {zone:?}");
        window.close();
    }
}

// @spec reglages.mettre-en-page.proximite
fn the_gaps_are_22_inside_a_group_and_16_between_groups(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    let groups = groups(&window);

    assert_eq!(groups.len(), 4);
    for pair in groups.windows(2) {
        assert_eq!(
            top(pair[1]) - bottom(pair[0]),
            16.0,
            "écart entre deux groupes"
        );
    }
    let control = |id| element(&window, id).frame();
    let language = control(ids::SETTINGS_LANGUAGE);
    let microphone = control(ids::SETTINGS_MICROPHONE);
    let try_field = control(ids::SETTINGS_TRY_DICTATION);
    let beeps = control(ids::SETTINGS_BEEPS);
    let launch = control(ids::SETTINGS_LAUNCH_AT_LOGIN);
    let gaps = [
        top(microphone) - bottom(language),
        top(try_field) - bottom(microphone),
        top(launch) - bottom(beeps),
    ];
    assert_eq!(gaps, [22.0, 22.0, 22.0], "écart dans un groupe");
    // Dernier contrôle d'un groupe, premier du suivant : marge de 8 pt, 16 pt, marge de 8 pt ; le « Rétablir »
    // (24 pt, à 22 pt sous « Raccourci ») est le dernier contrôle du premier groupe.
    let restore = control(ids::SETTINGS_RESTORE_SHORTCUT);
    let visible_gap = top(language) - bottom(restore);
    assert_eq!(visible_gap, 8.0 + 16.0 + 8.0);
    assert!(
        visible_gap > 22.0,
        "écart visible entre groupes : {visible_gap}"
    );
    window.close();
}

// @spec reglages.mettre-en-page.retablir-pres-du-controle
fn the_restore_button_is_22_below_the_shortcut_and_right_aligned(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    let shortcut = element(&window, ids::SETTINGS_SHORTCUT).frame();
    let restore = element(&window, ids::SETTINGS_RESTORE_SHORTCUT).frame();
    let group = groups(&window)[0];

    assert_eq!(top(restore) - bottom(shortcut), 22.0);
    assert_eq!(right(restore), right(group) - 16.0);
    window.close();
}

// @spec reglages.mettre-en-page.grille-inchangee
fn the_grid_and_the_group_order_are_unchanged(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    let groups = groups(&window);

    for group in &groups {
        assert_eq!((group.origin.x, group.size.width), (20.0, 520.0));
    }
    assert_eq!(
        groups.iter().map(|group| top(*group)).collect::<Vec<_>>(),
        [20.0, 122.0, 310.0, 442.0]
    );
    assert_eq!(
        groups
            .iter()
            .map(|group| group.size.height)
            .collect::<Vec<_>>(),
        [86.0, 172.0, 116.0, 117.0]
    );
    assert_eq!(
        CONTENT_HEIGHT - bottom(groups[3]),
        21.0,
        "marge basse de 20 pt et 1 pt de réserve (579 pt dans 580 pt)"
    );
    let control = element(&window, ids::SETTINGS_SHORTCUT).frame();
    assert_eq!((control.origin.x, control.size.width), (228.0, 296.0));
    window.close();
}

// @spec reglages.mettre-en-page.section-autorisations
fn the_section_measures_520_by_117_with_two_rows_of_40(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    window.show_permissions(&loaded());
    let group = groups(&window)[3];
    let restore = element(&window, ids::SETTINGS_RESTORE_SHORTCUT).frame();
    let inner_left = group.origin.x + 16.0;

    assert_eq!((group.size.width, group.size.height), (520.0, 117.0));
    let separator = content(&window)
        .subviews()
        .iter()
        .find(|view| view.frame().size.height == 1.0 && view.frame().size.width == 488.0)
        .expect("trait d'un pixel")
        .frame();
    assert_eq!(top(separator) - top(group), 40.0, "première ligne de 40 pt");
    assert_eq!(
        bottom(group) - bottom(separator) - 4.0 - 30.0 - 2.0,
        40.0,
        "seconde ligne de 40 pt"
    );
    for (row, row_top) in [
        (ButtonRow::Microphone, top(group)),
        (ButtonRow::Accessibility, top(group) + 41.0),
    ] {
        assert_row(&window, row, row_top, inner_left, right(restore));
    }
    let zone = window.zone_text(MessageZone::Accessibility).frame();
    assert_eq!(top(zone), top(group) + 83.0, "40 + 1 + 40 + 2");
    assert_eq!(zone.size.height, 30.0);
    window.close();
}

/// Une ligne d'autorisation : pastille, nom, état et bouton aux mesures du plan d'interface.
fn assert_row(
    window: &SettingsWindow,
    row: ButtonRow,
    row_top: f64,
    inner_left: f64,
    restore_right: f64,
) {
    let (badge, name, state, button) = window.permission_views(row);
    let (badge, name, state, button) = (badge.frame(), name.frame(), state.frame(), button.frame());
    assert_eq!((badge.size.width, badge.size.height), (16.0, 16.0));
    assert_eq!(badge.origin.x, inner_left, "pastille au bord du contenu");
    assert_eq!(
        top(badge) + 8.0,
        row_top + 20.0,
        "pastille centrée dans sa ligne"
    );
    assert_eq!(name.origin.x - badge.origin.x, 20.0);
    assert_eq!(name.size.width, 164.0);
    assert_eq!(state.origin.x, name.origin.x, "état au bord du nom");
    assert!(top(state) >= bottom(name), "état sous le nom");
    assert!(button.size.height >= 24.0);
    assert_eq!(
        top(button) + button.size.height / 2.0,
        row_top + 20.0,
        "bouton centré"
    );
    assert_eq!(right(button), restore_right, "bord du bouton « Rétablir »");
}

// @spec reglages.mettre-en-page.boutons-qui-tiennent
// @spec reglages.parler-les-autorisations.place
fn the_names_states_and_buttons_hold_in_the_six_languages_lengthened(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let (_rig, window) = window_with(mtm, language);
        window.show_permissions(&loaded());
        for row in ButtonRow::ALL {
            let (_, name, state, button) = window.permission_views(row);
            for text in [name, state] {
                let shown = text.stringValue().to_string();
                text.setStringValue(&NSString::from_str(&long(&shown)));
                assert!(
                    one_line(text) <= 164.0,
                    "« {shown} » en {} : {} pt",
                    language.tag(),
                    one_line(text)
                );
                text.setStringValue(&NSString::from_str(&shown));
            }
            let title = button.title().to_string();
            button.setTitle(&NSString::from_str(&long(&title)));
            let width = button.fittingSize().width;
            assert!(
                width <= 292.0,
                "« {title} » en {} : {width} pt",
                language.tag()
            );
            let name_right = right(name.frame());
            button.setFrame(NSRect::new(
                NSPoint::new(right(button.frame()) - width, button.frame().origin.y),
                NSSize::new(width, button.frame().size.height),
            ));
            assert!(
                button.frame().origin.x >= name_right,
                "{title} recouvre le nom"
            );
            assert!(button.frame().origin.x >= 0.0 && right(button.frame()) <= CONTENT_WIDTH);
            button.setTitle(&NSString::from_str(&title));
        }
        window.close();
    }
}

// @spec reglages.mettre-en-page.changement-d-etat-sans-saut
fn a_state_change_moves_nothing_outside_the_two_rows(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    window.show_permissions(&loaded());
    let outside = |window: &SettingsWindow| {
        let mut frames = frames(window);
        let inside = [ButtonRow::Microphone, ButtonRow::Accessibility].map(|row| {
            let (badge, name, state, button) = window.permission_views(row);
            [badge.frame(), name.frame(), state.frame(), button.frame()]
        });
        frames.retain(|frame| !inside.iter().flatten().any(|row| row == frame));
        frames
    };
    let before = outside(&window);

    window.show_permissions(&granted());
    let granted_frames = outside(&window);
    window.show_permissions(&loaded());
    let after = outside(&window);

    assert_eq!(granted_frames, before);
    assert_eq!(after, before);
    for row in ButtonRow::ALL {
        let (badge, name, _, _) = window.permission_views(row);
        assert_eq!(
            (badge.frame().size.height, name.frame().size.height),
            (16.0, 16.0)
        );
    }
    window.close();
}

// @spec reglages.mettre-en-page.apparences
// exception: unsafe_code — lecture des noms d'apparence d'AppKit (extern static) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "constantes d'AppKit")]
fn the_section_uses_the_system_tokens_in_both_appearances(mtm: MainThreadMarker) {
    // SAFETY : lecture de constantes d'AppKit, sur le fil principal.
    let appearances = unsafe { [NSAppearanceNameAqua, NSAppearanceNameDarkAqua] };
    for appearance in appearances {
        let (_rig, window) = opened(mtm);
        window.setAppearance(NSAppearance::appearanceNamed(appearance).as_deref());
        window.show_permissions(&loaded());
        for row in ButtonRow::ALL {
            let (badge, name, state, button) = window.permission_views(row);
            assert_eq!(name.textColor(), Some(NSColor::labelColor()), "nom");
            assert_eq!(state.textColor(), Some(NSColor::labelColor()), "état");
            assert_eq!(
                button.bezelStyle(),
                NSBezelStyle::Push,
                "bouton poussoir standard"
            );
            assert!(button.isBordered());
            let tint = badge.contentTintColor().expect("couleur de la pastille");
            let expected = match row {
                ButtonRow::Microphone | ButtonRow::Accessibility => NSColor::systemOrangeColor(),
            };
            assert_eq!(tint, expected, "pastille non accordée");
        }
        window.show_permissions(&granted());
        let (badge, ..) = window.permission_views(ButtonRow::Microphone);
        assert_eq!(badge.contentTintColor(), Some(NSColor::systemGreenColor()));
        let separator = content(&window)
            .subviews()
            .iter()
            .find_map(|view| {
                let line = view.downcast::<NSBox>().ok()?;
                (line.frame().size.height == 1.0).then_some(line)
            })
            .expect("trait entre les lignes");
        assert_eq!(separator.fillColor(), NSColor::separatorColor());
        window.close();
    }
}

/// Les éléments lus par l'accessibilité dans la section, dans l'ordre des vues : ceux qui portent un identifiant de
/// section et sont visibles.
fn section_elements(window: &SettingsWindow) -> Vec<String> {
    [
        ids::SETTINGS_PERMISSION_MICROPHONE,
        ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
        ids::SETTINGS_PERMISSION_ACCESSIBILITY,
        ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
        ids::SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE,
    ]
    .into_iter()
    .filter(|id| find(&content(window), id).is_some_and(|view| visible(&view)))
    .map(str::to_owned)
    .collect()
}

// @spec reglages.autorisations-accessibles.phrases-non-accordees
// @spec reglages.autorisations-accessibles.pastilles-masquees
fn the_sentences_are_the_elements_read_and_the_decor_is_hidden(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    window.show_permissions(&nothing());

    assert_eq!(
        value(&element(&window, ids::SETTINGS_PERMISSION_MICROPHONE)),
        "Micro : non accordée. Pour entendre votre voix."
    );
    assert_eq!(
        value(&element(&window, ids::SETTINGS_PERMISSION_ACCESSIBILITY)),
        "Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications."
    );
    for row in ButtonRow::ALL {
        let (badge, _, state, _) = window.permission_views(row);
        assert!(!badge.isAccessibilityElement(), "pastille lue");
        assert!(
            !state.isAccessibilityElement(),
            "état lu en plus de la phrase"
        );
    }
    let content = content(&window);
    for view in content.subviews().iter() {
        if view.clone().downcast::<NSImageView>().is_ok()
            || view.clone().downcast::<NSBox>().is_ok()
        {
            assert!(!view.isAccessibilityElement(), "décor lu : {view:?}");
        }
    }
    window.show_permissions(&granted());
    assert_eq!(
        value(&element(&window, ids::SETTINGS_PERMISSION_MICROPHONE)),
        "Micro : accordée. Pour entendre votre voix."
    );
    window.close();
}

// @spec reglages.autorisations-accessibles.noms-des-boutons
fn the_button_names_are_their_titles_and_unique_in_the_window(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    for (state, expected) in [
        (
            nothing(),
            ["Autoriser le micro", "Réglages d'accessibilité…"],
        ),
        (refused_only(), ["Réglages du micro…", ""]),
    ] {
        window.show_permissions(&state);
        let mut names: Vec<String> = Vec::new();
        for (id, expected) in [
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
        ]
        .into_iter()
        .zip(expected)
        {
            let button = button(&window, id);
            if expected.is_empty() {
                assert!(!visible(&button));
                continue;
            }
            assert_eq!(button.title().to_string(), expected);
            assert_eq!(label(&button), expected);
            names.push(label(&button));
        }
        for other in [
            ids::SETTINGS_SHORTCUT,
            ids::SETTINGS_RESTORE_SHORTCUT,
            ids::SETTINGS_LANGUAGE,
            ids::SETTINGS_MICROPHONE,
            ids::SETTINGS_TRY_DICTATION,
            ids::SETTINGS_BEEPS,
            ids::SETTINGS_LAUNCH_AT_LOGIN,
        ] {
            names.push(label(&element(&window, other)));
        }
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "noms : {names:?}");
    }
    window.close();
}

fn tab_ids(window: &SettingsWindow) -> Vec<String> {
    window
        .tab_order()
        .iter()
        .map(|view| {
            view.accessibilityIdentifier()
                .map(|id| id.to_string())
                .unwrap_or_default()
        })
        .collect()
}

// @spec reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation
// exception: unsafe_code — lecture de la vue suivante d'AppKit (nextKeyView, non sûre dans objc2) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "nextKeyView par objc2")]
fn the_tab_order_ends_with_the_visible_buttons_of_the_section(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    window.show_permissions(&nothing());
    let seven = [
        ids::SETTINGS_SHORTCUT,
        ids::SETTINGS_RESTORE_SHORTCUT,
        ids::SETTINGS_LANGUAGE,
        ids::SETTINGS_MICROPHONE,
        ids::SETTINGS_TRY_DICTATION,
        ids::SETTINGS_BEEPS,
        ids::SETTINGS_LAUNCH_AT_LOGIN,
    ];

    let mut both: Vec<&str> = seven.to_vec();
    both.extend([
        ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
        ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
    ]);
    assert_eq!(tab_ids(&window), both);
    let order = window.tab_order();
    for (view, next) in order.iter().zip(order.iter().cycle().skip(1)) {
        // SAFETY : lecture d'une propriété d'une vue vivante, sur le fil principal.
        let linked = unsafe { view.nextKeyView() }.expect("vue suivante");
        assert!(std::ptr::eq(&*linked, &**next), "boucle de tabulation");
    }
    assert_eq!(
        section_elements(&window)[..2],
        [
            ids::SETTINGS_PERMISSION_MICROPHONE.to_owned(),
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON.to_owned()
        ],
        "lecture : phrase puis bouton de la ligne micro"
    );
    window.show_permissions(&granted());
    assert_eq!(
        tab_ids(&window),
        seven,
        "tout accordé : aucun arrêt dans la section"
    );
    // SAFETY : comme plus haut.
    let last = unsafe { window.tab_order()[6].nextKeyView() }.expect("vue suivante");
    assert!(
        std::ptr::eq(&*last, &*window.tab_order()[0]),
        "retour au premier contrôle"
    );
    window.close();
}

// @spec reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre
fn a_removed_button_leaves_the_tree_and_the_tab_loop(mtm: MainThreadMarker) {
    let (_rig, window) = opened(mtm);
    window.show_permissions(&microphone_only());
    assert!(tab_ids(&window).contains(&ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON.to_owned()));

    window.show_permissions(&granted());

    let removed = button(&window, ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON);
    assert!(!visible(&removed), "ni dessiné ni lu : masqué");
    assert!(
        !section_elements(&window)
            .contains(&ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON.to_owned())
    );
    assert!(!tab_ids(&window).contains(&ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON.to_owned()));
    window.close();
}

// @spec reglages.autorisations-accessibles.sans-bouton-par-defaut
fn no_button_of_the_section_is_default_or_focused_at_opening(mtm: MainThreadMarker) {
    let (rig, window) = opened(mtm);
    window.show_permissions(&nothing());

    for id in [
        ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
        ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
    ] {
        assert_eq!(button(&window, id).keyEquivalent().to_string(), "", "{id}");
    }
    assert!(window.defaultButtonCell().is_none());
    assert_eq!(focused(&window), None);
    assert!(!window.performKeyEquivalent(&return_key()));
    pump_turns(5);
    assert_eq!(presses(&rig), []);
    window.close();
}

fn return_key() -> Retained<NSEvent> {
    let characters = NSString::from_str("\r");
    NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        NSEventType::KeyDown,
        NSPoint::new(0.0, 0.0),
        NSEventModifierFlags::empty(),
        0.0,
        0,
        None,
        &characters,
        &characters,
        false,
        36,
    )
    .expect("événement clavier")
}

// @spec reglages.autorisations-accessibles.focus-apres-mise-a-jour
fn the_focus_follows_the_buttons_after_an_update(mtm: MainThreadMarker) {
    let cases = [
        (
            nothing(),
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            microphone_only(),
            Some(ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON),
        ),
        (
            microphone_only(),
            ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
            granted(),
            None,
        ),
        (
            nothing(),
            ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
            microphone_only(),
            Some(ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON),
        ),
        (
            nothing(),
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            section(permissions(
                PermissionState::Refused,
                AccessibilityState::NotGranted,
            )),
            Some(ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON),
        ),
        (
            nothing(),
            ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
            accessibility_only(),
            Some(ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON),
        ),
    ];
    for (before, with_focus, after, expected) in cases {
        let (_rig, window) = opened(mtm);
        window.show_permissions(&before);
        focus(&window, with_focus);

        window.show_permissions(&after);

        assert_eq!(
            focused(&window).as_deref(),
            expected,
            "{with_focus} puis {after:?}"
        );
        assert!(
            focused(&window).is_none_or(|id| visible(&element(&window, &id))),
            "focus sur un bouton masqué"
        );
        window.close();
    }
}

// @spec reglages.agir-sur-une-autorisation.aucune-fenetre-empilee
fn a_click_posts_the_button_of_the_shown_section_to_the_welcome(mtm: MainThreadMarker) {
    let (rig, window) = opened(mtm);
    window.show_permissions(&nothing());

    button(&window, ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON).accessibilityPerformPress();
    button(&window, ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON).accessibilityPerformPress();
    window.show_permissions(&section(permissions(
        PermissionState::Refused,
        AccessibilityState::NotGranted,
    )));
    button(&window, ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON).accessibilityPerformPress();

    assert_eq!(
        presses(&rig),
        [
            WelcomeInput::Press(WelcomeButton::AskMicrophone),
            WelcomeInput::Press(WelcomeButton::OpenAccessibilitySettings),
            WelcomeInput::Press(WelcomeButton::OpenMicrophoneSettings),
        ]
    );
    assert!(window.isVisible(), "la fenêtre des Réglages reste ouverte");
    window.close();
}

/// Une frappe de la touche `code` venue de Quartz, marquée `tag` comme celles de `vox-clavier`.
fn tagged_key(code: u16, tag: i64) -> Retained<NSEvent> {
    let event = CGEvent::new_keyboard_event(None, code, true).expect("événement Quartz");
    CGEvent::set_integer_value_field(Some(&event), CGEventField::EventSourceUserData, tag);
    NSEvent::eventWithCGEvent(&event).expect("événement d'AppKit")
}

// @spec reglages.agir-sur-une-autorisation.frappe-de-la-dictee
fn a_dictation_keystroke_presses_no_button_of_the_section(mtm: MainThreadMarker) {
    let (rig, window) = opened(mtm);
    window.show_permissions(&nothing());
    focus(&window, ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON);

    // Espace, Retour, « a » tapés par l'écriture de la dictée.
    for code in [49, 36, 0] {
        window.sendEvent(&tagged_key(code, SYNTHETIC_KEY_TAG));
    }

    assert_eq!(presses(&rig), []);
    assert_eq!(
        focused(&window).as_deref(),
        Some(ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON)
    );
    // Témoin : la même frappe d'Espace sans la marque actionne le bouton qui a le focus.
    window.sendEvent(&tagged_key(49, 0));
    assert!(crate::support::pump_until(|| !presses(&rig).is_empty()));
    window.close();
}

// @spec reglages.montrer-les-autorisations.nouvelle-version
fn the_new_version_message_survives_a_reopening(mtm: MainThreadMarker) {
    let (rig, window) = opened(mtm);
    window.show_permissions(&loaded());
    let message = |window: &SettingsWindow| {
        let text = window.zone_text(MessageZone::Accessibility);
        (!text.isHidden()).then(|| text.stringValue().to_string())
    };
    assert_eq!(
        message(&window).as_deref(),
        Some("Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité.")
    );
    window.close();

    let window = rig.open(mtm);

    assert!(
        message(&window).is_some(),
        "le message suit l'état, il n'est pas retiré à la réouverture"
    );
    window.show_permissions(&nothing());
    assert_eq!(message(&window), None);
    window.close();
}

// @spec reglages.montrer-les-autorisations.etat-a-la-reouverture
fn a_closed_window_shows_the_last_section_at_its_reopening(mtm: MainThreadMarker) {
    let (rig, window) = opened(mtm);
    window.show_permissions(&nothing());
    window.close();

    let window = rig.open(mtm);

    assert_eq!(
        value(&element(&window, ids::SETTINGS_PERMISSION_MICROPHONE)),
        "Micro : non accordée. Pour entendre votre voix.",
        "ligne montrée aussitôt, sans flash vide"
    );
    window.close();
}

/// Un Tab depuis le premier répondeur. Depuis l'éditeur de champ du champ d'essai (premier répondeur quand le champ a
/// le focus), `selectNextKeyView` ne bouge plus : le Tab part du champ lui-même, comme celui d'une frappe.
fn tab(window: &SettingsWindow) {
    let in_field_editor = window
        .firstResponder()
        .is_some_and(|responder| responder.downcast_ref::<NSTextView>().is_some());
    if in_field_editor {
        let field = element(window, ids::SETTINGS_TRY_DICTATION);
        window.selectKeyViewFollowingView(&field);
    } else {
        window.selectNextKeyView(None);
    }
}

// @spec reglages.agir-sur-une-autorisation.au-clavier
fn tab_reaches_each_button_then_space_presses_it(mtm: MainThreadMarker) {
    for (state, id, expected) in [
        (
            nothing(),
            ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
            WelcomeButton::OpenAccessibilitySettings,
        ),
        (
            nothing(),
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            WelcomeButton::AskMicrophone,
        ),
        (
            refused_only(),
            ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            WelcomeButton::OpenMicrophoneSettings,
        ),
    ] {
        let (rig, window) = opened(mtm);
        window.show_permissions(&state);
        for _ in 0..12 {
            if focused(&window).as_deref() == Some(id) {
                break;
            }
            tab(&window);
        }
        assert_eq!(
            focused(&window).as_deref(),
            Some(id),
            "Tab atteint le bouton"
        );

        window.sendEvent(&tagged_key(49, 0));

        assert!(crate::support::pump_until(|| {
            rig.welcome
                .try_iter()
                .any(|input| input == WelcomeInput::Press(expected))
        }));
        window.close();
    }
}

// Les identifiants de section figurent dans la fenêtre dès l'ouverture (`the_fourteen_identifiers_are_in_the_window`).
