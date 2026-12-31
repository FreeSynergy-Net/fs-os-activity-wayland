//! Rows of the Wayland screen part: the consent, the portal answers and the one waiting picture.
#![cfg(target_os = "linux")]

mod common;

use std::time::Duration;

use common::*;
use fs_core_os::{
    Answer, AwayReason, ConsentRequest, Refusal, RefusedReason, ScreenPart, ScreenTarget, TakeId,
    WindowId, ask_consent, grab,
};
use fs_core_time::{BootId, Ticks};
use fs_os_activity_wayland::{PortalError, WaylandScreen};

#[test]
fn a_picture_in_the_portal_store_is_read_and_never_deleted() {
    let dir = folders();
    let file = dir.temporary.join("shot.png");
    write_png(&file, 4, 3, png::ColorType::Rgb);
    let picture = take(&part(Ok(uri(&file)), places(&dir))).expect("picture");
    assert_eq!(
        (picture.pixels().width(), picture.pixels().height()),
        (4, 3)
    );
    assert_eq!(&picture.pixels().rgba()[..4], &[200, 200, 200, 255]);
    assert_eq!(picture.consent(), fs_core_os::ConsentKind::SystemDialog);
    assert!(
        file.exists(),
        "the part never deletes a file: the portal store is a view of real files"
    );
}

#[test]
fn a_picture_in_the_pictures_folder_is_read() {
    let dir = folders();
    let file = dir.pictures.join("shot.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    take(&part(Ok(uri(&file)), places(&dir))).expect("picture");
}

#[test]
fn the_person_cancels_the_dialog() {
    let dir = folders();
    let answer = take(&part(Err(PortalError::Cancelled), places(&dir)));
    assert!(matches!(
        answer,
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    ));
}

#[test]
fn no_portal_is_away_never_a_weaker_substitute() {
    let dir = folders();
    let answer = take(&part(Err(PortalError::NoPortal), places(&dir)));
    assert!(matches!(answer, Err(Refusal::Away(AwayReason::NoScreen))));
    let off = WaylandScreen::new(
        Box::new(Scripted {
            available: false,
            answer: Err(PortalError::NoPortal),
        }),
        Box::new(|| Err(Refusal::Away(AwayReason::NoScreen))),
        places(&dir),
    );
    assert!(matches!(
        off.ways(),
        Err(Refusal::Away(AwayReason::NoScreen))
    ));
}

#[test]
fn a_window_is_not_offered_here() {
    let dir = folders();
    let screen = part(Ok(String::new()), places(&dir));
    let request = ConsentRequest {
        target: ScreenTarget::Window(WindowId(1)),
        take: TakeId([1; 16]),
    };
    assert!(matches!(
        ask_consent(&screen, &request),
        Err(Refusal::Away(AwayReason::NoScreen))
    ));
}

#[test]
fn a_second_consent_is_refused_while_the_first_picture_waits() {
    let dir = folders();
    let file = dir.pictures.join("first.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let portal = ScriptedTwice::new(vec![Ok(uri(&file)), Ok(uri(&file))]);
    let screen = WaylandScreen::new(Box::new(portal), clock(), places(&dir));
    let request = screen_request();
    let proof = ask_consent(&screen, &request).expect("first consent");
    let second = ask_consent(&screen, &request);
    assert!(matches!(second, Err(Refusal::Refused(RefusedReason::Busy))));
    // The first take is not harmed by the refusal.
    assert!(grab(&screen, proof, &request.take).is_ok());
    // The picture was taken once: a new consent is asked afresh.
    assert!(ask_consent(&screen, &request).is_ok());
}

#[test]
fn a_picture_whose_proof_has_run_out_is_never_read() {
    let dir = folders();
    let file = dir.pictures.join("late.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let seconds = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(10));
    let seen = std::sync::Arc::clone(&seconds);
    let clock: fs_os_activity_wayland::Clock = Box::new(move || -> Answer<(BootId, Ticks)> {
        let now = seen.load(std::sync::atomic::Ordering::SeqCst);
        Ok((
            BootId::parse(BOOT).expect("boot id"),
            Ticks::since_boot(Duration::from_secs(now)),
        ))
    });
    let screen = WaylandScreen::new(
        Box::new(Scripted {
            available: true,
            answer: Ok(uri(&file)),
        }),
        clock,
        places(&dir),
    );
    let request = screen_request();
    let proof = ask_consent(&screen, &request).expect("consent");
    // The proof lives 30 seconds; the grab comes later: the contract refuses it before the part is asked.
    seconds.store(100, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(
        grab(&screen, proof, &request.take),
        Err(Refusal::Refused(RefusedReason::Expired))
    ));
    // The abandoned picture does not block the next consent.
    assert!(ask_consent(&screen, &request).is_ok());
}

#[test]
fn two_consents_never_stand_in_the_dialog_at_once() {
    let dir = folders();
    let file = dir.pictures.join("one.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let portal = Blocking {
        entered: std::sync::Mutex::new(entered_tx),
        release: std::sync::Mutex::new(release_rx),
        answer: Ok(uri(&file)),
    };
    let screen = WaylandScreen::new(Box::new(portal), clock(), places(&dir));
    let request = screen_request();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| ask_consent(&screen, &request));
        // The first consent is inside the dialog now: a second one is refused at once, before it could open a second dialog.
        entered_rx.recv().expect("the first dialog is open");
        let second = ask_consent(&screen, &request);
        assert!(matches!(second, Err(Refusal::Refused(RefusedReason::Busy))));
        release_tx.send(()).expect("release");
        assert!(first.join().expect("first thread").is_ok());
    });
}

#[test]
fn a_cancelled_dialog_frees_the_slot_for_the_next_consent() {
    let dir = folders();
    let portal = ScriptedTwice::new(vec![Err(PortalError::Cancelled), Ok(String::new())]);
    let screen = WaylandScreen::new(Box::new(portal), clock(), places(&dir));
    let request = screen_request();
    assert!(matches!(
        ask_consent(&screen, &request),
        Err(Refusal::Refused(RefusedReason::NotTrusted))
    ));
    assert!(ask_consent(&screen, &request).is_ok());
}

#[test]
fn a_grab_while_another_dialog_is_open_is_refused_and_the_dialog_keeps_its_slot() {
    let dir = folders();
    let file = dir.pictures.join("two.png");
    write_png(&file, 2, 2, png::ColorType::Grayscale);
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let portal = Blocking {
        entered: std::sync::Mutex::new(entered_tx),
        release: std::sync::Mutex::new(release_rx),
        answer: Ok(uri(&file)),
    };
    let screen = WaylandScreen::new(Box::new(portal), clock(), places(&dir));
    let request = screen_request();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| ask_consent(&screen, &request));
        entered_rx.recv().expect("the dialog is open");
        // The contract's grab needs a proof; one is made by another part for the same take and given to this part, whose slot is asking.
        let other = WaylandScreen::new(
            Box::new(Scripted {
                available: true,
                answer: Ok(uri(&file)),
            }),
            clock(),
            places(&dir),
        );
        let proof = ask_consent(&other, &request).expect("proof of the other part");
        let answer = grab(&screen, proof, &request.take);
        assert!(matches!(
            answer,
            Err(Refusal::Refused(RefusedReason::WrongTake))
        ));
        release_tx.send(()).expect("release");
        let proof = first
            .join()
            .expect("first thread")
            .expect("the dialog kept its slot");
        assert!(grab(&screen, proof, &request.take).is_ok());
    });
}
