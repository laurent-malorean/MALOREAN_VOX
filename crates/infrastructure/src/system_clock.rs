//! `SystemClock`, adaptateur du port de l'horloge : seul endroit du code qui lit l'heure.

use application::ports::{Clock, Moment};
use domain::settings::LocalDateTime;
use std::thread;
use std::time::{Duration, Instant};

/// Horloge monotone du système, comptée depuis sa création.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    /// Une horloge qui part de zéro maintenant.
    #[must_use]
    // exception: clippy::disallowed_methods — adaptateur du port de l'horloge, seul lecteur de l'heure du système — revoir: 2027-03-01
    #[expect(clippy::disallowed_methods, reason = "adaptateur du port de l'horloge")]
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        let elapsed = self.origin.elapsed();
        Moment::from_millis(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
    }

    fn wait(&self, duration: Duration) {
        thread::sleep(duration);
    }

    /// Provisoire, jusqu'à l'étape 8 du changement `reglages` (lecture par `/bin/date`) : l'heure locale n'est pas
    /// encore lue, donc un fichier des réglages illisible n'est jamais mis de côté (il reste intact). Sans effet tant
    /// que l'application n'a pas de fichier des réglages (`DefaultSettings`).
    fn local_now(&self) -> Option<LocalDateTime> {
        None
    }
}
