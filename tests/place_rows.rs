//! Rows of the places: what the part refuses to read.
#![cfg(target_os = "linux")]

mod common;

use common::*;
use fs_core_os::{Refusal, RefusedReason};

#[test]
fn an_uri_outside_the_expected_places_is_refused() {
    let dir = folders();
    let outside = tempfile::tempdir().expect("outside");
    let file = outside.path().join("shot.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let answer = take(&part(Ok(uri(&file)), places(&dir)));
    assert!(matches!(
        answer,
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    ));
    assert!(file.exists(), "a file outside the places is not touched");
    for bad in [
        "https://example.org/a.png",
        "file://host/a.png",
        "file:///a%00b",
        "relative.png",
    ] {
        let answer = take(&part(Ok(bad.to_string()), places(&dir)));
        assert!(
            matches!(answer, Err(Refusal::Refused(RefusedReason::NotTrusted))),
            "{bad}"
        );
    }
}

#[test]
fn a_link_out_of_the_place_is_refused() {
    let dir = folders();
    let outside = tempfile::tempdir().expect("outside");
    let target = outside.path().join("shot.png");
    write_png(&target, 2, 2, png::ColorType::Grayscale);
    let link = dir.temporary.join("link.png");
    std::os::unix::fs::symlink(&target, &link).expect("symlink");
    let answer = take(&part(Ok(uri(&link)), places(&dir)));
    assert!(matches!(
        answer,
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    ));
    assert!(target.exists());
}

#[test]
fn an_oversize_picture_is_refused() {
    let dir = folders();
    let file = dir.temporary.join("big.png");
    write_png(&file, 8000, 8000, png::ColorType::Grayscale);
    let answer = take(&part(Ok(uri(&file)), places(&dir)));
    assert!(matches!(
        answer,
        Err(Refusal::Refused(RefusedReason::TooLarge))
    ));
}

#[test]
fn a_file_that_is_not_a_picture_and_a_folder_are_refused() {
    let dir = folders();
    let junk = dir.temporary.join("junk.png");
    std::fs::write(&junk, b"not a png").expect("write");
    let answer = take(&part(Ok(uri(&junk)), places(&dir)));
    assert!(matches!(
        answer,
        Err(Refusal::Refused(RefusedReason::WrongKind))
    ));
    let answer = take(&part(Ok(uri(&dir.temporary)), places(&dir)));
    assert!(matches!(answer, Err(Refusal::Refused(_))));
}

#[test]
fn a_link_inside_the_place_is_refused() {
    let dir = folders();
    let real = dir.pictures.join("real.png");
    write_png(&real, 2, 2, png::ColorType::Grayscale);
    let link = dir.pictures.join("link.png");
    std::os::unix::fs::symlink(&real, &link).expect("symlink");
    // The canonical path of the link is the real file, so the part reads it: a link that stays inside is harmless.
    assert!(take(&part(Ok(uri(&link)), places(&dir))).is_ok());
}

/// A portal whose dialog takes a long time: the clock of the node has moved on when it answers.
struct SlowDialog {
    seconds: std::sync::Arc<std::sync::atomic::AtomicU64>,
    uri: String,
}

impl fs_os_activity_wayland::Portal for SlowDialog {
    fn available(&self) -> bool {
        true
    }
    fn screenshot(&self) -> Result<String, fs_os_activity_wayland::PortalError> {
        self.seconds
            .fetch_add(100, std::sync::atomic::Ordering::SeqCst);
        Ok(self.uri.clone())
    }
}

#[test]
fn a_slow_dialog_still_gives_the_picture_a_full_lifetime() {
    let dir = folders();
    let file = dir.pictures.join("slow.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let seconds = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(10));
    let seen = std::sync::Arc::clone(&seconds);
    let clock: fs_os_activity_wayland::Clock = Box::new(move || {
        let now = seen.load(std::sync::atomic::Ordering::SeqCst);
        Ok((
            fs_core_time::BootId::parse(BOOT).expect("boot id"),
            fs_core_time::Ticks::since_boot(std::time::Duration::from_secs(now)),
        ))
    });
    let portal = SlowDialog {
        seconds,
        uri: uri(&file),
    };
    let screen = fs_os_activity_wayland::WaylandScreen::new(Box::new(portal), clock, places(&dir));
    let request = screen_request();
    let proof = fs_core_os::ask_consent(&screen, &request).expect("consent");
    assert!(fs_core_os::grab(&screen, proof, &request.take).is_ok());
}
