//! Mise en route de l'écoute du clavier sur demande (doc/specs/accueil.md, doc/specs/reglages.md) : la surveillance
//! du raccourci ne met en route l'écoute du clavier que sur `StartListening`, une seule fois tant qu'elle tourne,
//! répond par `ListeningDone`, et sert les demandes du contrôle « Raccourci » sans elle.
//!
//! Chaque test finit par une écoute du clavier qui s'arrête aussitôt et ne redémarre que pour s'arrêter de nouveau :
//! la surveillance l'abandonne après trois relances, et `run` rend la main.

use crate::cmd_right;
use crate::fakes::{FakeClock, FakeKeyboard, FakeToggle, Session};
use crate::reglages::{Mac, Shown};
use application::adjust_settings::AdjustSettings;
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::{
    KeyboardEvents, KeyboardSignal, KeyboardUnavailable, ShortcutControlState, ShortcutControlView,
};
use application::shortcut_requests::{ListeningDone, ShortcutInput, ShortcutRequests};
use application::watch_shortcut::{ShortcutChoice, WatchEnded, WatchShortcut};
use domain::dictation::Request;
use domain::keyboard::{KeyAction, KeyTime};
use domain::shortcut::DEFAULT_SHORTCUT;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

/// Les réponses aux demandes de mise en route, relues après `run`.
fn answers() -> (
    impl Fn() -> ListeningDone,
    Receiver<Result<(), KeyboardUnavailable>>,
) {
    let (sender, receiver) = channel();
    let done = move || -> ListeningDone {
        let sender = sender.clone();
        Box::new(move |outcome| {
            sender
                .send(outcome)
                .expect("réponses relues après la surveillance")
        })
    };
    (done, receiver)
}

/// Fausse écoute du clavier qui note, à chaque mise en route, ce que rend `witness` à cet instant.
struct WitnessedKeyboard {
    inner: FakeKeyboard,
    witness: Box<dyn Fn() -> usize>,
    seen: Seen,
}

/// Ce qu'a noté `WitnessedKeyboard` à chaque mise en route.
type Seen = Rc<RefCell<Vec<usize>>>;

type ChoosingWatch = WatchShortcut<WitnessedKeyboard, FakeToggle, FakeClock>;

impl KeyboardEvents for WitnessedKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        self.seen.borrow_mut().push((self.witness)());
        self.inner.start()
    }
}

/// Nombre d'états du contrôle « Raccourci » montrés par les Réglages de `mac`.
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

/// La surveillance reliée aux Réglages de `mac`, dont l'écoute du clavier note, à chaque mise en route, le nombre
/// d'états du contrôle « Raccourci » déjà montrés.
fn choosing_on(
    mac: &Mac,
    settings: &Arc<AdjustSettings>,
) -> (ChoosingWatch, ShortcutRequests, Seen) {
    let (requests, inputs) = ShortcutRequests::channel();
    let choice = ShortcutChoice {
        settings: Arc::clone(settings),
        system_shortcuts: Box::new(mac.system_shortcuts.clone()),
        display: Box::new(mac.display.clone()),
        requests: requests.clone(),
        inputs,
    };
    let clock = FakeClock::default();
    let seen = Rc::default();
    let watched = mac.clone();
    let keyboard = WitnessedKeyboard {
        inner: FakeKeyboard::new(Vec::new(), clock.clone()),
        witness: Box::new(move || control_views(&watched).len()),
        seen: Rc::clone(&seen),
    };
    let watch = WatchShortcut::choosing(choice, keyboard, FakeToggle::default(), clock);
    (watch, requests, seen)
}

const BEGIN: KeyTime = KeyTime::from_nanos(1_000_000_000);

// @spec accueil.montrer-au-lancement.sans-ecoute-du-clavier
#[test]
fn the_keyboard_listening_is_not_started_before_it_is_asked_for() {
    let mac = Mac::without_file();
    let (settings, _) = mac.launch();
    let (watch, requests, seen) = choosing_on(&mac, &settings);
    let (done, outcomes) = answers();
    requests.begin_capture(BEGIN);
    requests.cancel_capture();
    requests.start_listening(done());

    assert_eq!(watch.run(), WatchEnded::GaveUp { restarts: 3 });

    assert_eq!(
        seen.borrow().first().copied(),
        Some(2),
        "l'attente et sa fin sont servies avant toute mise en route"
    );
    assert_eq!(outcomes.try_iter().collect::<Vec<_>>(), vec![Ok(())]);
}

