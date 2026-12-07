//! Niveau 2 : cas d'usage `SwitchLaunchAtLogin` (doc/specs/reglages.md, lancement à l'ouverture de session), sur son
//! propre fil, avec un faux service de lancement et le faux affichage des Réglages ; ouverture des Réglages par le cas
//! d'usage `AdjustSettings` réel et les faux de ses tests.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod basculer;
mod etat;
mod fakes;
#[path = "../regler/fakes.rs"]
// exception: dead_code — faux des tests des réglages, repris tels quels : ces tests n'en emploient qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "faux partagés avec les tests des réglages : seule une partie sert au lancement à l'ouverture de session"
)]
mod reglages;

use application::launch_at_login::{LaunchAtLoginRequests, SwitchLaunchAtLogin};
use application::ports::LaunchAtLoginView;
use fakes::{FakeLaunchAtLogin, MAX_WAIT, WindowDisplay};
use reglages::Mac;
use std::sync::mpsc::Receiver;
use std::thread::{self, JoinHandle};

/// Le banc d'essai : un Mac de test dont les Réglages demandent au cas d'usage `SwitchLaunchAtLogin`, un faux service
/// de lancement, et la fenêtre des Réglages vue par le fil du lancement.
struct Bench {
    mac: Mac,
    window: WindowDisplay,
    requests: LaunchAtLoginRequests,
    shown: Receiver<LaunchAtLoginView>,
    switch: Option<SwitchLaunchAtLogin>,
    running: Option<JoinHandle<()>>,
}

impl Bench {
    fn new(mac: Mac, service: FakeLaunchAtLogin) -> Self {
        let mut mac = mac;
        let (requests, queue) = LaunchAtLoginRequests::channel();
        mac.launch_at_login = requests.clone();
        let (window, shown) = WindowDisplay::new(mac.display.clone());
        let switch =
            SwitchLaunchAtLogin::new(Box::new(service.clone()), Box::new(window.clone()), queue);
        Self {
            mac,
            window,
            requests,
            shown,
            switch: Some(switch),
            running: None,
        }
    }

    /// Démarre le fil du lancement : les demandes déjà posées sont dans sa file.
    fn start(&mut self) {
        let switch = self.switch.take().expect("fil pas encore démarré");
        self.running = Some(thread::spawn(move || switch.run()));
    }

    /// Le prochain état de la case montré par le fil du lancement.
    fn next_shown(&self) -> LaunchAtLoginView {
        self.shown
            .recv_timeout(MAX_WAIT)
            .expect("un état de la case est montré")
    }

    /// Ferme la file (plus aucune copie des demandes : les `AdjustSettings` du test sont déjà rendus) et attend la fin
    /// du fil, ou fait tourner sur ce fil-ci le cas d'usage pas encore démarré ; rend les états montrés depuis le
    /// dernier `next_shown`.
    fn finish(self) -> Vec<LaunchAtLoginView> {
        let Self {
            mac,
            requests,
            shown,
            switch,
            running,
            ..
        } = self;
        drop(mac);
        drop(requests);
        if let Some(switch) = switch {
            switch.run();
        }
        if let Some(running) = running {
            running
                .join()
                .expect("le fil du lancement finit sans panique");
        }
        shown.try_iter().collect()
    }
}

#[test]
fn the_use_case_prints_its_queue_but_not_its_ports() {
    let bench = Bench::new(
        Mac::without_file(),
        FakeLaunchAtLogin::saying(domain::settings::LoginItemStatus::NotRegistered),
    );
    let printed = format!("{:?}", bench.switch.as_ref().expect("pas encore démarré"));
    assert!(
        printed.starts_with("SwitchLaunchAtLogin { queue: LaunchAtLoginQueue {"),
        "{printed}"
    );
    assert!(!printed.contains("FakeLaunchAtLogin"), "{printed}");
    assert!(printed.ends_with(".. }"), "{printed}");
    assert_eq!(bench.finish(), vec![]);
}
