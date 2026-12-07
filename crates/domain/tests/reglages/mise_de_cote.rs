//! Nom d'un fichier des réglages mis de côté (ontologie, « Fichier des réglages ») : heure du lancement, puis `-2`,
//! `-3`… si ce nom existe déjà.

use domain::settings::{
    LocalDateTime, SETTINGS_FILE_MAX_BYTES, SETTINGS_SET_ASIDE_ATTEMPTS, SetAsideName,
};

const LAUNCH: LocalDateTime = LocalDateTime {
    year: 2026,
    month: 12,
    day: 7,
    hour: 14,
    minute: 3,
    second: 5,
};

// @spec reglages.lire-un-fichier-illisible.abime
#[test]
fn the_set_aside_name_carries_the_launch_time() {
    assert_eq!(
        SetAsideName::new(LAUNCH, 1).as_str(),
        "reglages.illisible-20261207-140305"
    );
}

#[test]
fn every_part_of_the_time_is_written_on_two_digits() {
    let morning = LocalDateTime {
        year: 2026,
        month: 1,
        day: 8,
        hour: 9,
        minute: 15,
        second: 0,
    };

    assert_eq!(
        SetAsideName::new(morning, 1).as_str(),
        "reglages.illisible-20260108-091500"
    );
}

#[test]
fn the_following_attempts_take_a_number() {
    assert_eq!(
        SetAsideName::new(LAUNCH, 2).as_str(),
        "reglages.illisible-20261207-140305-2"
    );
    assert_eq!(
        SetAsideName::new(LAUNCH, SETTINGS_SET_ASIDE_ATTEMPTS).as_str(),
        "reglages.illisible-20261207-140305-99"
    );
}

#[test]
fn the_limits_are_those_of_the_specification() {
    assert_eq!(SETTINGS_FILE_MAX_BYTES, 1_000_000);
    assert_eq!(SETTINGS_SET_ASIDE_ATTEMPTS, 99);
}
