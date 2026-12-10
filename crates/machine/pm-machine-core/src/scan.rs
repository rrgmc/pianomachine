//! Reading a share code (see [`crate::share`]) with the computer's own camera: what the desktop
//! app does where an iPad's camera opens the link for it.
//!
//! A [`Scanner`] opens the first camera ([`crate::camera`]), shows what it sees in a list where a
//! code would be shown, and reads each frame it can on a thread of its own with `rxing`, ZXing's
//! decoder: `rqrr`, which `share`'s tests read their codes back with, misses most codes a camera
//! sees (`docs/research/desktop-share-links.md`). A frame goes to the reader only when it is free,
//! so the reader always reads the newest one, and the main loop never waits for it.
//!
//! **Only a link of the app's that reads whole ends the scan**: another code, or one of a later
//! format, says so in the hint and the camera keeps looking, as a code held at an angle may read
//! wrong once and right the next frame. What the link carries is received as an opened link is
//! (`SongList::take_link`), by whoever opened the scanner.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::{Duration, Instant};

use pm_display::{CameraPicture, ChoiceList};

use crate::camera::{Camera, CameraError, Frame, Permission};
use crate::share;
use crate::words::{say, say_with};

/// Whether this build scans: a computer's. A tablet's or a phone's own camera app opens the link
/// already, and the app there would need the platform's camera permission declared.
pub const AVAILABLE: bool = cfg!(not(any(target_os = "ios", target_os = "android")));

/// The widest the picture shown gets, in pixels: the list draws it smaller still.
const PICTURE_WIDTH: usize = 640;

/// How long the hint keeps saying what a code was, after the camera last saw it.
const NOTE_FOR: Duration = Duration::from_secs(2);

/// What a frame read gave back.
struct Seen {
    /// The frame, its buffer given back to be filled again.
    frame: Frame,
    /// What it shows, small and mirrored.
    picture: CameraPicture,
    /// The text of the code read in it, if any.
    text: Option<String>,
}

/// What the camera last read that was not a link to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Note {
    /// A code that is not the app's.
    NotOurs,
    /// A link of the app's that does not read whole: damaged, or of a later format.
    Unreadable,
}

/// How a scan ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    /// A link of the app's, read whole.
    Read(String),
    /// The person refused the camera.
    Refused,
}

/// The camera, open and looking for a code.
pub struct Scanner {
    camera: Camera,
    /// The buffer the next frame is copied into, while the reader does not have it.
    frame: Option<Frame>,
    /// Whether the reader has a frame.
    busy: Arc<AtomicBool>,
    to_reader: SyncSender<Frame>,
    from_reader: Receiver<Seen>,
    /// The picture shown: the camera's last read, or a dark box before the first.
    picture: Arc<CameraPicture>,
    /// How many pictures have been shown.
    serial: u64,
    /// What the camera last read that was no link to take, and when.
    note: Option<(Note, Instant)>,
}

impl std::fmt::Debug for Scanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scanner")
            .field("camera", &self.camera.name)
            .field("serial", &self.serial)
            .finish_non_exhaustive()
    }
}

/// What the person is told when no camera could be opened.
pub fn say_error(error: &CameraError) -> String {
    match error {
        CameraError::None => say("scan-no-camera"),
        CameraError::Failed(why) => {
            say_with("scan-camera-failed", &[("error", why.as_str().into())])
        }
    }
}

impl Scanner {
    /// Opens the first camera and starts the reader.
    pub fn open() -> Result<Self, CameraError> {
        let camera = Camera::open_first()?;
        let (to_reader, frames) = mpsc::sync_channel::<Frame>(1);
        let (to_main, from_reader) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("qr-reader".into())
            .spawn(move || {
                for frame in frames {
                    if to_main.send(read(frame)).is_err() {
                        break;
                    }
                }
            });
        if let Err(e) = started {
            return Err(CameraError::Failed(e.to_string()));
        }
        Ok(Self {
            camera,
            frame: Some(Frame::default()),
            busy: Arc::new(AtomicBool::new(false)),
            to_reader,
            from_reader,
            picture: Arc::new(CameraPicture::waiting(16, 9)),
            serial: 0,
            note: None,
        })
    }

