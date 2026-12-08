//! L'accueil : ce qu'il montre, son ouverture au lancement, le suivi des autorisations et la garde des clics.
//! Le cas d'usage `Welcome` applique ces décisions ; la fenêtre ne fait que montrer la vue et poster les clics.

use crate::permission::{AccessibilityState, PermissionState, Permissions, may_dictate};
use crate::shortcut::DictationShortcut;
use crate::time::Moment;
use std::time::Duration;

/// Intervalle entre deux interrogations de macOS tant qu'une autorisation manque.
pub const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Un second clic sur le même bouton moins de `CLICK_GUARD` après le dernier retenu est ignoré.
pub const CLICK_GUARD: Duration = Duration::from_secs(1);

/// « Déjà autorisé » : l'autorisation accessibilité a-t-elle déjà été vue accordée une fois ?
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AccessibilityHistory {
    /// Jamais vue accordée (champ absent, `false` ou mal formé).
    #[default]
    NeverGranted,
    /// Vue accordée au moins une fois ; jamais effacé.
    GrantedBefore,
}

/// État d'une ligne de l'accueil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowState {
    /// « accordée ».
    Granted,
    /// « non accordée » : jamais demandée ou refusée.
    NotGranted,
}

/// Bouton d'une ligne de l'accueil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeButton {
    /// « Autoriser le micro » : demande d'accès au micro.
    AskMicrophone,
    /// « Ouvrir les réglages du micro ».
    OpenMicrophoneSettings,
    /// « Ouvrir les réglages d'accessibilité ».
    OpenAccessibilitySettings,
}

/// Page « Confidentialité et sécurité » des Réglages système.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemSettingsPage {
    /// « Micro ».
    Microphone,
    /// « Accessibilité ».
    Accessibility,
}

impl WelcomeButton {
    /// La page des Réglages système qu'ouvre ce bouton ; aucune pour la demande d'accès au micro.
    #[must_use]
    pub const fn page(self) -> Option<SystemSettingsPage> {
        match self {
            Self::AskMicrophone => None,
            Self::OpenMicrophoneSettings => Some(SystemSettingsPage::Microphone),
            Self::OpenAccessibilitySettings => Some(SystemSettingsPage::Accessibility),
        }
    }
}

/// Une ligne de l'accueil : l'état de l'autorisation et, si elle n'est pas accordée, son bouton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionRow {
    /// État montré.
    pub state: RowState,
    /// Bouton de la ligne ; aucun quand l'autorisation est accordée.
    pub button: Option<WelcomeButton>,
}

impl PermissionRow {
    const GRANTED: Self = Self {
        state: RowState::Granted,
        button: None,
    };

    const fn not_granted(button: WelcomeButton) -> Self {
        Self {
            state: RowState::NotGranted,
            button: Some(button),
        }
    }
}

/// Message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewVersionNotice {
    /// Absent.
    Hidden,
    /// Montré dans la ligne de l'accessibilité.
    Shown,
}

/// Ligne de conclusion de l'accueil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conclusion {
    /// Vide tant qu'une autorisation manque.
    Empty,
    /// « Tout est prêt : tapotez <touche> pour dicter. » (touche seule).
    Tap(DictationShortcut),
    /// « Tout est prêt : pressez <raccourci> pour dicter. » (touche de fonction ou combinaison).
    Press(DictationShortcut),
}

/// Ce que montre la section « Autorisations » des Réglages : les deux lignes et le message de nouvelle version (sous
/// la ligne de l'accessibilité). Les mêmes lignes que l'accueil : `welcome_view` reprend ce que calcule
/// `permissions_section`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionsSection {
    /// Ligne du micro.
    pub microphone: PermissionRow,
    /// Ligne de l'accessibilité.
    pub accessibility: PermissionRow,
    /// Message de nouvelle version.
    pub new_version: NewVersionNotice,
}

impl PermissionsSection {
    /// Vrai si l'une des lignes montre `button`.
    #[must_use]
    pub fn shows(&self, button: WelcomeButton) -> bool {
        self.microphone.button == Some(button) || self.accessibility.button == Some(button)
    }
}

