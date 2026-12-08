//! Appuis des tests du niveau 4 : l'application d'essai construite (`scripts/construire-app.sh --essais`), lancée
//! comme un programme, et le pilote `vox-pilote`, qui la lit par l'accessibilité comme un utilisateur la voit.
//!
//! Les identifiants d'accessibilité sont ceux de `crates/macos/src/accessibility_ids.rs`, gardés ici en un seul
//! endroit (une crate d'adaptateurs ne peut pas dépendre de l'interface) : une divergence rend l'élément introuvable
//! et le test échoue.

use application::ports::Clock;
use infrastructure::system_clock::SystemClock;
use serde::Deserialize;
use serde_json::Value;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

pub(crate) const LISTENING_PANEL: &str = "vox.panneau-d-ecoute";
pub(crate) const LISTENING_INDICATOR: &str = "vox.voyant-d-ecoute";
pub(crate) const MIC_LEVEL: &str = "vox.niveau-du-micro";
pub(crate) const MESSAGE: &str = "vox.message";
pub(crate) const STATUS_ICON: &str = "vox.icone";
pub(crate) const MENU_DICTATE: &str = "vox.menu.dicter";
pub(crate) const MENU_SETTINGS: &str = "vox.menu.reglages";
pub(crate) const MENU_WELCOME: &str = "vox.menu.accueil";
pub(crate) const MENU_QUIT: &str = "vox.menu.quitter";
pub(crate) const SETTINGS: &str = "vox.reglages";
pub(crate) const SETTINGS_SHORTCUT: &str = "vox.reglages.raccourci";
pub(crate) const SETTINGS_SHORTCUT_MESSAGE: &str = "vox.reglages.raccourci.message";
pub(crate) const SETTINGS_RESTORE_SHORTCUT: &str = "vox.reglages.retablir-le-raccourci";
pub(crate) const SETTINGS_LANGUAGE: &str = "vox.reglages.langue-de-dictee";
pub(crate) const SETTINGS_MICROPHONE: &str = "vox.reglages.micro";
pub(crate) const SETTINGS_TRY_DICTATION: &str = "vox.reglages.essai-de-la-dictee";
pub(crate) const SETTINGS_BEEPS: &str = "vox.reglages.bips";
pub(crate) const SETTINGS_LAUNCH_AT_LOGIN: &str = "vox.reglages.lancer-a-l-ouverture-de-session";
pub(crate) const SETTINGS_PERMISSION_MICROPHONE: &str = "vox.reglages.autorisation-micro";
pub(crate) const SETTINGS_PERMISSION_MICROPHONE_BUTTON: &str =
    "vox.reglages.autorisation-micro.bouton";
pub(crate) const SETTINGS_PERMISSION_ACCESSIBILITY: &str =
    "vox.reglages.autorisation-accessibilite";
pub(crate) const SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON: &str =
    "vox.reglages.autorisation-accessibilite.bouton";
pub(crate) const SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE: &str =
    "vox.reglages.autorisation-accessibilite.message";
pub(crate) const WELCOME: &str = "vox.accueil";
pub(crate) const WELCOME_TITLE: &str = "vox.accueil.titre";
pub(crate) const WELCOME_MICROPHONE: &str = "vox.accueil.micro";
pub(crate) const WELCOME_MICROPHONE_BUTTON: &str = "vox.accueil.micro.bouton";
pub(crate) const WELCOME_ACCESSIBILITY: &str = "vox.accueil.accessibilite";
pub(crate) const WELCOME_ACCESSIBILITY_BUTTON: &str = "vox.accueil.accessibilite.bouton";
pub(crate) const WELCOME_CONCLUSION: &str = "vox.accueil.conclusion";

/// Attente maximale d'un changement à l'écran après un geste.
pub(crate) const SCREEN_TIMEOUT_MS: u64 = 5_000;
/// Attente maximale du début de l'écoute (lancement du moteur, langue, analyseur).
pub(crate) const LISTENING_TIMEOUT_MS: u64 = 30_000;

