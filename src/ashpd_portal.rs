//! The real portal adapter over `ashpd` (the foreign portal client, used unchanged) on a small current-thread runtime of its own.
//!
//! Pattern: Adapter - one blocking call from the part; the runtime lives only for that call.

use crate::portal::{Portal, PortalError};

/// The desktop portal over the session bus.
#[derive(Clone, Copy, Debug, Default)]
pub struct DesktopPortal;

impl Portal for DesktopPortal {
    fn available(&self) -> bool {
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
    }

    fn screenshot(&self) -> Result<String, PortalError> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| PortalError::Failed)?;
        runtime.block_on(async {
            let request = ashpd::desktop::screenshot::Screenshot::request()
                .interactive(true)
                .modal(true)
                .send()
                .await
                .map_err(|error| map_error(&error))?;
            let answer = request.response().map_err(|error| map_error(&error))?;
            Ok(answer.uri().to_string())
        })
    }
}

fn map_error(error: &ashpd::Error) -> PortalError {
    match error {
        ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled) => PortalError::Cancelled,
        ashpd::Error::PortalNotFound(_) | ashpd::Error::Zbus(_) => PortalError::NoPortal,
        _ => PortalError::Failed,
    }
}
