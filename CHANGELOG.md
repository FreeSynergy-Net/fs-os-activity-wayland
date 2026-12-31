# Changelog

## Unreleased

- Changed (never released): the crate of the screen part is named `fs-os-activity-wayland`, the root crate carries the repo name; it was `fs-os-wayland-screen` while it lived on a branch only. Requires `fs-core-os` 0.2.0 from the registry.

- New crate `fs-os-activity-wayland` (AI-written, Claude Sonnet 5.5; security class): `WaylandScreen` implements `fs_core_os::ScreenPart` for a whole screen through the desktop portal Screenshot (`interactive = true`, foreign crate `ashpd` unchanged). The portal's dialog is the consent (`SystemDialog`); a cancel is `Refused(not-trusted)`, no portal `Away(no-screen)`. The picture file is made canonical and must lie in an expected place (the portal document store, the cache folder, the Pictures folder as `user-dirs.dirs` names it; a place as wide as `/` or the home folder is left out), is opened below that folder by `openat2` with no link on the way, must be a regular file of this user within the size bound, and is decoded by `png` to RGBA8 `Pixels` (over the pixel bound: `TooLarge`). The part never deletes a file. One slot is reserved before the portal is asked and holds the URI with the time its proof runs out: a second consent while the dialog is open or the URI waits is `Refused(busy)`, a URI whose proof ran out is dropped. Own windows are not offered (`ways().window` is false). Linux only (an empty crate elsewhere).
- The placeholder `scaffold.toml` is removed (the first `Cargo.toml` is here).
