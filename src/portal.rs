//! The portal port: asks the desktop for one interactive screenshot and answers the URI of the picture file.
//!
//! Pattern: Port (Hexagonal) - the part knows only this trait; the real adapter talks to the desktop portal, the rows use a scripted one.

/// Why the portal gave no picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortalError {
    /// The person closed or refused the portal's dialog.
    Cancelled,
    /// There is no portal on this desktop (no session bus, no portal service, no Screenshot interface).
    NoPortal,
    /// The portal answered something the part cannot use.
    Failed,
}

/// The desktop's screenshot service.
pub trait Portal: Send + Sync {
    /// Whether a Wayland session is there at all (a cheap look, no dialog).
    fn available(&self) -> bool;

    /// Asks for one screenshot with the portal's own dialog and answers the `file://` URI of the picture.
    ///
    /// # Errors
    /// `Cancelled` when the person says no, `NoPortal` without a portal, `Failed` for any other answer.
    fn screenshot(&self) -> Result<String, PortalError>;
}