    /// Hands the newest frame to the reader when it is free and takes what it read: once a frame
    /// of the main loop. `Some` when the scan is over.
    pub fn poll(&mut self) -> Option<Ended> {
        if self.camera.permission() == Permission::Refused {
            return Some(Ended::Refused);
        }
        if !self.busy.load(Ordering::Acquire)
            && let Some(mut frame) = self.frame.take()
        {
            if self.camera.frame(&mut frame) {
                self.busy.store(true, Ordering::Release);
                if let Err(e) = self.to_reader.try_send(frame) {
                    // The reader is gone, or still full: keep the buffer and try the next frame.
                    self.busy.store(false, Ordering::Release);
                    self.frame = Some(match e {
                        mpsc::TrySendError::Full(f) | mpsc::TrySendError::Disconnected(f) => f,
                    });
                }
            } else {
                self.frame = Some(frame);
            }
        }
        let mut ended = None;
        for seen in self.from_reader.try_iter() {
            self.busy.store(false, Ordering::Release);
            self.frame = Some(seen.frame);
            self.serial += 1;
            self.picture = Arc::new(CameraPicture {
                serial: self.serial,
                ..seen.picture
            });
            let Some(text) = seen.text else {
                continue;
            };
            match share::read_link(&text) {
                Some(Ok(_)) => ended = Some(Ended::Read(text)),
                Some(Err(_)) => self.note = Some((Note::Unreadable, Instant::now())),
                None => self.note = Some((Note::NotOurs, Instant::now())),
            }
        }
        ended
    }

    /// The list showing what the camera sees, with one line to stop.
    pub fn view(&self) -> ChoiceList {
        let note = self.note.filter(|(_, at)| at.elapsed() < NOTE_FOR);
        let hint = match (self.camera.permission(), note) {
            (Permission::Waiting, _) => say("scan-hint-waiting"),
            (_, Some((Note::NotOurs, _))) => say("scan-hint-not-ours"),
            (_, Some((Note::Unreadable, _))) => say("scan-hint-unreadable"),
            _ => say("scan-hint"),
        };
        ChoiceList {
            title: say("scan-title"),
            items: vec![say("scan-cancel")],
            hint,
            picture: Some(Arc::clone(&self.picture)),
            ..ChoiceList::default()
        }
    }
}

/// Reads `frame`: the code in it, if one reads, and a small picture of it, mirrored, as a person
/// holding a code up to the camera expects to see it.
fn read(frame: Frame) -> Seen {
    let (width, height, pitch) = (frame.width, frame.height, frame.pitch);
    let mut luma = Vec::with_capacity(width * height);
    for row in frame.pixels.chunks(pitch).take(height) {
        luma.extend(
            row[..width * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&[b, g, r, _]| {
                    ((u32::from(r) * 77 + u32::from(g) * 150 + u32::from(b) * 29) >> 8) as u8
                }),
        );
    }
    let picture = picture(&frame);
    let text = rxing::helpers::detect_in_luma(
        luma,
        width as u32,
        height as u32,
        Some(rxing::BarcodeFormat::QR_CODE),
    )
    .ok()
    .map(|result| result.getText().to_owned());
    Seen {
        frame,
        picture,
        text,
    }
}

/// `frame` at most [`PICTURE_WIDTH`] wide, every so many pixels taken, and mirrored.
fn picture(frame: &Frame) -> CameraPicture {
    let step = frame.width.div_ceil(PICTURE_WIDTH).max(1);
    let (width, height) = (frame.width / step, frame.height / step);
    let mut pixels = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let row = &frame.pixels[y * step * frame.pitch..];
        for x in 0..width {
            let at = (frame.width - 1 - x * step) * 4;
            pixels.extend_from_slice(&row[at..at + 4]);
        }
    }
    CameraPicture {
        width: width as u32,
        height: height as u32,
        pixels,
        serial: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of `width` by `height`, each pixel's blue byte its column.
    fn frame(width: usize, height: usize) -> Frame {
        let pitch = width * 4 + 8;
        let mut pixels = vec![0u8; pitch * height];
        for y in 0..height {
            for x in 0..width {
                pixels[y * pitch + x * 4] = x as u8;
            }
        }
        Frame {
            width,
            height,
            pitch,
            pixels,
        }
    }

    #[test]
    fn the_picture_is_small_and_mirrored() {
        let shown = picture(&frame(1920, 1080));
        assert_eq!((shown.width, shown.height), (640, 360));
        // Mirrored: its first pixel is the frame's last column, 1919, whose low byte is 127.
        assert_eq!(shown.pixels[0], (1919 % 256) as u8);
        let small = picture(&frame(320, 240));
        assert_eq!((small.width, small.height), (320, 240));
        assert_eq!(small.pixels[0], (319 % 256) as u8);
    }

    #[test]
    fn a_code_in_a_frame_is_read() {
        let link = "pianomachine://f/0123456789";
        let qr = pm_display::QrMatrix::encode_with_level(link, pm_display::EcLevel::L).unwrap();
        // Four pixels a module, a quiet zone of four, dark on light, in a 640x480 frame.
        let mut f = frame(640, 480);
        f.pixels.iter_mut().for_each(|b| *b = 220);
        for y in 0..f.height {
            for x in 0..f.width {
                let (mx, my) = ((x / 4).wrapping_sub(20), (y / 4).wrapping_sub(20));
                if qr.is_dark(mx, my) {
                    let at = y * f.pitch + x * 4;
                    f.pixels[at..at + 4].fill(30);
                }
            }
        }
        assert_eq!(read(f).text.as_deref(), Some(link));
        assert_eq!(read(frame(64, 48)).text, None);
    }
}