// @spec accueil.suivre.ecoute-du-clavier-une-seule-fois
#[test]
fn two_start_requests_start_the_keyboard_listening_once() {
    let clock = FakeClock::default();
    let keyboard = FakeKeyboard::new(
        vec![Session::Runs {
            signals: vec![KeyboardSignal::Stopped],
            lasts_ms: 500,
        }],
        clock.clone(),
    );
    let watch = WatchShortcut::new(
        DEFAULT_SHORTCUT,
        keyboard.clone(),
        FakeToggle::default(),
        clock,
    );
    let (done, outcomes) = answers();
    watch.requests().start_listening(done());
    watch.requests().start_listening(done());

    watch.run();

    assert_eq!(
        keyboard.started_at_ms(),
        vec![0, 1_500, 2_500, 3_500],
        "une mise en route, puis les seules relances après l'arrêt"
    );
    assert_eq!(
        outcomes.try_iter().collect::<Vec<_>>(),
        vec![Ok(()), Ok(())]
    );
}

// @spec accueil.suivre.ecoute-du-clavier-reessayee
#[test]
fn a_failed_start_is_reported_and_the_next_request_starts_the_listening_that_then_toggles() {
    let clock = FakeClock::default();
    let tap = vec![
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_100),
        KeyboardSignal::Stopped,
    ];
    let keyboard = FakeKeyboard::new(
        vec![
            Session::Unavailable,
            Session::Runs {
                signals: tap,
                lasts_ms: 0,
            },
        ],
        clock.clone(),
    );
    let toggle = FakeToggle::default();
    let watch = WatchShortcut::new(DEFAULT_SHORTCUT, keyboard.clone(), toggle.clone(), clock);
    let (done, outcomes) = answers();
    watch.requests().start_listening(done());
    watch.requests().start_listening(done());

    watch.run();

    assert_eq!(
        outcomes.try_iter().collect::<Vec<_>>(),
        vec![Err(KeyboardUnavailable), Ok(())]
    );
    assert_eq!(toggle.count(), 1, "le tapotement de ⌘ droite bascule");
    assert_eq!(keyboard.started_at_ms(), vec![0, 0, 1_000, 2_000, 3_000]);
}

// @spec reglages.rouvrir-l-accueil.pendant-l-attente-d-un-geste
#[test]
fn opening_the_welcome_while_waiting_for_a_gesture_ends_the_wait_without_keyboard_listening() {
    let mut mac = Mac::without_file();
    let (dictation, dictation_inputs) = DictationRequests::channel();
    mac.dictation = dictation.feedback();
    let (settings, _) = mac.launch();
    let (watch, requests, seen) = choosing_on(&mac, &settings);
    requests.begin_capture(BEGIN);
    requests.cancel_capture();
    requests.start_listening(crate::started());

    watch.run();
    settings.open_welcome();

    assert_eq!(seen.borrow().first().copied(), Some(2));
    assert_eq!(
        control_views(&mac).last().copied(),
        Some(ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        })
    );
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(
        dictation_inputs.try_iter().collect::<Vec<_>>(),
        vec![DictationInput::Request(Request::OpenWelcome)]
    );
}

#[test]
fn a_start_request_prints_its_name_but_not_its_answer() {
    let (done, _) = answers();
    assert_eq!(
        format!("{:?}", ShortcutInput::StartListening(done())),
        "StartListening"
    );
    assert_eq!(
        format!("{:?}", ShortcutInput::Keyboard(KeyboardSignal::Stopped)),
        "Keyboard(Stopped)"
    );
    assert_eq!(
        format!("{:?}", ShortcutInput::BeginCapture { since: BEGIN }),
        format!("BeginCapture {{ since: {BEGIN:?} }}")
    );
    assert_eq!(
        format!("{:?}", ShortcutInput::CancelCapture),
        "CancelCapture"
    );
    assert_eq!(
        format!("{:?}", ShortcutInput::RestoreDefault),
        "RestoreDefault"
    );
}
