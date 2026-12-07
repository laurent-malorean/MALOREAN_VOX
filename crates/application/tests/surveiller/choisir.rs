//! Choisir le raccourci de dictée dans le contrôle « Raccourci » des Réglages (doc/specs/raccourci.md) : attente d'un
//! geste, refus, raccourci de macOS, annulation, « Rétablir le raccourci par défaut ». Le cas d'usage `WatchShortcut`
//! lit sa file (événements du clavier et demandes des Réglages mêlés, dans l'ordre du script), enregistre le choix
//! par le cas d'usage `AdjustSettings` réel et envoie ses bascules dans la vraie file de la dictée, relue ici.

use crate::fakes::FakeClock;
use crate::reglages::{FakeSettingsStore, FakeSystemShortcuts, Mac, Shown};
use crate::script::{Script, ScriptedKeyboard};
use application::adjust_settings::AdjustSettings;
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::{
    CatalogUnavailable, ShortcutControlState, ShortcutControlView, ShortcutNotice,
};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::dictation::Request;
use domain::keyboard::{
    FunctionKey, Key, KeyCharacter, Modifier, Modifiers, NamedKey, Side, SidedModifier,
};
use domain::settings::{SettingsRead, StoredFields, StoredValue};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, ShortcutRefusal, SystemShortcut};
use std::sync::Arc;

const fn sided(modifier: Modifier, side: Side) -> SidedModifier {
    SidedModifier { modifier, side }
}

const CMD_LEFT: SidedModifier = sided(Modifier::Command, Side::Left);
const CMD_RIGHT: SidedModifier = sided(Modifier::Command, Side::Right);
const SHIFT_LEFT: SidedModifier = sided(Modifier::Shift, Side::Left);
const OPTION_LEFT: SidedModifier = sided(Modifier::Option, Side::Left);
const CONTROL_LEFT: SidedModifier = sided(Modifier::Control, Side::Left);

/// Heure du début de l'attente dans chaque test.
const BEGIN_MS: u64 = 1_000;

fn f(number: u8) -> Key {
    Key::Function(FunctionKey::new(number).expect("touche de fonction F1 à F19"))
}

fn letter(character: char) -> Key {
    Key::Character(KeyCharacter::new(character))
}

const SPACE: Key = Key::Named(NamedKey::Space);

fn shortcut(stored: &str) -> DictationShortcut {
    DictationShortcut::from_stored(stored).expect("raccourci accepté")
}

/// Fait passer `script` par la surveillance du raccourci reliée aux Réglages de `mac` ; rend le nombre de demandes de
/// bascule reçues par la file de la dictée.
fn watch(mac: &Mac, settings: &Arc<AdjustSettings>, script: Script) -> usize {
    let choice = choice_of(mac, settings);
    let keyboard = ScriptedKeyboard::new(script.steps, choice.requests.clone());
    let (dictation, dictation_inputs) = DictationRequests::channel();
    let watch = WatchShortcut::choosing(choice, keyboard, dictation, FakeClock::default());
    watch.requests().start_listening(crate::started());
    watch.run();
    dictation_inputs
        .try_iter()
        .filter(|input| *input == DictationInput::Request(Request::Toggle))
        .count()
}

/// Ce qu'il faut pour choisir le raccourci dans les Réglages de `mac`.
fn choice_of(mac: &Mac, settings: &Arc<AdjustSettings>) -> ShortcutChoice {
    let (requests, inputs) = ShortcutRequests::channel();
    ShortcutChoice {
        settings: Arc::clone(settings),
        system_shortcuts: Box::new(mac.system_shortcuts.clone()),
        display: Box::new(mac.display.clone()),
        requests,
        inputs,
    }
}

/// Ce qu'a montré le contrôle « Raccourci », dans l'ordre.
fn control_views(mac: &Mac) -> Vec<ShortcutControlView> {
    mac.display
        .shown()
        .into_iter()
        .filter_map(|shown| match shown {
            Shown::ShortcutControl(view) => Some(view),
            _ => None,
        })
        .collect()
}

