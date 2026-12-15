//! macOS: the app's own login item, through `SMAppService.mainAppService`. As KaraokeMachine's.
//!
//! **Registered by the app itself, for the user running it.** The `.pkg` installs as root and a
//! login item belongs to one user, which is why the setup cannot do this and the first start asks
//! instead. It wants the app running from its bundle (`PM Library.app`); a bare executable from a
//! build folder has no bundle to register, and the system's refusal says so.
//!
//! **A login item takes no arguments**, so `--background` cannot travel with it. The desktop shell
//! tells a start at sign-in apart by the launch's own Apple Event instead; see `desktop/macos.rs`.
//!
//! **`SMAppService` is macOS 13 and later**, and the bundle's minimum is 11: on 11 and 12 the class
//! is not there, and sending it a message would end the process. So [`registration`] asks the
//! runtime for the class first and answers [`Registration::Unavailable`] without it.
//!
//! **`unsafe` because the bindings are**: `objc2-service-management` marks every `SMAppService`
//! method so. Each call here is a class method or a getter on the singleton it returns, with no
//! pointer of ours crossing.
#![allow(unsafe_code)]

use anyhow::anyhow;
use objc2::runtime::AnyClass;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use super::{Launch, Registration};

/// What to say on a macOS before 13.
const TOO_OLD: &str = "Starting at sign-in needs macOS 13 or later; on this Mac, add PM Library to \
                       Login Items in System Preferences, under Users & Groups.";

/// Whether this macOS has `SMAppService` at all.
fn available() -> bool {
    AnyClass::get(c"SMAppService").is_some()
}

pub fn registration() -> Registration {
    if !available() {
        return Registration::Unavailable(TOO_OLD.to_owned());
    }
    // SAFETY: a class method returning the process's own singleton, and a getter on it.
    let status = unsafe { SMAppService::mainAppService().status() };
    match status {
        SMAppServiceStatus::Enabled => Registration::On,
        SMAppServiceStatus::RequiresApproval => Registration::NeedsApproval,
        _ => Registration::Off,
    }
}

pub fn set(on: bool, _launch: &Launch) -> anyhow::Result<()> {
    if !available() {
        anyhow::bail!("{TOO_OLD}");
    }
    // SAFETY: as above.
    let service = unsafe { SMAppService::mainAppService() };
    // SAFETY: a getter.
    let status = unsafe { service.status() };
    match (on, status) {
        // Unregistering what is not registered is an error to the system and a no-op to the owner.
        (true, SMAppServiceStatus::Enabled)
        | (false, SMAppServiceStatus::NotRegistered | SMAppServiceStatus::NotFound) => {
            return Ok(());
        }
        // Registered already, and waiting on the owner: System Settings is where that changes.
        (true, SMAppServiceStatus::RequiresApproval) => {
            // SAFETY: a class method that opens a settings pane.
            unsafe { SMAppService::openSystemSettingsLoginItems() };
            return Ok(());
        }
        _ => {}
    }
    // SAFETY: both take no argument and report through the `NSError` they return.
    let result = unsafe {
        if on {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    result.map_err(|error| {
        anyhow!(
            "macOS refused the login item: {}",
            error.localizedDescription()
        )
    })
}
