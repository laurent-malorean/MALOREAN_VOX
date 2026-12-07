//! `SystemClock`, adaptateur du port de l'horloge : seul endroit du code qui lit l'heure. L'heure locale (à la seconde,
//! pour nommer un fichier des réglages mis de côté) est lue par `/bin/date`, qui connaît le fuseau du Mac.

use application::ports::{Clock, Moment};
use domain::settings::LocalDateTime;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

/// Programme qui donne l'heure locale.
const DATE_PROGRAM: &str = "/bin/date";
/// Format demandé à `/bin/date` : `AAAAMMJJHHMMSS`.
const DATE_FORMAT: &str = "+%Y%m%d%H%M%S";
/// Attente maximale de la réponse de `/bin/date`.
const DATE_TIMEOUT: Duration = Duration::from_secs(2);
/// Taille maximale lue de la réponse : la date, sa fin de ligne, et de quoi voir qu'elle est trop longue.
const DATE_MAX_BYTES: u64 = 64;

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

    /// Lue par `/bin/date`, une fois par mise de côté d'un fichier des réglages illisible.
    fn local_now(&self) -> Option<LocalDateTime> {
        local_time_from(Path::new(DATE_PROGRAM), &[DATE_FORMAT], DATE_TIMEOUT)
    }
}

/// L'heure locale que donne `program` lancé avec `args` (sortie `AAAAMMJJHHMMSS`), attendue au plus `timeout` ;
/// `None` si le programme manque, ne répond pas à temps ou répond autre chose.
#[must_use]
pub fn local_time_from(program: &Path, args: &[&str], timeout: Duration) -> Option<LocalDateTime> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let (sender, reply) = channel();
    if let Some(stdout) = child.stdout.take() {
        thread::spawn(move || {
            let mut text = String::new();
            let read = stdout.take(DATE_MAX_BYTES).read_to_string(&mut text);
            // Personne n'attend plus une réponse arrivée après l'échéance : elle est perdue.
            match sender.send(read.map(|_| text)) {
                Ok(()) | Err(_) => {}
            }
        });
    }
    let text = reply.recv_timeout(timeout).ok().and_then(Result::ok);
    // Réponse lue ou échéance passée : arrêté s'il tourne encore ; un programme déjà terminé ne peut plus l'être, et
    // son attente rend aussitôt son état.
    child.kill().ok();
    child.wait().ok();
    parse_local_date_time(&text?)
}

/// L'heure locale écrite `AAAAMMJJHHMMSS` (fin de ligne permise) ; `None` pour tout autre texte ou une valeur hors
/// de son domaine (mois 1 à 12, jour 1 à 31, heure 0 à 23, minute et seconde 0 à 59).
#[must_use]
pub fn parse_local_date_time(text: &str) -> Option<LocalDateTime> {
    let digits = text.strip_suffix('\n').unwrap_or(text);
    if digits.len() != 14 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let part = |range: std::ops::Range<usize>| digits.get(range)?.parse::<u16>().ok();
    let small = |range| part(range).and_then(|value| u8::try_from(value).ok());
    let at = LocalDateTime {
        year: part(0..4)?,
        month: small(4..6)?,
        day: small(6..8)?,
        hour: small(8..10)?,
        minute: small(10..12)?,
        second: small(12..14)?,
    };
    let valid = (1..=12).contains(&at.month)
        && (1..=31).contains(&at.day)
        && at.hour < 24
        && at.minute < 60
        && at.second < 60;
    valid.then_some(at)
}