/// Un rectangle dans les coordonnées de l'accessibilité (origine en haut à gauche de l'écran principal).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Frame {
    pub(crate) fn of(value: &Value) -> Self {
        let get = |key: &str| {
            value[key]
                .as_f64()
                .unwrap_or_else(|| panic!("cadre sans {key} : {value}"))
        };
        Self {
            x: get("x"),
            y: get("y"),
            width: get("largeur"),
            height: get("hauteur"),
        }
    }

    pub(crate) fn center_x(self) -> f64 {
        self.x + self.width / 2.0
    }

    pub(crate) fn center_y(self) -> f64 {
        self.y + self.height / 2.0
    }

    /// Vrai si `self` est entièrement dans `outer` (à un demi-point près, arrondis de l'accessibilité).
    pub(crate) fn inside(self, outer: Self) -> bool {
        const EPSILON: f64 = 0.5;
        self.x >= outer.x - EPSILON
            && self.y >= outer.y - EPSILON
            && self.x + self.width <= outer.x + outer.width + EPSILON
            && self.y + self.height <= outer.y + outer.height + EPSILON
    }
}

/// Lance `vox-pilote` avec `args` et rend sa ligne JSON. Un refus du pilote fait échouer le test.
pub(crate) fn pilot<S: AsRef<OsStr>>(args: &[S]) -> Value {
    let output = Command::new(env!("VOX_PILOTE"))
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .expect("vox-pilote lancé");
    assert!(
        output.status.success(),
        "vox-pilote en échec : {}",
        output.status
    );
    serde_json::from_slice(&output.stdout).expect("une ligne JSON de vox-pilote")
}

/// L'écran principal du Mac : son cadre entier.
pub(crate) fn main_screen() -> Frame {
    Frame::of(&pilot(&["ecrans"])["ecrans"][0]["cadre"])
}

/// L'application au premier plan : son processus et le rôle de l'élément qui a le focus.
pub(crate) fn frontmost() -> (u32, String) {
    let front = pilot(&["premier-plan"]);
    let pid = front["pid"]
        .as_u64()
        .expect("une application au premier plan");
    let role = front["role_du_focus"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    (u32::try_from(pid).expect("numéro de processus"), role)
}

/// Le paquet de l'application d'essai.
pub(crate) fn essais_app() -> PathBuf {
    let app =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/app-essais/MALOREAN_VOX.app");
    assert!(
        app.join("Contents/MacOS/malorean-vox").is_file(),
        "application d'essai absente : la construire par scripts/construire-app.sh --essais ({})",
        app.display()
    );
    app
}

/// Moteur d'essai du paquet d'essai qui fixe le texte de `Seams::fixed_text` (`tools/pilote/vox-moteur-fixe.sh`).
pub(crate) const FIXED_TEXT_ENGINE: &str = "vox-moteur-fixe";

/// Ce que l'application d'essai écoute à la place du micro, le moteur qu'elle lance, et le dossier de ses réglages.
#[derive(Debug, Default)]
pub(crate) struct Seams {
    pub(crate) audio_file: Option<PathBuf>,
    pub(crate) engine: Option<&'static str>,
    /// Le texte que fixe le moteur d'essai `vox-moteur-fixe` (`MALOREAN_VOX_ESSAI_MESSAGE_FIXE`, ligne `fixed` du
    /// contrat du moteur de dictée) ; à donner avec `engine: Some(FIXED_TEXT_ENGINE)`.
    pub(crate) fixed_text: Option<String>,
    /// Le dossier des réglages (`MALOREAN_VOX_DOSSIER_REGLAGES`) ; aucun : un dossier neuf et vide. Jamais celui de
    /// l'utilisateur.
    pub(crate) settings_dir: Option<PathBuf>,
}

/// Un dossier des réglages neuf et vide, dans le dossier temporaire des tests (dans le projet).
pub(crate) fn fresh_settings_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("reglages-{name}-{}-{n}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("ancien dossier des réglages retiré");
    }
    std::fs::create_dir_all(&dir).expect("dossier des réglages créé");
    dir
}

