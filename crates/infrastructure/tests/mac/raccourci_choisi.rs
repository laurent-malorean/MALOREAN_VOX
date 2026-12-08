//! Niveau 3 : choisir le raccourci de dictée avec la vraie écoute du clavier (`vox-clavier`) et des événements
//! simulés par `vox-simulateur` vers l'application cible ; le cas d'usage `WatchShortcut` relié aux Réglages
//! (`AdjustSettings` réel sur les faux du niveau 2, fichier en mémoire), le vrai catalogue des raccourcis de macOS
//! (`vox-clavier system-shortcuts`). L'affichage des Réglages est un canal lu par le test.

use crate::faux_reglages::Mac;
use crate::support::{ChannelToggle, Line, SignalingKeyboard, Simulator, line};
use application::adjust_settings::AdjustSettings;
use application::ports::{
    LaunchAtLoginView, SettingsControl, SettingsDisplay, SettingsView, ShortcutControlState,
    ShortcutControlView, ShortcutNotice, SystemShortcutCatalog,
};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::keyboard::{FunctionKey, Key, KeyTime, Modifier, NamedKey};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, ShortcutRefusal, SystemShortcut};
use domain::welcome::PermissionsSection;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::keyboard::swift_system_shortcuts::SwiftSystemShortcutCatalog;
use infrastructure::system_clock::SystemClock;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

/// Attente maximale d'un affichage ou d'une bascule après un événement simulé.
const REACTION: Duration = Duration::from_secs(3);
/// Durée pendant laquelle rien ne doit arriver.
const NOTHING: Duration = Duration::from_millis(800);

/// Affichage des Réglages qui transmet au test chaque état du contrôle « Raccourci ».
#[derive(Debug, Clone)]
struct ChannelDisplay(Sender<ShortcutControlView>);

impl SettingsDisplay for ChannelDisplay {
    fn show_settings(&self, _view: SettingsView) {}
    fn show_shortcut_control(&self, view: ShortcutControlView) {
        self.0.send(view).ok();
    }
    fn show_save_failed(&self, _control: SettingsControl) {}
    fn show_saved(&self, _control: SettingsControl) {}
    fn show_launch_at_login(&self, _view: LaunchAtLoginView) {}
    fn show_permissions(&self, _section: PermissionsSection) {}
}

/// Ce qu'il faut pour surveiller le raccourci par défaut, sans fichier des réglages ni fenêtre des Réglages lue par
/// le test : les tests du raccourci tapoté passent par le même chemin que l'application.
pub(crate) fn default_choice() -> ShortcutChoice {
    let mac = Mac::without_file();
    let (settings, _) = mac.launch();
    let (requests, inputs) = ShortcutRequests::channel();
    ShortcutChoice {
        settings,
        system_shortcuts: Box::new(mac.system_shortcuts.clone()),
        display: Box::new(ChannelDisplay(channel().0)),
        requests,
        inputs,
    }
}

/// La surveillance du raccourci reliée aux Réglages, lancée sur son fil avec la vraie écoute du clavier.
struct Watching {
    settings: Arc<AdjustSettings>,
    requests: ShortcutRequests,
    views: Receiver<ShortcutControlView>,
    toggles: Receiver<()>,
}

impl Watching {
    fn start() -> Self {
        let mac = Mac::without_file();
        let (sender, views) = channel();
        let display = ChannelDisplay(sender);
        let mut ports = mac.ports();
        ports.display = Box::new(display.clone());
        let (settings, _) = AdjustSettings::load(ports, mac.preferred.clone());
        let (requests, inputs) = ShortcutRequests::channel();
        let choice = ShortcutChoice {
            settings: Arc::clone(&settings),
            system_shortcuts: Box::new(SwiftSystemShortcutCatalog::vox_clavier()),
            display: Box::new(display),
            requests: requests.clone(),
            inputs,
        };
        let (started, starts) = channel();
        let keyboard = SignalingKeyboard::new(SwiftKeyboard::vox_clavier(), started);
        let (toggle, toggles) = ChannelToggle::new();
        thread::spawn(move || {
            WatchShortcut::choosing(choice, keyboard, toggle, SystemClock::new()).run()
        });
        // L'écoute du clavier ne se met en route que sur cette demande (l'application la fait une fois les
        // autorisations accordées) ; le démarrage est vu par `SignalingKeyboard`.
        requests.start_listening(Box::new(|_outcome_seen_by_the_signaling_keyboard| {}));
        starts
            .recv_timeout(Duration::from_secs(10))
            .expect("écoute du clavier démarrée (autorisation accessibilité du lanceur de tests)");
        Self {
            settings,
            requests,
            views,
            toggles,
        }
    }

    /// Le contrôle « Raccourci » attend un geste : chaque événement simulé ensuite est postérieur à son début.
    fn begin_capture(&self) {
        self.requests.begin_capture(KeyTime::from_nanos(0));
        assert_eq!(
            self.next_view(),
            ShortcutControlView {
                shortcut: DEFAULT_SHORTCUT,
                state: ShortcutControlState::Waiting,
                notice: None,
            },
            "attente montrée"
        );
    }

    fn next_view(&self) -> ShortcutControlView {
        self.views
            .recv_timeout(REACTION)
            .expect("le contrôle « Raccourci » est montré")
    }
}

