//! `SystemLaunchAtLogin` : l'adaptateur du port `LaunchAtLoginService`, par `SMAppService.mainApp` (ServiceManagement).
//! Il ne fait qu'exécuter : inscrire, retirer, dire l'état. Ses appels peuvent durer ; ils sont faits sur le fil du
//! lancement à l'ouverture de session (`SwitchLaunchAtLogin`), jamais sur le fil principal.
// exception: unsafe_code — appels de ServiceManagement par objc2 (méthodes générées depuis les en-têtes d'Apple, non sûres, sans argument) — revoir: 2027-03-01
#![expect(unsafe_code, reason = "appels de ServiceManagement par objc2")]

use application::ports::{LaunchAtLoginRefused, LaunchAtLoginService};
use domain::settings::LoginItemStatus;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

/// Le lancement à l'ouverture de session de macOS, pour cette application.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemLaunchAtLogin;

/// L'état de l'inscription pour l'état que donne macOS. Un état inconnu de cette version compte comme non inscrit :
/// seule une inscription dite par macOS coche la case.
#[must_use]
pub fn login_item_status(status: SMAppServiceStatus) -> LoginItemStatus {
    match status {
        SMAppServiceStatus::Enabled => LoginItemStatus::Registered,
        SMAppServiceStatus::RequiresApproval => LoginItemStatus::RequiresApproval,
        SMAppServiceStatus::NotFound => LoginItemStatus::NotFound,
        _ => LoginItemStatus::NotRegistered,
    }
}

impl LaunchAtLoginService for SystemLaunchAtLogin {
    fn status(&self) -> LoginItemStatus {
        // SAFETY : service de l'application principale et lecture de son état, sans argument.
        login_item_status(unsafe { SMAppService::mainAppService().status() })
    }

    fn register(&self) -> Result<(), LaunchAtLoginRefused> {
        // La raison du refus (NSError) ne change rien : l'état relu ensuite décide de la case et du message.
        // SAFETY : inscription du service de l'application principale, sans argument.
        unsafe { SMAppService::mainAppService().registerAndReturnError() }
            .map_err(|_| LaunchAtLoginRefused)
    }

    fn unregister(&self) -> Result<(), LaunchAtLoginRefused> {
        // SAFETY : retrait du service de l'application principale, sans argument.
        unsafe { SMAppService::mainAppService().unregisterAndReturnError() }
            .map_err(|_| LaunchAtLoginRefused)
    }
}
