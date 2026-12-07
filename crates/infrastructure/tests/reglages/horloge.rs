//! `SystemClock::local_now` : l'heure locale du Mac, lue par `/bin/date`, pour nommer un fichier mis de côté.

use application::ports::Clock;
use domain::settings::LocalDateTime;
use infrastructure::system_clock::{SystemClock, local_time_from, parse_local_date_time};
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn the_local_time_of_the_mac_is_read() {
    let first = SystemClock::new().local_now().expect("heure locale lue");
    let second = SystemClock::new().local_now().expect("heure locale relue");

    assert!(first.year >= 2026, "{first:?}");
    let as_tuple = |t: LocalDateTime| (t.year, t.month, t.day, t.hour, t.minute, t.second);
    assert!(
        as_tuple(first) <= as_tuple(second),
        "{first:?} puis {second:?}"
    );
}

#[test]
fn the_text_of_date_is_read_digit_by_digit() {
    assert_eq!(
        parse_local_date_time("20261207140305\n"),
        Some(LocalDateTime {
            year: 2026,
            month: 12,
            day: 7,
            hour: 14,
            minute: 3,
            second: 5,
        })
    );
    assert_eq!(
        parse_local_date_time("20261231235959"),
        Some(LocalDateTime {
            year: 2026,
            month: 12,
            day: 31,
            hour: 23,
            minute: 59,
            second: 59,
        })
    );
}

#[test]
fn a_text_that_is_not_a_local_time_gives_none() {
    for text in [
        "",
        "2026120714030",
        "202612071403055",
        "2026120714030a",
        "+%Y%m%d%H%M%S",
        "20261307140305",
        "20260007140305",
        "20261232140305",
        "20261200140305",
        "20261207240305",
        "20261207146005",
        "20261207140360",
    ] {
        assert_eq!(parse_local_date_time(text), None, "{text:?}");
    }
}

#[test]
fn a_missing_program_gives_no_local_time() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/programme-absent");
    assert_eq!(local_time_from(&missing, &[], Duration::from_secs(2)), None);
}

#[test]
fn a_program_that_answers_something_else_gives_no_local_time() {
    assert_eq!(
        local_time_from(
            Path::new("/bin/echo"),
            &["pas une heure"],
            Duration::from_secs(2)
        ),
        None
    );
}

#[test]
fn a_silent_program_is_given_up_after_the_wait() {
    // exception: clippy::disallowed_methods — mesure de la durée réelle d'une attente bornée — revoir: 2027-03-01
    #[expect(
        clippy::disallowed_methods,
        reason = "mesure de la durée réelle de l'attente"
    )]
    let start = Instant::now();

    let read = local_time_from(Path::new("/bin/sleep"), &["5"], Duration::from_millis(100));

    assert_eq!(read, None);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
}
