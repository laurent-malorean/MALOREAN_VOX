//! Entrée « Accueil » du menu de l'icône : le menu, puis la dictée, puis l'accueil, qui s'ouvre avec la vue du
//! moment, sans rien demander à macOS et sans toucher la dictée (doc/specs/accueil-et-reglages.md, `menu.proposer.accueil*`).

use crate::fakes::WelcomeShown;
use crate::faux_dictee::FakeClock;
use crate::faux_dictee::Shown;
use crate::faux_reglages::{FakeSettingsStore, Mac, Shown as SettingsShown};
use crate::script::ScriptedKeyboard;
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY, NOTHING_GRANTED, Rig};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::dictation::{EngineEvent, EngineSignal, IconState};
use domain::permission::PermissionState;
use domain::settings::{StoredFields, StoredValue};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{NewVersionNotice, PermissionRow, RowState, WelcomeButton};
use std::sync::Arc;

const BONJOUR: &str = "Bonjour.";
const BONJOUR_WRITTEN: &str = "Bonjour. ";

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

impl Rig {
    fn engine_says(&mut self, event: EngineEvent) {
        self.engine.send(EngineSignal::Event(event));
        self.pump();
    }

    /// Une dictée dont le texte fixé est « Bonjour. », en écoute.
    fn listening_with_bonjour(&mut self) {
        self.tap();
        self.engine_says(EngineEvent::Listening);
        self.engine_says(EngineEvent::Fixed(BONJOUR.to_owned()));
    }
}

// @spec menu.proposer.accueil
#[test]
fn choosing_welcome_in_the_menu_opens_it_through_the_dictation_and_starts_nothing() {
    let mut rig = Bench::new(ALL_GRANTED).launch();

    rig.open_from_menu();

    assert_eq!(rig.dictation_display.welcomes(), 1);
    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.engine.launches(), 0);
    assert!(rig.dictation_display.icons().is_empty());
    assert_eq!(rig.settings.effective_shortcut(), DEFAULT_SHORTCUT);
}

// @spec menu.proposer.accueil-pendant-la-dictee
#[test]
fn choosing_welcome_during_a_dictation_leaves_it_in_its_state_in_each_of_the_five_states() {
    for state in ["starting", "preparing", "listening", "ending", "writing"] {
        let mut rig = Bench::new(ALL_GRANTED).launch();
        if state == "writing" {
            rig.writer.slow();
        }
        match state {
            "starting" => rig.tap(),
            "preparing" => {
                rig.tap();
                rig.engine_says(EngineEvent::Preparing);
            }
            _ => rig.listening_with_bonjour(),
        }
        if state == "ending" || state == "writing" {
            rig.tap();
        }
        if state == "writing" {
            rig.engine_says(EngineEvent::Ended);
        }
        let log_before = rig.dictation_display.log();
        let texts_before = rig.writer.texts();

        rig.open_from_menu();

        assert_eq!(rig.dictation_display.welcomes(), 1, "{state}");
        assert_eq!(rig.bench.display.opens().len(), 1, "{state}");
        assert_eq!(rig.engine.launches(), 1, "{state}");
        let stops = rig.engine.stops_ms(0).len();
        assert_eq!(
            stops,
            usize::from(state == "ending" || state == "writing"),
            "aucun ordre d'arrêt de plus : {state}"
        );
        assert_eq!(rig.writer.texts(), texts_before, "{state}");
        let log_after = rig.dictation_display.log();
        assert_eq!(
            log_after[..log_before.len()],
            log_before[..],
            "affichage de la dictée inchangé : {state}"
        );
        assert_eq!(
            log_after[log_before.len()..],
            [Shown::Welcome],
            "seule l'ouverture de l'accueil est ajoutée : {state}"
        );
    }
}

// @spec menu.proposer.accueil-pendant-la-dictee
#[test]
fn the_dictation_in_which_welcome_was_chosen_still_writes_its_text_once() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.listening_with_bonjour();
    rig.open_from_menu();
    assert_eq!(rig.writer.texts(), Vec::<String>::new());

    rig.tap();
    rig.engine_says(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN.to_owned()]);
    assert_eq!(rig.dictation_display.icon(), IconState::Idle);
}

