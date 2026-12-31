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
- [ ] Card W1 (screen part): the Linux node (`fs-os-linux`, written by the owner of that repo) returns `WaylandScreen` from `Node::screen()` and passes its boot clock; `Places::from_environment()` is the production list.
- [ ] Card W2 (screen part, contract): `Spent` does not carry the take, so the one waiting URI is not tied to a take; two live proofs could cross. Ask the owner of fs-core-os to put the `TakeId` into `Spent` (and `pixels_of` to compare), then key the slot by take.
- [ ] Card W3 (screen part): the Windows family reaches the same contract through Windows Graphics Capture in the calls crate of fs-os-windows (card of that repo); the contract's reasons have no `Cancelled` and no `NoPortal`, so the part answers `NotTrusted` and `NoScreen`.
- [ ] Card W4 (screen part): a row against a real portal on a desktop session (not in CI).
- [ ] Card W5 (screen part): a picture file may be deleted after reading only when it is proven to be a temporary copy made for this request (a fixed portal temp folder, verified on a real desktop); never in the document store, which is a view of the person's real files. Until then nothing is deleted.
- [ ] Card W6 (screen part): `Spent` carries no take, so a take is not compared in `pixels_of`; the one waiting URI is protected by `Busy` and by the proof's expiry instead. Also a clearer refusal word than `Busy` for a second consent.
