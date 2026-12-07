//! `SystemLaunchAtLogin` : l'état de l'inscription au lancement à l'ouverture de session, lu auprès de macOS
//! (`SMAppService.mainApp`) et traduit dans les mots du domaine. Aucun test n'inscrit ni ne retire quoi que ce soit :
//! l'inscription réelle se vérifie à l'ouverture de session (plan de test, vérifications manuelles).

use application::ports::LaunchAtLoginService;
use domain::settings::{LaunchAtLogin, LoginItemStatus};
use macos::launch_at_login::{SystemLaunchAtLogin, login_item_status};
use objc2_service_management::SMAppServiceStatus;

#[test]
fn each_status_of_macos_is_read_as_the_login_item_status() {
    assert_eq!(
        login_item_status(SMAppServiceStatus::Enabled),
        LoginItemStatus::Registered
    );
    assert_eq!(
        login_item_status(SMAppServiceStatus::NotRegistered),
        LoginItemStatus::NotRegistered
    );
    assert_eq!(
        login_item_status(SMAppServiceStatus::RequiresApproval),
        LoginItemStatus::RequiresApproval
    );
    assert_eq!(
        login_item_status(SMAppServiceStatus::NotFound),
        LoginItemStatus::NotFound
    );
}

#[test]
fn an_unknown_status_counts_as_not_registered() {
    assert_eq!(
        login_item_status(SMAppServiceStatus(42)),
        LoginItemStatus::NotRegistered
    );
}

#[test]
fn the_test_program_is_never_said_registered_by_macos() {
    // Le programme de test n'est pas une application inscrite : macOS ne peut pas le dire inscrit. La lecture ne
    // demande rien à l'utilisateur.
    let status = SystemLaunchAtLogin.status();

    assert_ne!(status, LoginItemStatus::Registered);
    assert_eq!(LaunchAtLogin::from_status(status), LaunchAtLogin::Off);
}