fn last_control_view(mac: &Mac) -> ShortcutControlView {
    *control_views(mac)
        .last()
        .expect("le contrôle « Raccourci » a été montré")
}

const fn showing(shortcut: DictationShortcut) -> ShortcutControlView {
    ShortcutControlView {
        shortcut,
        state: ShortcutControlState::Showing,
        notice: None,
    }
}

const fn waiting(
    shortcut: DictationShortcut,
    notice: Option<ShortcutNotice>,
) -> ShortcutControlView {
    ShortcutControlView {
        shortcut,
        state: ShortcutControlState::Waiting,
        notice,
    }
}

const fn refused(refusal: ShortcutRefusal) -> Option<ShortcutNotice> {
    Some(ShortcutNotice::Refused(refusal))
}

fn spotlight(enabled: bool) -> SystemShortcut {
    SystemShortcut {
        key: SPACE,
        modifiers: Modifiers::NONE.with(Modifier::Command),
        enabled,
    }
}

/// Un Mac sans fichier des réglages, lancé : raccourci de dictée « ⌘ droite ».
fn launched() -> (Mac, Arc<AdjustSettings>) {
    launched_on(Mac::without_file())
}

fn launched_on(mac: Mac) -> (Mac, Arc<AdjustSettings>) {
    let (settings, _) = mac.launch();
    (mac, settings)
}

/// Un Mac dont le fichier des réglages a « F5 » pour raccourci de dictée, lancé.
fn launched_with_f5() -> (Mac, Arc<AdjustSettings>) {
    let fields = StoredFields {
        dictation_shortcut: Some(StoredValue::Text("F5".to_owned())),
        ..StoredFields::default()
    };
    let (mac, settings) = launched_on(Mac::new(FakeSettingsStore::readable(fields)));
    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
    (mac, settings)
}

fn begin() -> Script {
    Script::new().begin(BEGIN_MS)
}

// @spec raccourci.choisir.pas-de-bascule-pendant-l-attente
#[test]
fn tapping_right_command_while_waiting_for_a_gesture_starts_no_dictation() {
    let (mac, settings) = launched();

    let toggles = watch(&mac, &settings, begin().tap(CMD_RIGHT, 2_000));

    assert_eq!(toggles, 0);
}

// @spec raccourci.choisir.s-applique-tout-de-suite
#[test]
fn f5_chosen_replaces_right_command_at_once() {
    let (mac, settings) = launched();

    let toggles = watch(
        &mac,
        &settings,
        begin()
            .key(f(5), 2_000)
            .tap(CMD_RIGHT, 3_000)
            .key(f(5), 4_000),
    );

    assert_eq!(toggles, 1, "seule la pression de F5 qui suit bascule");
    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
}

// @spec raccourci.choisir.fin-de-l-attente
#[test]
fn the_wait_ends_with_the_first_gesture_accepted() {
    let (mac, settings) = launched();

    let toggles = watch(&mac, &settings, begin().key(f(5), 2_000).key(f(6), 3_000));

    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
    assert_eq!(
        control_views(&mac),
        vec![waiting(DEFAULT_SHORTCUT, None), showing(shortcut("F5"))]
    );
    assert_eq!(toggles, 0, "F6 n'est ni un geste ni le raccourci");
}

// @spec raccourci.choisir.au-clavier
#[test]
fn space_on_the_control_begins_the_wait_without_being_taken_for_a_gesture() {
    let (mac, settings) = launched();
    let script = Script::new().begin(BEGIN_MS).key(SPACE, BEGIN_MS).chord(
        &[CONTROL_LEFT, SHIFT_LEFT],
        letter('d'),
        2_000,
    );

    watch(&mac, &settings, script);

    let views = control_views(&mac);
    assert_eq!(views.first(), Some(&waiting(DEFAULT_SHORTCUT, None)));
    assert_eq!(views.len(), 2, "Espace ne donne ni refus ni choix");
    assert_eq!(last_control_view(&mac), showing(shortcut("Ctrl+Shift+D")));
    assert_eq!(settings.effective_shortcut(), shortcut("Ctrl+Shift+D"));
}