// @spec menu.proposer.accueil-pendant-l-attente-d-un-geste
#[test]
fn choosing_welcome_ends_the_wait_for_a_gesture_and_keeps_right_command() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    let inputs = rig.take_shortcut_inputs();
    let requests = rig.shortcut.clone();
    let keyboard = ScriptedKeyboard::new(Vec::new(), requests.clone());
    let watch = WatchShortcut::choosing(
        ShortcutChoice {
            settings: Arc::clone(&rig.settings),
            system_shortcuts: Box::new(rig.bench.mac.system_shortcuts.clone()),
            display: Box::new(rig.bench.mac.display.clone()),
            requests: requests.clone(),
            inputs,
        },
        keyboard,
        rig.dictation_requests.clone(),
        FakeClock::default(),
    );
    // Le contrôle « Raccourci » attend un geste (clic à 1 000 ms), puis l'utilisateur choisit « Accueil » ; l'écoute
    // du clavier s'arrête ensuite, ce qui finit la surveillance.
    requests.begin_capture(crate::script::at(1_000));
    rig.open_from_menu();
    requests.keyboard(application::ports::KeyboardSignal::Stopped);

    watch.run();

    assert_eq!(
        rig.bench.mac.display.shown().last(),
        Some(&SettingsShown::ShortcutControl(ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        }))
    );
    assert_eq!(rig.settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(rig.bench.display.opens().len(), 1);
}

// @spec menu.proposer.accueil-sans-autorisation
#[test]
fn the_welcome_reopened_without_permissions_offers_both_buttons_and_asks_nothing() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();
    rig.close();

    rig.open_from_menu();

    let reopened = rig.bench.display.since_closed();
    assert_eq!(reopened.len(), 1);
    let WelcomeShown::Open(view) = reopened[0] else {
        panic!("une ouverture attendue : {reopened:?}");
    };
    assert_eq!(view.microphone, not_granted(WelcomeButton::AskMicrophone));
    assert_eq!(
        view.accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
    assert_eq!(rig.bench.requester.asks(), 0);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
}

// @spec menu.proposer.accueil-nouvelle-version-rouverte
#[test]
fn the_welcome_reopened_shows_the_new_version_message_again() {
    let mac = Mac::new(FakeSettingsStore::readable(StoredFields {
        accessibility_granted_before: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    }));
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();
    rig.close();

    rig.open_from_menu();

    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[1].new_version, NewVersionNotice::Shown);
}

// @spec menu.proposer.accueil-et-dictee-refusee
#[test]
fn welcome_and_a_refused_tap_10_ms_apart_bring_back_the_same_welcome_with_the_moment_state() {
    for welcome_first in [true, false] {
        let mut rig = Bench::new(NOTHING_GRANTED).launch();
        rig.close();
        let opens_before = rig.bench.display.opens().len();

        if welcome_first {
            rig.dictation_requests.open_welcome();
            rig.bench.clock.set_ms(10);
            toggle(&rig);
        } else {
            toggle(&rig);
            rig.bench.clock.set_ms(10);
            rig.dictation_requests.open_welcome();
        }
        rig.pump();

        assert_eq!(rig.engine.launches(), 0, "{welcome_first}");
        let opens = rig.bench.display.opens();
        assert_eq!(opens.len(), opens_before + 2, "{welcome_first}");
        let state = opens[opens_before].microphone.state;
        assert_eq!(state, RowState::NotGranted);
        assert_eq!(opens[opens_before], opens[opens_before + 1]);
        assert_eq!(rig.bench.display.view(), opens[opens_before]);
    }
}

fn toggle(rig: &Rig) {
    use application::ports::DictationToggle;
    rig.dictation_requests.toggle();
}

// @spec menu.proposer.accueil-perime
#[test]
fn choosing_welcome_after_it_was_opened_by_a_refused_dictation_shows_the_same_welcome_again() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    rig.bench
        .permissions
        .set_microphone(PermissionState::Refused);
    rig.menu_start();
    assert_eq!(rig.bench.display.opens().len(), 1, "ouverte par le refus");

    rig.open_from_menu();

    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2, "une seule fenêtre, ramenée deux fois");
    assert_eq!(opens[0], opens[1]);
    assert_eq!(rig.engine.launches(), 0);
}

// Appui de menu.proposer.accueil-pendant-l-attente-d-un-geste : la file du raccourci ne reçoit qu'une fin d'attente.
#[test]
fn choosing_welcome_posts_one_end_of_the_wait_in_the_shortcut_queue() {
    let mut rig = Bench::new(ALL_GRANTED).launch();
    let inputs = rig.take_shortcut_inputs();

    rig.open_from_menu();

    let posted: Vec<String> = inputs
        .try_iter()
        .map(|input| format!("{input:?}"))
        .collect();
    assert_eq!(posted, ["CancelCapture"]);
}
