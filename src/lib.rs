//! The screen part of the Linux family on Wayland.
//!
//! Pattern: Adapter + Port - `WaylandScreen` implements the contract's `ScreenPart` over a `Portal` (the desktop's screenshot service) and
//! the checked reading of the picture file. It owns no node: the Linux node returns it from `Node::screen()`. Own windows are not taken here
//! (the engine renders them itself), so `ways()` offers a whole screen only. Safe code only; Linux only (an empty crate elsewhere).
#![cfg(target_os = "linux")]

mod ashpd_portal;
mod picture;
mod places;
mod portal;
mod screen;

pub use ashpd_portal::DesktopPortal;
pub use picture::{MAX_FILE_BYTES, read_picture};
pub use places::{Places, path_of_uri, pictures_from_user_dirs};
pub use portal::{Portal, PortalError};
pub use screen::{Clock, WaylandScreen};