// @spec raccourci.choisir.modificateur-maintenu
#[test]
fn left_option_held_800_ms_alone_leaves_the_wait_open_without_a_message() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin().hold_together(&[OPTION_LEFT], 2_000, 800),
    );

    assert_eq!(control_views(&mac), vec![waiting(DEFAULT_SHORTCUT, None)]);
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(settings.current().dictation_shortcut, None);
}

#[test]
fn after_a_modifier_held_alone_the_wait_still_takes_the_next_gesture() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin()
            .hold_together(&[OPTION_LEFT], 2_000, 800)
            .key(f(5), 3_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
}

// @spec raccourci.choisir.deux-modificateurs-maintenus
#[test]
fn two_modifiers_held_800_ms_together_leave_the_wait_open_and_f5_then_becomes_the_shortcut() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin().hold_together(&[CMD_LEFT, SHIFT_LEFT], 2_000, 800),
    );
    assert_eq!(control_views(&mac), vec![waiting(DEFAULT_SHORTCUT, None)]);
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);

    mac.display.clear();
    watch(
        &mac,
        &settings,
        begin()
            .hold_together(&[CMD_LEFT, SHIFT_LEFT], 2_000, 800)
            .key(f(5), 3_000),
    );
    assert_eq!(
        control_views(&mac),
        vec![waiting(DEFAULT_SHORTCUT, None), showing(shortcut("F5"))]
    );
}

// @spec raccourci.choisir.cote-de-la-touche-seule
#[test]
fn left_command_chosen_leaves_right_command_without_effect() {
    let (mac, settings) = launched();

    let toggles = watch(
        &mac,
        &settings,
        begin()
            .tap(CMD_LEFT, 2_000)
            .tap(CMD_RIGHT, 3_000)
            .tap(CMD_LEFT, 4_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("Cmd gauche"));
    assert_eq!(
        toggles, 1,
        "seul le tapotement de ⌘ gauche démarre une dictée"
    );
}

// @spec raccourci.choisir.meme-raccourci
#[test]
fn choosing_right_command_again_ends_the_wait_without_a_message() {
    let (mac, settings) = launched();

    let toggles = watch(&mac, &settings, begin().tap(CMD_RIGHT, 2_000));

    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(last_control_view(&mac), showing(DEFAULT_SHORTCUT));
    assert_eq!(toggles, 0);
}

// @spec raccourci.choisir.cmd-w-pendant-l-attente
#[test]
fn command_w_while_waiting_becomes_the_shortcut_without_a_message() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin().chord(&[CMD_LEFT], letter('w'), 2_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("Cmd+W"));
    assert_eq!(
        control_views(&mac),
        vec![waiting(DEFAULT_SHORTCUT, None), showing(shortcut("Cmd+W"))]
    );
}

// @spec raccourci.refuser-une-touche-de-texte.reste-en-attente
#[test]
fn after_shift_a_is_refused_f5_becomes_the_shortcut_and_the_message_goes() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin()
            .chord(&[SHIFT_LEFT], letter('a'), 2_000)
            .key(f(5), 3_000),
    );

    assert_eq!(
        control_views(&mac),
        vec![
            waiting(DEFAULT_SHORTCUT, None),
            waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::TypesText)),
            showing(shortcut("F5")),
        ]
    );
    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
}

// @spec raccourci.refuser-un-geste-hors-des-formes.f13
#[test]
fn f13_is_refused_and_the_wait_goes_on_until_f5() {
    let (mac, settings) = launched();

    watch(&mac, &settings, begin().key(f(13), 2_000));
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(
        last_control_view(&mac),
        waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::NotAShortcut))
    );

    watch(&mac, &settings, begin().key(f(13), 2_000).key(f(5), 3_000));
    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
}

