//! Lancement à l'ouverture de session : sa seule source est macOS (ontologie, « Lancement à l'ouverture de
//! session »).

use domain::settings::{LaunchAtLogin, LoginItemStatus};

// @spec reglages.lancer-a-l-ouverture-de-session.defaut
#[test]
fn launch_at_login_is_off_by_default_and_while_macos_says_not_registered() {
    assert_eq!(LaunchAtLogin::default(), LaunchAtLogin::Off);
    assert_eq!(
        LaunchAtLogin::from_status(LoginItemStatus::NotRegistered),
        LaunchAtLogin::Off
    );
}

#[test]
fn only_a_registered_application_launches_at_login() {
    assert_eq!(
        LaunchAtLogin::from_status(LoginItemStatus::Registered),
        LaunchAtLogin::On
    );
    for status in [LoginItemStatus::RequiresApproval, LoginItemStatus::NotFound] {
        assert_eq!(
            LaunchAtLogin::from_status(status),
            LaunchAtLogin::Off,
            "{status:?} compte comme non inscrit"
        );
    }
}