/// Un élément du menu de l'icône, tel que le lit l'accessibilité (commande `menu-elements` du pilote).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct MenuEntry {
    /// `AXMenuItem`, ou `separateur`.
    pub(crate) role: String,
    #[serde(rename = "titre")]
    pub(crate) title: Option<String>,
    #[serde(rename = "identifiant")]
    pub(crate) id: Option<String>,
    /// L'équivalent clavier de l'élément, s'il en a un.
    #[serde(rename = "raccourci")]
    pub(crate) shortcut: Option<String>,
}

impl MenuEntry {
    /// Un élément actif, sans équivalent clavier.
    pub(crate) fn item(title: &str, id: &str) -> Self {
        Self {
            role: "AXMenuItem".to_owned(),
            title: Some(title.to_owned()),
            id: Some(id.to_owned()),
            shortcut: None,
        }
    }

    pub(crate) fn separator() -> Self {
        Self {
            role: "separateur".to_owned(),
            title: None,
            id: None,
            shortcut: None,
        }
    }
}

/// Un élément lu par l'accessibilité (commande `elements` du pilote).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct AxElement {
    pub(crate) role: Option<String>,
    /// Le sous-rôle (`AXCloseButton`, `AXMinimizeButton`… pour les boutons de la barre de titre) ; aucun s'il n'en a pas.
    #[serde(rename = "sous_role")]
    pub(crate) subrole: Option<String>,
    /// La profondeur sous l'élément lu (0 : ses enfants directs).
    #[serde(rename = "profondeur")]
    pub(crate) depth: usize,
    #[serde(rename = "identifiant")]
    pub(crate) id: Option<String>,
    /// Titre, sinon description, sinon valeur texte ; vide s'il n'en a aucun.
    #[serde(rename = "nom")]
    pub(crate) name: String,
}

impl AxElement {
    /// Vrai si le sous-rôle est celui d'un bouton de la barre de titre que macOS dessine (fermer, réduire, agrandir).
    fn is_title_bar_button(&self) -> bool {
        matches!(
            self.subrole.as_deref(),
            Some("AXCloseButton" | "AXMinimizeButton" | "AXZoomButton" | "AXFullScreenButton")
        )
    }
}

/// Les éléments qui appartiennent à la fenêtre de l'application : sans les boutons de la barre de titre que macOS
/// dessine ni ce qu'ils contiennent (macOS 26 : un groupe sans nom dans le bouton d'agrandissement), que
/// l'accessibilité ne nomme pas et que l'application ne maîtrise pas.
pub(crate) fn own_elements(elements: &[AxElement]) -> Vec<&AxElement> {
    let mut own = Vec::new();
    // Profondeur du dernier bouton de barre de titre : ce qui le suit, plus profond, est à lui.
    let mut chrome_depth: Option<usize> = None;
    for element in elements {
        if chrome_depth.is_some_and(|depth| element.depth > depth) {
            continue;
        }
        chrome_depth = element.is_title_bar_button().then_some(element.depth);
        if chrome_depth.is_none() {
            own.push(element);
        }
    }
    own
}

/// Vrai si le processus `pid` tourne encore.
pub(crate) fn running(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(Stdio::null())
        .status()
        .expect("kill lancé")
        .success()
}

/// Les processus du Mac nommés exactement `name`.
pub(crate) fn processes_named(name: &str) -> Vec<u32> {
    let output = Command::new("pgrep")
        .args(["-x", name])
        .output()
        .expect("pgrep lancé");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|pid| pid.trim().parse().expect("numéro de processus"))
        .collect()
}

/// Pause entre deux essais de `within` : un essai lance souvent un processus (`kill -0`, `pgrep`).
const RETRY_PAUSE: Duration = Duration::from_millis(50);

