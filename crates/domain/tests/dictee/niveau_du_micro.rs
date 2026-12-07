//! Niveau du micro : de 0 à 1, hors bornes ramené à la borne la plus proche.

use domain::dictation::MicLevel;

// @spec dictee.montrer-l-ecoute.niveau-hors-bornes
#[test]
fn a_level_out_of_bounds_is_brought_back_to_the_nearest_bound() {
    assert!((MicLevel::new(1.7).value() - 1.0).abs() < f32::EPSILON);
    assert!(MicLevel::new(-0.2).value().abs() < f32::EPSILON);
}

#[test]
fn a_level_within_bounds_is_kept_and_an_unreadable_one_is_zero() {
    assert!((MicLevel::new(0.4).value() - 0.4).abs() < f32::EPSILON);
    assert!((MicLevel::new(1.0).value() - 1.0).abs() < f32::EPSILON);
    assert!(MicLevel::new(0.0).value().abs() < f32::EPSILON);
    assert!(MicLevel::new(f32::NAN).value().abs() < f32::EPSILON);
}