fn press_and_release(code: u8, flags: &[&str]) -> Vec<Line> {
    vec![
        line("presser", code, flags),
        Line::wait(80),
        line("relacher", code, &[]),
    ]
}

const F5_CODE: u8 = 96;

// @spec raccourci.choisir.s-applique-tout-de-suite
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn f5_chosen_in_the_settings_toggles_at_once_and_right_command_no_longer_does() {
    let watching = Watching::start();
    let mut simulator = Simulator::start();
    watching.begin_capture();

    simulator.play(&press_and_release(F5_CODE, &[]));
    let f5 = DictationShortcut::from_stored("F5").expect("F5 accepté");
    let chosen = watching.next_view();
    assert_eq!(chosen.shortcut, f5, "F5 montré dans le contrôle");
    assert_eq!(chosen.state, ShortcutControlState::Showing);
    assert_eq!(watching.settings.effective_shortcut(), f5);
    assert!(
        watching.toggles.recv_timeout(NOTHING).is_err(),
        "le geste choisi ne bascule pas la dictée"
    );

    simulator.play(&press_and_release(54, &["cmd-right"]));
    assert!(
        watching.toggles.recv_timeout(NOTHING).is_err(),
        "⌘ droite ne déclenche plus rien"
    );

    simulator.play(&press_and_release(F5_CODE, &[]));
    assert_eq!(
        watching.toggles.recv_timeout(REACTION),
        Ok(()),
        "F5 bascule la dictée, sans relance"
    );
    simulator.finish();
    assert!(
        watching.toggles.recv_timeout(NOTHING).is_err(),
        "une seule bascule"
    );
}

/// Un raccourci actif du vrai catalogue de macOS, ⌘Espace (Spotlight) s'il y est, et les lignes du simulateur qui le
/// font : modificateurs pressés l'un après l'autre, touche pressée et relâchée, modificateurs relâchés. `None` si aucun
/// ne peut être fait par le simulateur.
fn active_shortcut_to_press(catalog: &[SystemShortcut]) -> Option<(SystemShortcut, Vec<Line>)> {
    let pressable = |s: &&SystemShortcut| {
        s.enabled
            && s.modifiers.contains(Modifier::Command)
            && matches!(s.key, Key::Named(NamedKey::Space) | Key::Function(_))
    };
    let spotlight = catalog
        .iter()
        .filter(pressable)
        .find(|s| s.key == Key::Named(NamedKey::Space));
    let chosen = spotlight.or_else(|| catalog.iter().find(pressable))?;
    let code = match chosen.key {
        Key::Named(NamedKey::Space) => 49,
        Key::Function(key) => function_key_code(key),
        _ => return None,
    };
    let held: Vec<(u8, &str)> = [
        (Modifier::Control, 59, "control-left"),
        (Modifier::Option, 58, "option-left"),
        (Modifier::Shift, 56, "shift-left"),
        (Modifier::Command, 55, "cmd-left"),
    ]
    .into_iter()
    .filter(|(m, ..)| chosen.modifiers.contains(*m))
    .map(|(_, code, flag)| (code, flag))
    .collect();
    let mut lines = Vec::new();
    let mut flags: Vec<&str> = Vec::new();
    for (modifier, flag) in &held {
        flags.push(flag);
        lines.push(line("presser", *modifier, &flags));
        lines.push(Line::wait(40));
    }
    lines.push(line("presser", code, &flags));
    lines.push(Line::wait(80));
    lines.push(line("relacher", code, &flags));
    for (modifier, flag) in held.iter().rev() {
        flags.retain(|f| f != flag);
        lines.push(Line::wait(40));
        lines.push(line("relacher", *modifier, &flags));
    }
    Some((*chosen, lines))
}

fn function_key_code(key: FunctionKey) -> u8 {
    const CODES: [u8; 19] = [
        122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
    ];
    CODES[usize::from(key.number() - 1)]
}

// @spec raccourci.refuser-un-raccourci-de-macos.spotlight
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn an_active_shortcut_of_macos_pressed_while_waiting_is_refused_and_nothing_changes() {
    let catalog = SwiftSystemShortcutCatalog::vox_clavier()
        .read()
        .expect("catalogue des raccourcis de macOS lu");
    let (shortcut, press) = active_shortcut_to_press(&catalog)
        .expect("un raccourci actif de macOS avec ⌘ que le simulateur sait presser");
    let watching = Watching::start();
    let mut simulator = Simulator::start();
    watching.begin_capture();

    simulator.play(&press);
    let refused = watching.views.recv_timeout(REACTION).unwrap_or_else(|_| {
        panic!(
            "{shortcut:?} jamais vu par l'écoute du clavier : macOS le prend avant elle \
             (plan technique, « Risques »)"
        )
    });
    // Spotlight ouvert par ⌘Espace : fermé par Échap, après la vérification ; l'attente est annulée.
    simulator.play(&press_and_release(53, &[]));
    simulator.finish();
    watching.requests.cancel_capture();

    assert_eq!(
        refused,
        ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Waiting,
            notice: Some(ShortcutNotice::Refused(ShortcutRefusal::TakenByMacos)),
        }
    );
    assert_eq!(watching.settings.effective_shortcut(), DEFAULT_SHORTCUT);
}
