//! `SystemClock`, adaptateur du port de l'horloge.

use application::ports::Clock;
use infrastructure::system_clock::SystemClock;
use std::time::Duration;

#[test]
fn waiting_moves_the_clock_forward_by_at_least_the_wait() {
    let clock = SystemClock::new();
    let before = clock.now();
    clock.wait(Duration::from_millis(50));
    let elapsed = clock.now().since(before);
    assert!(elapsed >= Duration::from_millis(50), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");
}
