# fs-os-activity-wayland

An adapter that tells the rest module whether the person is active or idle on Linux with Wayland, and whether a presentation or call is running. It answers only "active", "idle since" and "presenting / in a call / fullscreen": no keystrokes, no content, no window titles, no program names.

## Status

The first code is the screen part of the Linux family (below). The idle and presence adapter is not built yet; its idea and the open items are in CHECKLIST.md.

## Screen part (crate `fs-os-activity-wayland`)

The screen part of the Linux family on Wayland (`fs_core_os::ScreenPart`): a whole screen through the desktop portal `org.freedesktop.portal.Screenshot` with `interactive = true`. The portal's own dialog is the person's consent (`ConsentKind::SystemDialog`). The picture file the portal names is opened below its expected folder with `openat2` (no link on the way), checked on the open file (regular, owned by this user, size capped), decoded to RGBA8 pixels, and never deleted.

Own windows are not taken here: our engine renders them itself. The Linux node (`fs-os-linux`) composes this part through `Node::screen()`; this crate owns no node. Safe code only. Linux only (an empty crate elsewhere).

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
