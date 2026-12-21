# Checklist: fs-os-activity-wayland

Idea: one adapter per operating system behind the shared activity source interface; this one covers Linux with Wayland.

These are the open items for this repo.

- [ ] Candidate crates: `wayland-protocols` 0.32.13 (MIT, has the `ext_idle_notify` client side) and `ashpd` 0.14.3 (MIT) for the portal inhibit state; no ready crate for the ScreenSaver inhibit state was found.
- [ ] RB-2: adapter over the Wayland `ext-idle-notify-v1` protocol (check for an existing client crate first) plus the freedesktop ScreenSaver / portal inhibit state for "presenting"; implements the activity source interface of fs-kernel-interfaces (RB-1) and runs its conformance kit; the answer carries only active / idle since / presenting flags.
- [ ] Windows job: this package is Linux-only. Keep the Windows job green by making the crate compile on Windows too (platform-specific code behind `cfg(target_os = "linux")`, an unavailable-source answer elsewhere), not by leaving the package out of the Windows check: only the user may decide to leave a package out, with the reason written next to the setting.
- [ ] RB-0: survey of the idle crates and signals (compositors that lack the protocol answer "unavailable", never a guess).
- [ ] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml`.

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Choose crates for the Wayland adapter · Candidates wayland-protocols (ext_idle_notify) and ashpd for the portal inhibit state; no ready crate for ScreenSaver inhibit
- [ ] 21.12. RB-0: survey of idle crates and signals · Compositors without the protocol answer unavailable, never a guess
- [ ] 21.12. RB-2: Wayland idle and presenting adapter · Over ext-idle-notify-v1 plus ScreenSaver or portal inhibit for presenting; implements the activity source interface and its conformance kit
- [ ] 21.12. Remove the placeholder scaffold.toml