/// Répète `test` jusqu'à ce qu'il réussisse ou que `limit` soit écoulée ; vrai s'il a réussi à temps. Deux essais
/// sont espacés de `RETRY_PAUSE` au plus, sans dépasser `limit`.
pub(crate) fn within(limit: Duration, mut test: impl FnMut() -> bool) -> bool {
    let clock = SystemClock::new();
    let started = clock.now();
    // Canal jamais alimenté, gardé ouvert : `recv_timeout` y attend toute la durée demandée, puis rend la main.
    let (_keep_open, never) = channel::<()>();
    loop {
        if test() {
            return true;
        }
        let elapsed = clock.now().since(started);
        if elapsed >= limit {
            return false;
        }
        let _no_message = never.recv_timeout(RETRY_PAUSE.min(limit - elapsed));
    }
}

/// L'application d'essai en cours ; elle est arrêtée à la fin du test, même s'il échoue.
#[derive(Debug)]
pub(crate) struct App {
    pid: u32,
    /// Absent une fois la fin de l'application attendue (`exits_within`).
    child: Option<Child>,
    /// Le dossier de ses réglages.
    settings_dir: PathBuf,
    /// Du lancement du programme à son icône lue par l'accessibilité.
    icon_after: Duration,
}

impl App {
    /// Lance l'application d'essai en français (textes comparés) et attend son icône et son écoute du clavier.
    pub(crate) fn launch(seams: Seams) -> Self {
        Self::launch_in(seams, "(fr)")
    }

    /// Comme `launch`, avec les langues préférées `languages` (forme de `-AppleLanguages`, par exemple `(it-IT)`).
    pub(crate) fn launch_in(seams: Seams, languages: &str) -> Self {
        // L'application d'essai hérite des autorisations du lanceur de tests : sans elles, la dictée est refusée.
        assert_eq!(
            pilot(&["autorisations"]),
            serde_json::json!({"accessibilite": true, "micro": "accordee"}),
            "accorder l'accès au micro et l'accessibilité au lanceur de tests"
        );
        let settings_dir = seams
            .settings_dir
            .unwrap_or_else(|| fresh_settings_dir("application"));
        let mut command = Command::new(essais_app().join("Contents/MacOS/malorean-vox"));
        command.args(["-AppleLanguages", languages]);
        command.env("MALOREAN_VOX_DOSSIER_REGLAGES", &settings_dir);
        if let Some(file) = &seams.audio_file {
            command.env("MALOREAN_VOX_FICHIER_AUDIO", file);
        }
        if let Some(engine) = seams.engine {
            command.env("MALOREAN_VOX_MOTEUR", engine);
        }
        if let Some(text) = &seams.fixed_text {
            let fixed = serde_json::json!({"type": "fixed", "text": text}).to_string();
            command.env("MALOREAN_VOX_ESSAI_MESSAGE_FIXE", fixed);
        }
        let clock = SystemClock::new();
        let spawned = clock.now();
        let child = command.spawn().expect("application d'essai lancée");
        let mut app = Self {
            pid: child.id(),
            child: Some(child),
            settings_dir,
            icon_after: Duration::ZERO,
        };
        assert!(
            app.wait_for(STATUS_ICON, true, SCREEN_TIMEOUT_MS),
            "icône de la barre des menus"
        );
        app.icon_after = clock.now().since(spawned);
        let keyboard = pilot(&[
            "attendre-ecoute-clavier",
            &app.pid().to_string(),
            &SCREEN_TIMEOUT_MS.to_string(),
        ]);
        assert_eq!(
            keyboard["atteint"], true,
            "écoute du clavier de l'application prête"
        );
        app
    }

    pub(crate) fn pid(&self) -> u32 {
        self.pid
    }

    /// Le dossier des réglages de l'application.
    pub(crate) fn settings_dir(&self) -> &Path {
        &self.settings_dir
    }

    /// Du lancement du programme à son icône lue par l'accessibilité (majorant : compte aussi le lancement du pilote).
    pub(crate) fn icon_after(&self) -> Duration {
        self.icon_after
    }

