//! The helpers of the rows: a scripted portal, real files in a temporary folder.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use fs_core_os::{Answer, ConsentRequest, ScreenId, ScreenTarget, TakeId, ask_consent, grab};
use fs_core_time::{BootId, Ticks};
use fs_os_activity_wayland::{Places, Portal, PortalError, WaylandScreen};

pub const BOOT: &str = "0123456789abcdef0123456789abcdef";

pub struct Scripted {
    pub available: bool,
    pub answer: Result<String, PortalError>,
}

impl Portal for Scripted {
    fn available(&self) -> bool {
        self.available
    }
    fn screenshot(&self) -> Result<String, PortalError> {
        self.answer.clone()
    }
}

pub struct ScriptedTwice(std::sync::Mutex<Vec<Result<String, PortalError>>>);

impl ScriptedTwice {
    pub fn new(mut answers: Vec<Result<String, PortalError>>) -> Self {
        answers.reverse();
        Self(std::sync::Mutex::new(answers))
    }
}

impl Portal for ScriptedTwice {
    fn available(&self) -> bool {
        true
    }
    fn screenshot(&self) -> Result<String, PortalError> {
        self.0
            .lock()
            .expect("script")
            .pop()
            .unwrap_or(Err(PortalError::Failed))
    }
}

pub fn clock() -> fs_os_activity_wayland::Clock {
    Box::new(|| -> Answer<(BootId, Ticks)> {
        Ok((
            BootId::parse(BOOT).expect("boot id"),
            Ticks::since_boot(Duration::from_secs(10)),
        ))
    })
}

pub fn part(answer: Result<String, PortalError>, places: Places) -> WaylandScreen {
    let clock = Box::new(|| -> Answer<(BootId, Ticks)> {
        Ok((
            BootId::parse(BOOT).expect("boot id"),
            Ticks::since_boot(Duration::from_secs(10)),
        ))
    });
    WaylandScreen::new(
        Box::new(Scripted {
            available: true,
            answer,
        }),
        clock,
        places,
    )
}

pub fn screen_request() -> ConsentRequest {
    ConsentRequest {
        target: ScreenTarget::Screen(ScreenId(0)),
        take: TakeId([7; 16]),
    }
}

pub fn write_png(path: &Path, width: u32, height: u32, color: png::ColorType) {
    let file = std::fs::File::create(path).expect("create");
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("header");
    let samples = if color == png::ColorType::Rgb { 3 } else { 1 };
    writer
        .write_image_data(&vec![200; (width * height) as usize * samples])
        .expect("data");
}

pub fn uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

pub fn take(part: &WaylandScreen) -> Answer<fs_core_os::ScreenPicture> {
    let request = screen_request();
    let proof = ask_consent(part, &request)?;
    grab(part, proof, &request.take)
}

pub struct Folders {
    pub _root: tempfile::TempDir,
    pub temporary: PathBuf,
    pub pictures: PathBuf,
}

pub fn folders() -> Folders {
    let root = tempfile::tempdir().expect("tempdir");
    let temporary = root.path().join("doc");
    let pictures = root.path().join("Pictures");
    std::fs::create_dir_all(&temporary).expect("doc");
    std::fs::create_dir_all(&pictures).expect("pictures");
    Folders {
        _root: root,
        temporary,
        pictures,
    }
}

pub fn places(folders: &Folders) -> Places {
    Places::new(&[folders.temporary.clone(), folders.pictures.clone()])
}

/// A portal that blocks inside the dialog until the row lets it go.
pub struct Blocking {
    pub entered: std::sync::Mutex<std::sync::mpsc::Sender<()>>,
    pub release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    pub answer: Result<String, PortalError>,
}

impl Portal for Blocking {
    fn available(&self) -> bool {
        true
    }
    fn screenshot(&self) -> Result<String, PortalError> {
        self.entered
            .lock()
            .expect("entered")
            .send(())
            .expect("send");
        self.release.lock().expect("release").recv().expect("recv");
        self.answer.clone()
    }
}