/// Ce que montre l'accueil. Aucun bouton par défaut ni focus : la vue n'en désigne jamais.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WelcomeView {
    /// Ligne du micro.
    pub microphone: PermissionRow,
    /// Ligne de l'accessibilité.
    pub accessibility: PermissionRow,
    /// Message de nouvelle version.
    pub new_version: NewVersionNotice,
    /// Conclusion.
    pub conclusion: Conclusion,
}

impl WelcomeView {
    /// Vrai si l'une des lignes montre `button`.
    #[must_use]
    pub fn shows(&self, button: WelcomeButton) -> bool {
        self.section().shows(button)
    }

    /// La section « Autorisations » des Réglages : les lignes et le message de cette vue.
    #[must_use]
    pub const fn section(&self) -> PermissionsSection {
        PermissionsSection {
            microphone: self.microphone,
            accessibility: self.accessibility,
            new_version: self.new_version,
        }
    }
}

/// Ce que montre la section « Autorisations » pour `permissions` et `history` : seule implémentation du calcul des
/// lignes, de leurs boutons et du message de nouvelle version.
#[must_use]
pub fn permissions_section(
    permissions: &Permissions,
    history: AccessibilityHistory,
) -> PermissionsSection {
    let microphone = match permissions.microphone {
        PermissionState::Granted => PermissionRow::GRANTED,
        PermissionState::NeverAsked => PermissionRow::not_granted(WelcomeButton::AskMicrophone),
        PermissionState::Refused => {
            PermissionRow::not_granted(WelcomeButton::OpenMicrophoneSettings)
        }
    };
    let accessibility_granted = permissions.accessibility == AccessibilityState::Granted;
    let accessibility = if accessibility_granted {
        PermissionRow::GRANTED
    } else {
        PermissionRow::not_granted(WelcomeButton::OpenAccessibilitySettings)
    };
    let new_version = if history == AccessibilityHistory::GrantedBefore && !accessibility_granted {
        NewVersionNotice::Shown
    } else {
        NewVersionNotice::Hidden
    };
    PermissionsSection {
        microphone,
        accessibility,
        new_version,
    }
}

/// Ce que montre l'accueil pour `permissions`, `history` et le raccourci de dictée en vigueur `shortcut`.
#[must_use]
pub fn welcome_view(
    permissions: &Permissions,
    history: AccessibilityHistory,
    shortcut: &DictationShortcut,
) -> WelcomeView {
    let section = permissions_section(permissions, history);
    let conclusion = if !may_dictate(permissions) {
        Conclusion::Empty
    } else if matches!(shortcut, DictationShortcut::Tap(_)) {
        Conclusion::Tap(*shortcut)
    } else {
        Conclusion::Press(*shortcut)
    };
    WelcomeView {
        microphone: section.microphone,
        accessibility: section.accessibility,
        new_version: section.new_version,
        conclusion,
    }
}

/// L'accueil s'ouvre au lancement quand une autorisation manque.
#[must_use]
pub fn opens_at_launch(permissions: &Permissions) -> bool {
    !may_dictate(permissions)
}

/// L'écoute du clavier, vue par le suivi des autorisations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardListening {
    /// L'accessibilité n'a pas encore été vue accordée.
    WaitingForAccessibility,
    /// Mise en route ratée, à refaire à la prochaine échéance.
    ToStart,
    /// Mise en route demandée, réponse attendue.
    Starting,
    /// En route.
    Started,
}

/// Ce que le cas d'usage doit faire après une décision du suivi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchEffect {
    /// Montrer la vue du moment (fenêtre visible seulement).
    Show,
    /// Retenir « déjà autorisé » dans le fichier des réglages.
    RememberAccessibility,
    /// Demander la mise en route de l'écoute du clavier.
    StartKeyboard,
}

/// Suivi des autorisations : interroge macOS tant qu'une autorisation manque, plus jamais dès qu'une interrogation
/// voit les deux accordées ; fait mettre en route l'écoute du clavier et retenir « déjà autorisé » quand
/// l'accessibilité est vue accordée, une seule fois ; refait une mise en route ratée à l'échéance suivante.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionWatch {
    permissions: Permissions,
    keyboard: KeyboardListening,
    next_poll: Option<Moment>,
}

impl PermissionWatch {
    /// Le suivi au lancement, avec les autorisations lues à `now`.
    #[must_use]
    pub fn at_launch(permissions: Permissions, now: Moment) -> (Self, Vec<WatchEffect>) {
        let mut watch = Self {
            permissions,
            keyboard: KeyboardListening::WaitingForAccessibility,
            next_poll: None,
        };
        let effects = watch.see_accessibility();
        watch.schedule(now);
        (watch, effects)
    }