    /// Les programmes lancés par l'application et qui tournent : numéro et nom.
    pub(crate) fn children(&self) -> Vec<(u32, String)> {
        let output = Command::new("pgrep")
            .args(["-l", "-P", &self.pid.to_string()])
            .output()
            .expect("pgrep lancé");
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| {
                let (pid, name) = line.trim().split_once(' ').expect("numéro et nom");
                (pid.parse().expect("numéro de processus"), name.to_owned())
            })
            .collect()
    }

    /// Attend la fin de l'application, `limit` au plus ; vrai si elle s'est terminée à temps. Sinon, elle est arrêtée.
    pub(crate) fn exits_within(&mut self, limit: Duration) -> bool {
        let mut child = self.child.take().expect("application en cours");
        let (sender, exited) = channel();
        thread::spawn(move || {
            sender.send(child.wait()).ok();
        });
        let ended = exited.recv_timeout(limit).is_ok();
        if !ended {
            // Application encore là après le délai : arrêtée pour ne pas survivre au test, qui échoue sur `false`.
            Command::new("kill")
                .args(["-9", &self.pid.to_string()])
                .status()
                .ok();
        }
        ended
    }

    /// Attend que l'élément `id` soit présent (ou absent) ; vrai s'il l'est avant `ms`.
    pub(crate) fn wait_for(&self, id: &str, present: bool, ms: u64) -> bool {
        self.wait_ms(id, present, ms).is_some()
    }

    /// Comme `wait_for`, et rend la durée d'attente mesurée par le pilote.
    pub(crate) fn wait_ms(&self, id: &str, present: bool, ms: u64) -> Option<f64> {
        let state = if present { "present" } else { "absent" };
        let reply = pilot(&[
            "attendre",
            &self.pid().to_string(),
            id,
            state,
            &ms.to_string(),
        ]);
        reply["apres_ms"].as_f64()
    }

    /// L'élément `id` tel que le lit l'accessibilité (`trouve`, `valeur`, `titre`, `description`, `cadre`).
    pub(crate) fn element(&self, id: &str) -> Value {
        pilot(&["element", &self.pid().to_string(), id])
    }

    /// Tous les textes sous l'élément `id`.
    pub(crate) fn texts(&self, id: &str) -> Vec<String> {
        pilot(&["textes", &self.pid().to_string(), id])["textes"]
            .as_array()
            .expect("liste des textes")
            .iter()
            .filter_map(|text| text.as_str().map(str::to_owned))
            .collect()
    }

    /// Chaque élément sous l'élément `id`, dans l'ordre de lecture de l'accessibilité.
    pub(crate) fn elements(&self, id: &str) -> Vec<AxElement> {
        let reply = pilot(&["elements", &self.pid().to_string(), id]);
        assert_eq!(reply["trouve"], true, "élément {id} : {reply}");
        serde_json::from_value(reply["elements"].clone()).expect("éléments lisibles")
    }

    /// Le cadre de la fenêtre « Panneau d'écoute ».
    pub(crate) fn panel_frame(&self) -> Frame {
        let panel = self.element(LISTENING_PANEL);
        assert_eq!(panel["trouve"], true, "fenêtre « Panneau d'écoute »");
        Frame::of(&panel["cadre"])
    }

    /// Suit les annonces d'accessibilité de l'application pendant `ms` au plus ; rend une fois le pilote à l'écoute.
    pub(crate) fn listen_for_announcement(&self, ms: u64) -> AnnouncementWatch {
        let mut child = Command::new(env!("VOX_PILOTE"))
            .args(["ecouter-annonce", &self.pid().to_string(), &ms.to_string()])
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("vox-pilote lancé");
        let mut lines = BufReader::new(child.stdout.take().expect("sortie de vox-pilote")).lines();
        let ready: Value = serde_json::from_str(
            &lines
                .next()
                .expect("vox-pilote à l'écoute des annonces")
                .expect("ligne de vox-pilote lisible"),
        )
        .expect("une ligne JSON de vox-pilote");
        assert_eq!(ready["pret"], true, "vox-pilote à l'écoute : {ready}");
        AnnouncementWatch { child, lines }
    }

    /// Ouvre le menu de l'icône : la description de l'icône et le libellé de l'élément « dicter » ; le menu est
    /// refermé, ou l'élément choisi si `choose`.
    pub(crate) fn menu(&self, choose: bool) -> (String, String) {
        self.menu_item(MENU_DICTATE, choose)
    }

    /// Ouvre le menu de l'icône, choisit l'élément `id` et rend son libellé.
    pub(crate) fn choose(&self, id: &str) -> String {
        self.menu_item(id, true).1
    }

    /// Ouvre le menu de l'icône et presse l'élément `id` `times` fois, à `interval_ms` d'intervalle ; rend le nombre de
    /// pressions que l'accessibilité a acceptées.
    pub(crate) fn choose_times(&self, id: &str, times: u32, interval_ms: u64) -> u64 {
        let reply = pilot(&[
            "menu",
            &self.pid().to_string(),
            STATUS_ICON,
            id,
            "choisir",
            &times.to_string(),
            &interval_ms.to_string(),
        ]);
        assert_eq!(
            reply["trouve"], true,
            "icône de la barre des menus : {reply}"
        );
        reply["pressions"].as_u64().unwrap_or_default()
    }

    /// Ouvre le menu de l'icône, le parcourt par la flèche bas jusqu'à l'élément `id`, puis presse Retour.
    pub(crate) fn choose_by_keyboard(&self, id: &str) {
        let reply = pilot(&["menu-clavier", &self.pid().to_string(), STATUS_ICON, id]);
        assert_eq!(
            reply["atteint"], id,
            "élément atteint par le clavier : {reply}"
        );
    }

    /// Ouvre le menu de l'icône, lit tous ses éléments dans l'ordre, puis le referme.
    pub(crate) fn menu_entries(&self) -> Vec<MenuEntry> {
        let reply = pilot(&["menu-elements", &self.pid().to_string(), STATUS_ICON]);
        assert_eq!(
            reply["trouve"], true,
            "icône de la barre des menus : {reply}"
        );
        serde_json::from_value(reply["elements"].clone()).expect("éléments du menu lisibles")
    }

    /// Comme `menu`, pour l'élément `id`.
    fn menu_item(&self, id: &str, choose: bool) -> (String, String) {
        let pid = self.pid().to_string();
        let mut args = vec!["menu", &pid, STATUS_ICON, id];
        if choose {
            args.push("choisir");
        }
        let reply = pilot(&args);
        assert_eq!(
            reply["trouve"], true,
            "icône de la barre des menus : {reply}"
        );
        let text = |key: &str| reply[key].as_str().unwrap_or_default().to_owned();
        (text("description"), text("libelle"))
    }
}

