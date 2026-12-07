//! Instants de l'horloge : un délai ajouté à un instant.

use domain::time::Moment;
use std::time::Duration;

#[test]
fn an_instant_after_a_delay_adds_the_delay_in_milliseconds() {
    assert_eq!(
        Moment::from_millis(1_500).after(Duration::from_secs(30)),
        Moment::from_millis(31_500)
    );
}

#[test]
fn an_instant_after_an_endless_delay_stays_at_the_last_instant() {
    assert_eq!(
        Moment::from_millis(1_500).after(Duration::MAX),
        Moment::from_millis(u64::MAX)
    );
    assert_eq!(
        Moment::from_millis(u64::MAX - 1).after(Duration::from_millis(5)),
        Moment::from_millis(u64::MAX)
    );
}

#[test]
fn an_instant_gives_back_its_milliseconds_and_the_time_elapsed_since_an_earlier_one() {
    assert_eq!(Moment::from_millis(1_500).as_millis(), 1_500);
    assert_eq!(
        Moment::from_millis(1_500).since(Moment::from_millis(1_000)),
        Duration::from_millis(500)
    );
    assert_eq!(
        Moment::from_millis(1_000).since(Moment::from_millis(1_500)),
        Duration::ZERO
    );
}