    /// Une interrogation de macOS a lu `permissions` à `now`.
    pub fn poll(&mut self, permissions: Permissions, now: Moment) -> Vec<WatchEffect> {
        let mut effects = Vec::new();
        if permissions != self.permissions {
            effects.push(WatchEffect::Show);
        }
        self.permissions = permissions;
        effects.extend(self.see_accessibility());
        self.schedule(now);
        effects
    }

    /// La demande d'accès au micro a reçu `answer` à `now`.
    pub fn microphone_answered(
        &mut self,
        answer: PermissionState,
        now: Moment,
    ) -> Vec<WatchEffect> {
        let changed = answer != self.permissions.microphone;
        self.permissions.microphone = answer;
        self.schedule(now);
        if changed {
            vec![WatchEffect::Show]
        } else {
            Vec::new()
        }
    }

    /// La mise en route de l'écoute du clavier a réussi (`started`) ou échoué, à `now`.
    pub fn keyboard_outcome(&mut self, started: bool, now: Moment) {
        if self.keyboard == KeyboardListening::Starting {
            self.keyboard = if started {
                KeyboardListening::Started
            } else {
                KeyboardListening::ToStart
            };
        }
        if self.next_poll.is_none() {
            self.schedule(now);
        }
    }

    /// L'échéance est atteinte à `now` : refait une mise en route ratée, sans lire les autorisations.
    pub fn tick(&mut self, now: Moment) -> Vec<WatchEffect> {
        let effects = if self.keyboard == KeyboardListening::ToStart {
            self.keyboard = KeyboardListening::Starting;
            vec![WatchEffect::StartKeyboard]
        } else {
            Vec::new()
        };
        self.schedule(now);
        effects
    }

    /// Vrai tant qu'une autorisation manque : macOS est interrogé à chaque échéance.
    #[must_use]
    pub fn reads_permissions(&self) -> bool {
        !may_dictate(&self.permissions)
    }

    /// La prochaine échéance, s'il y en a une.
    #[must_use]
    pub const fn deadline(&self) -> Option<Moment> {
        self.next_poll
    }

    /// Les autorisations vues en dernier.
    #[must_use]
    pub const fn permissions(&self) -> Permissions {
        self.permissions
    }

    /// L'accessibilité vue accordée pour la première fois : retenir « déjà autorisé », mettre en route l'écoute.
    fn see_accessibility(&mut self) -> Vec<WatchEffect> {
        if self.keyboard == KeyboardListening::WaitingForAccessibility
            && self.permissions.accessibility == AccessibilityState::Granted
        {
            self.keyboard = KeyboardListening::Starting;
            vec![
                WatchEffect::RememberAccessibility,
                WatchEffect::StartKeyboard,
            ]
        } else {
            Vec::new()
        }
    }

    /// Une échéance à `now` + `POLL_INTERVAL` tant qu'une autorisation manque ou qu'une mise en route est à refaire.
    fn schedule(&mut self, now: Moment) {
        self.next_poll = (self.reads_permissions() || self.keyboard == KeyboardListening::ToStart)
            .then(|| now.after(POLL_INTERVAL));
    }
}

/// Derniers clics retenus, par bouton.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ButtonPresses {
    last: [Option<Moment>; 3],
}

impl ButtonPresses {
    /// Vrai si le clic sur `button` à `now` est retenu.
    pub fn accept(&mut self, button: WelcomeButton, now: Moment) -> bool {
        let last = &mut self.last[button as usize];
        if last.is_some_and(|accepted| now.since(accepted) < CLICK_GUARD) {
            return false;
        }
        *last = Some(now);
        true
    }
}

/// Demande d'accès au micro.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MicrophoneRequest {
    /// Aucune demande en cours.
    #[default]
    Idle,
    /// Une demande attend sa réponse.
    Pending,
}

impl MicrophoneRequest {
    /// Vrai si une demande peut être faite.
    pub fn ask(&mut self) -> bool {
        let idle = *self == Self::Idle;
        *self = Self::Pending;
        idle
    }

    /// La demande en cours a reçu sa réponse.
    pub fn answered(&mut self) {
        *self = Self::Idle;
    }
}