impl Drop for App {
    fn drop(&mut self) {
        // Arrêt de l'application d'essai : elle ne survit jamais au test ; déjà finie, il n'y a rien à arrêter.
        if let Some(child) = &mut self.child {
            child.kill().ok();
            child.wait().ok();
        }
    }
}

/// Le pilote à l'écoute des annonces d'accessibilité d'une application.
#[derive(Debug)]
pub(crate) struct AnnouncementWatch {
    child: Child,
    lines: std::io::Lines<BufReader<std::process::ChildStdout>>,
}

impl AnnouncementWatch {
    /// La première annonce entendue, ou `None` si aucune n'est venue dans le délai donné au pilote.
    pub(crate) fn first(mut self) -> Option<String> {
        let reply: Value = serde_json::from_str(
            &self
                .lines
                .next()
                .expect("réponse de vox-pilote")
                .expect("ligne de vox-pilote lisible"),
        )
        .expect("une ligne JSON de vox-pilote");
        let status = self.child.wait().expect("fin de vox-pilote");
        assert!(status.success(), "vox-pilote en échec : {status}");
        reply["annonce"].as_str().map(str::to_owned)
    }
}

/// Niveaux des fenêtres à l'écran du processus `pid`, avec leur cadre.
pub(crate) fn window_levels(pid: u32) -> Vec<(i64, Frame)> {
    pilot(&["niveaux", &pid.to_string()])["fenetres"]
        .as_array()
        .expect("liste des fenêtres")
        .iter()
        .map(|window| {
            (
                window["niveau"].as_i64().expect("niveau de fenêtre"),
                Frame::of(&window["cadre"]),
            )
        })
        .collect()
}
