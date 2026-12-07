//! `DefaultSettings`, adaptateur provisoire du port du fichier des réglages : aucun fichier, rien n'est écrit, tant que
//! l'adaptateur du fichier (`JsonSettingsFile`, étape 8 du changement `reglages`) n'existe pas.

use application::ports::{SettingsFileError, SettingsStore};
use domain::settings::{LocalDateTime, SetAsideName, Settings, SettingsRead};

/// Aucun fichier des réglages : les réglages par défaut s'appliquent, et aucun changement n'est enregistré.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultSettings;

impl SettingsStore for DefaultSettings {
    fn read(&mut self) -> SettingsRead {
        SettingsRead::Missing
    }

    fn set_aside(&mut self, _at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        Err(SettingsFileError)
    }

    fn write(&mut self, _settings: &Settings) -> Result<(), SettingsFileError> {
        Err(SettingsFileError)
    }
}
