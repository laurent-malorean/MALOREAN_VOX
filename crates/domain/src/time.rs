//! Temps du domaine : instants de l'horloge, lus par le port `Clock` de l'application.

use std::time::Duration;

/// Instant de l'horloge, en millisecondes monotones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(u64);

impl Moment {
    /// L'instant `millis`.
    #[must_use]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// Le temps écoulé depuis `earlier` ; zéro si `earlier` est plus tard.
    #[must_use]
    pub const fn since(self, earlier: Self) -> Duration {
        Duration::from_millis(self.0.saturating_sub(earlier.0))
    }

    /// L'instant en millisecondes.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    /// L'instant `duration` plus tard, borné au dernier instant représentable.
    #[must_use]
    pub fn after(self, duration: Duration) -> Self {
        let millis = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        Self(self.0.saturating_add(millis))
    }
}
