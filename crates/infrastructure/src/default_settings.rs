//! `DefaultSettings`, adaptateur du port des réglages : rend les réglages par défaut tant que la fonction Réglages,
//! qui décidera du format du fichier, n'existe pas.

use application::ports::SettingsStore;
use domain::settings::Settings;

/// Les réglages par défaut : aucun bip, micro de macOS, langue de dictée du Mac.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultSettings;

impl SettingsStore for DefaultSettings {
    fn load(&self) -> Settings {
        Settings::default()
    }
}