// @spec raccourci.refuser-un-geste-hors-des-formes.reste-en-attente
#[test]
fn after_two_modifiers_tapped_together_are_refused_f5_becomes_the_shortcut() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin()
            .hold_together(&[CMD_LEFT, SHIFT_LEFT], 2_000, 100)
            .key(f(5), 3_000),
    );

    assert_eq!(
        control_views(&mac),
        vec![
            waiting(DEFAULT_SHORTCUT, None),
            waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::NotAShortcut)),
            showing(shortcut("F5")),
        ]
    );
    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
}

// @spec raccourci.refuser-un-geste-hors-des-formes.message-remplace
#[test]
fn a_second_refusal_replaces_the_first_message() {
    let (mac, settings) = launched();

    watch(
        &mac,
        &settings,
        begin()
            .chord(&[SHIFT_LEFT], letter('a'), 2_000)
            .key(f(13), 3_000),
    );

    assert_eq!(
        control_views(&mac),
        vec![
            waiting(DEFAULT_SHORTCUT, None),
            waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::TypesText)),
            waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::NotAShortcut)),
        ]
    );
}

// @spec raccourci.refuser-un-raccourci-de-macos.spotlight
// @rule raccourci.pas-celui-de-macos
#[test]
fn command_space_active_in_macos_is_refused() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(true)]));
    let (mac, settings) = launched_on(mac);

    watch(&mac, &settings, begin().chord(&[CMD_LEFT], SPACE, 2_000));

    assert_eq!(
        last_control_view(&mac),
        waiting(DEFAULT_SHORTCUT, refused(ShortcutRefusal::TakenByMacos))
    );
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(settings.current().dictation_shortcut, None);
    assert_eq!(mac.store.write_attempts(), 0);
}

// @spec raccourci.refuser-un-raccourci-de-macos.autre-application
#[test]
fn a_shortcut_of_another_application_absent_from_the_catalog_is_accepted() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(true)]));
    let (mac, settings) = launched_on(mac);

    watch(
        &mac,
        &settings,
        begin().chord(&[CONTROL_LEFT, SHIFT_LEFT], letter('d'), 2_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("Ctrl+Shift+D"));
    assert_eq!(last_control_view(&mac), showing(shortcut("Ctrl+Shift+D")));
}

// @spec raccourci.refuser-un-raccourci-de-macos.reste-en-attente
#[test]
fn after_command_space_is_refused_f5_becomes_the_shortcut_and_the_message_goes() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(true)]));
    let (mac, settings) = launched_on(mac);

    watch(
        &mac,
        &settings,
        begin().chord(&[CMD_LEFT], SPACE, 2_000).key(f(5), 3_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("F5"));
    assert_eq!(last_control_view(&mac), showing(shortcut("F5")));
}

// @spec raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos
#[test]
fn command_space_disabled_in_macos_is_accepted() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(false)]));
    let (mac, settings) = launched_on(mac);

    watch(&mac, &settings, begin().chord(&[CMD_LEFT], SPACE, 2_000));

    assert_eq!(settings.effective_shortcut(), shortcut("Cmd+Space"));
    assert_eq!(last_control_view(&mac), showing(shortcut("Cmd+Space")));
}

// @spec raccourci.refuser-un-raccourci-de-macos.modificateurs-differents
#[test]
fn shift_command_space_is_not_spotlight() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(true)]));
    let (mac, settings) = launched_on(mac);

    watch(
        &mac,
        &settings,
        begin().chord(&[SHIFT_LEFT, CMD_LEFT], SPACE, 2_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("Shift+Cmd+Space"));
    assert_eq!(
        last_control_view(&mac),
        showing(shortcut("Shift+Cmd+Space"))
    );
}

// @spec raccourci.refuser-un-raccourci-de-macos.catalogue-illisible
#[test]
fn an_unreadable_catalog_of_macos_refuses_nothing() {
    let mut mac = Mac::without_file();
    mac.system_shortcuts = FakeSystemShortcuts(Err(CatalogUnavailable));
    let (mac, settings) = launched_on(mac);

    watch(
        &mac,
        &settings,
        begin().chord(&[CONTROL_LEFT, SHIFT_LEFT], letter('d'), 2_000),
    );

    assert_eq!(settings.effective_shortcut(), shortcut("Ctrl+Shift+D"));
    assert_eq!(last_control_view(&mac), showing(shortcut("Ctrl+Shift+D")));
}

/// Attente annulée (quelle que soit la cause), puis tapotement de ⌘ droite.
fn cancel_then_tap() -> (Mac, Arc<AdjustSettings>, usize) {
    let (mac, settings) = launched();
    let toggles = watch(&mac, &settings, begin().cancel().tap(CMD_RIGHT, 2_000));
    (mac, settings, toggles)
}

// @spec raccourci.annuler-l-attente.clic-ailleurs
#[test]
fn a_click_elsewhere_ends_the_wait_and_right_command_still_starts_a_dictation() {
    let (mac, settings, toggles) = cancel_then_tap();

    assert_eq!(
        control_views(&mac),
        vec![waiting(DEFAULT_SHORTCUT, None), showing(DEFAULT_SHORTCUT)]
    );
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(toggles, 1);
}

// @spec raccourci.annuler-l-attente.second-clic
#[test]
fn a_second_click_ends_the_wait_and_right_command_still_starts_a_dictation() {
    let (mac, _, toggles) = cancel_then_tap();

    assert_eq!(last_control_view(&mac), showing(DEFAULT_SHORTCUT));
    assert_eq!(toggles, 1);
}

// @spec raccourci.annuler-l-attente.fermeture
#[test]
fn closing_the_settings_ends_the_wait_and_they_reopen_at_rest() {
    let (mac, settings, toggles) = cancel_then_tap();

    assert_eq!(toggles, 1);
    settings.opened();
    assert_eq!(
        mac.display.last_settings().shortcut,
        showing(DEFAULT_SHORTCUT)
    );
}

// @spec raccourci.annuler-l-attente.perte-du-premier-plan
#[test]
fn another_application_in_front_ends_the_wait() {
    let (mac, settings, toggles) = cancel_then_tap();

    assert_eq!(last_control_view(&mac), showing(DEFAULT_SHORTCUT));
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(toggles, 1);
}

#[test]
fn a_cancel_outside_of_a_wait_shows_nothing_and_changes_nothing() {
    let (mac, settings) = launched();

    let toggles = watch(
        &mac,
        &settings,
        Script::new().cancel().tap(CMD_RIGHT, 2_000),
    );

    assert_eq!(control_views(&mac), vec![]);
    assert_eq!(toggles, 1);
}

// @spec raccourci.retablir.deja-par-defaut
#[test]
fn restoring_when_already_by_default_keeps_right_command_without_a_message() {
    let (mac, settings) = launched();

    let toggles = watch(
        &mac,
        &settings,
        Script::new().restore().tap(CMD_RIGHT, 2_000),
    );

    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(control_views(&mac), vec![showing(DEFAULT_SHORTCUT)]);
    assert_eq!(toggles, 1);
}

// @spec raccourci.retablir.pendant-l-attente
#[test]
fn restoring_while_waiting_ends_the_wait_with_right_command() {
    let (mac, settings) = launched_with_f5();

    let toggles = watch(&mac, &settings, begin().restore().tap(CMD_RIGHT, 2_000));

    assert_eq!(
        control_views(&mac),
        vec![waiting(shortcut("F5"), None), showing(DEFAULT_SHORTCUT)]
    );
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(toggles, 1);
}

// @spec raccourci.retablir.efface-le-message
#[test]
fn restoring_after_a_refusal_removes_the_message() {
    let (mac, settings) = launched_with_f5();

    watch(
        &mac,
        &settings,
        begin().chord(&[SHIFT_LEFT], letter('a'), 2_000).restore(),
    );

    assert_eq!(
        control_views(&mac),
        vec![
            waiting(shortcut("F5"), None),
            waiting(shortcut("F5"), refused(ShortcutRefusal::TypesText)),
            showing(DEFAULT_SHORTCUT),
        ]
    );
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
}

// @spec raccourci.retablir.s-applique-et-se-garde
#[test]
fn restoring_applies_at_once_and_is_kept_after_a_relaunch() {
    let (mac, settings) = launched_with_f5();

    let toggles = watch(
        &mac,
        &settings,
        Script::new()
            .restore()
            .key(f(5), 2_000)
            .tap(CMD_RIGHT, 3_000),
    );

    assert_eq!(
        toggles, 1,
        "F5 ne déclenche rien, ⌘ droite démarre une dictée"
    );
    let (relaunched, _) = mac.launch();
    assert_eq!(relaunched.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(
        relaunched.current().dictation_shortcut,
        Some(DEFAULT_SHORTCUT)
    );
}

// @spec reglages.ouvrir-une-seule-fenetre.rouverte-a-jour
#[test]
fn the_settings_reopened_after_a_refusal_show_the_shortcut_at_rest_without_a_message() {
    let (mac, settings) = launched();
    settings.opened();

    watch(
        &mac,
        &settings,
        begin().chord(&[SHIFT_LEFT], letter('a'), 2_000).cancel(),
    );
    settings.opened();

    assert_eq!(last_control_view(&mac), showing(DEFAULT_SHORTCUT));
    assert_eq!(
        mac.display.last_settings().shortcut,
        showing(DEFAULT_SHORTCUT)
    );
}

// @spec reglages.appliquer.fichier-verrouille-sous-le-controle-change
#[test]
fn f5_chosen_in_a_locked_file_applies_now_with_a_message_under_the_shortcut_only() {
    let fields = StoredFields::default();
    let mac = Mac::new(FakeSettingsStore::readable(fields.clone()).read_only());
    let (mac, settings) = launched_on(mac);

    let toggles = watch(&mac, &settings, begin().key(f(5), 2_000).key(f(5), 3_000));

    assert_eq!(toggles, 1, "F5 bascule la dictée pendant ce lancement");
    assert_eq!(
        last_control_view(&mac),
        ShortcutControlView {
            shortcut: shortcut("F5"),
            state: ShortcutControlState::Showing,
            notice: Some(ShortcutNotice::SaveFailed),
        }
    );
    assert!(
        !mac.display
            .shown()
            .iter()
            .any(|shown| matches!(shown, Shown::SaveFailed(_) | Shown::Saved(_))),
        "aucun message sous un autre contrôle"
    );
    assert_eq!(mac.store.content(), SettingsRead::Readable(fields));
}

#[test]
fn a_shortcut_chosen_is_written_to_the_settings_file() {
    let (mac, settings) = launched();

    watch(&mac, &settings, begin().key(f(5), 2_000));

    let SettingsRead::Readable(written) = mac.store.content() else {
        panic!("fichier écrit");
    };
    assert_eq!(
        written.dictation_shortcut,
        Some(StoredValue::Text("F5".to_owned()))
    );
}

#[test]
fn the_watch_prints_its_shortcut_and_its_mode_but_not_its_ports() {
    let (mac, settings) = launched();
    let choice = choice_of(&mac, &settings);
    assert_eq!(format!("{choice:?}"), "ShortcutChoice { .. }");

    let (requests, _) = ShortcutRequests::channel();
    let watch = WatchShortcut::choosing(
        choice,
        ScriptedKeyboard::new(Vec::new(), requests),
        DictationRequests::channel().0,
        FakeClock::default(),
    );

    assert_eq!(
        format!("{watch:?}"),
        format!("WatchShortcut {{ shortcut: {DEFAULT_SHORTCUT:?}, mode: Watching, .. }}")
    );
}
