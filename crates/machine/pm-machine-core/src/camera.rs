//! A camera, through SDL 3's camera API: opened, asked for frames, closed. What [`crate::scan`]
//! reads QR codes from.
//!
//! **The `sdl3` crate wraps none of SDL's camera** (it only starts the subsystem), so this calls
//! SDL's C functions through `sdl3::sys`, each call in a small `unsafe` block, and gives the rest
//! of the app a safe [`Camera`]. SDL picks the system's camera driver: Media Foundation on Windows,
//! AVFoundation on macOS, V4L2 or PipeWire on Linux.
//!
//! **Frames come as XRGB8888**, whatever the camera gives (NV12, YUY2, MJPG): SDL converts, so
//! the reader has one format to read. The size asked for is the camera's largest up to 1080p that
//! still gives 15 frames a second or more: a C920's larger sizes come at 2 frames a second, and a
//! code is read from a 1080p frame at 3 pixels a module (see
//! `docs/research/desktop-share-links.md`).
//!
//! **The system may ask the person first**: on macOS a dialog asks whether the app may use the
//! camera (the bundle's `NSCameraUsageDescription` says why), and frames come only once it is
//! allowed. [`Camera::permission`] says where that stands.

use std::ffi::CStr;

use sdl3::sys::camera as sys;

/// The largest frame asked for: 1080p.
const MOST_PIXELS: i32 = 1920 * 1080;

/// The fewest frames a second a size must give to be chosen.
const FEWEST_FPS: i32 = 15;

/// Whether the person has allowed the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    /// Not answered yet: the system is asking.
    Waiting,
    /// Allowed: frames come.
    Allowed,
    /// Refused: no frame will come.
    Refused,
}

/// Why no camera could be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CameraError {
    /// SDL found no camera.
    None,
    /// SDL could not start its camera driver or open the camera: SDL's words.
    Failed(String),
}

/// One frame, copied out of SDL's: XRGB8888, row after row of `pitch` bytes.
#[derive(Debug, Clone, Default)]
pub struct Frame {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// The bytes from one row to the next, at least four a pixel.
    pub pitch: usize,
    /// The pixels, in memory B, G, R, X: `pitch` times `height` bytes.
    pub pixels: Vec<u8>,
}

/// An open camera: closed, and SDL's camera subsystem let go, when dropped.
#[derive(Debug)]
pub struct Camera {
    raw: *mut sys::SDL_Camera,
    /// The camera's name, as the system gives it.
    pub name: String,
}

/// SDL's last error, as text.
#[expect(
    unsafe_code,
    reason = "SDL_GetError always returns a valid, NUL-terminated string"
)]
fn sdl_error() -> String {
    // SAFETY: see the reason above.
    unsafe { CStr::from_ptr(sdl3::sys::error::SDL_GetError()) }
        .to_string_lossy()
        .into_owned()
}

/// The frames a second `spec` gives, rounded down.
fn fps(spec: &sys::SDL_CameraSpec) -> i32 {
    spec.framerate_numerator / spec.framerate_denominator.max(1)
}

/// Of the sizes a camera gives, the one to ask for: the largest up to 1080p with at least
/// [`FEWEST_FPS`] frames a second, at its best rate, or else the largest up to 1080p.
fn choose(specs: &[sys::SDL_CameraSpec]) -> Option<sys::SDL_CameraSpec> {
    specs
        .iter()
        .filter(|s| s.width * s.height <= MOST_PIXELS)
        .max_by_key(|s| (fps(s) >= FEWEST_FPS, s.width * s.height, fps(s)))
        .copied()
}

impl Camera {
    /// Opens the system's first camera, asking for frames in XRGB8888.
    #[expect(
        unsafe_code,
        reason = "SDL's camera calls: each array SDL gives is read within its count and freed once, \
                  and the camera opened is owned by the Camera returned"
    )]
    pub fn open_first() -> Result<Self, CameraError> {
        // SAFETY: starting a subsystem is safe at any time after SDL_Init; it is counted, and
        // `Drop` (or the failure below) lets it go once.
        if !unsafe { sdl3::sys::init::SDL_InitSubSystem(sdl3::sys::init::SDL_INIT_CAMERA) } {
            return Err(CameraError::Failed(sdl_error()));
        }
        let quit = || {
            // SAFETY: the subsystem started above.
            unsafe { sdl3::sys::init::SDL_QuitSubSystem(sdl3::sys::init::SDL_INIT_CAMERA) }
        };
        let mut count = 0;
        // SAFETY: SDL writes the count and returns that many ids, or null; freed once below.
        let ids = unsafe { sys::SDL_GetCameras(&mut count) };
        if ids.is_null() || count <= 0 {
            if !ids.is_null() {
                // SAFETY: SDL's allocation, freed once.
                unsafe { sdl3::sys::stdinc::SDL_free(ids.cast()) };
            }
            quit();
            return Err(CameraError::None);
        }
        // SAFETY: `count` is at least one, so the first id is there; then the array is freed.
        let id = unsafe {
            let id = *ids;
            sdl3::sys::stdinc::SDL_free(ids.cast());
            id
        };
        // SAFETY: a camera id from SDL_GetCameras; the name is SDL's, copied at once.
        let name = unsafe {
            let name = sys::SDL_GetCameraName(id);
            match name.is_null() {
                true => String::new(),
                false => CStr::from_ptr(name).to_string_lossy().into_owned(),
            }
        };
        let mut specs = Vec::new();
        // SAFETY: an array of `count` pointers to specs, copied out and freed as one allocation.
        unsafe {
            let mut count = 0;
            let given = sys::SDL_GetCameraSupportedFormats(id, &mut count);
            if !given.is_null() {
                specs.extend((0..count.max(0) as usize).map(|i| **given.add(i)));
                sdl3::sys::stdinc::SDL_free(given.cast());
            }
        }
        // Only sizes over 1080p: the smallest of them.
        let chosen =
            choose(&specs).or_else(|| specs.iter().min_by_key(|s| s.width * s.height).copied());
        let wanted = chosen.map(|spec| sys::SDL_CameraSpec {
            format: sdl3::pixels::PixelFormat::XRGB8888.into(),
            ..spec
        });
        // SAFETY: a camera id from SDL_GetCameras, and a spec that outlives the call or none (a
        // camera listing no size gives its own format, which `frame` turns away).
        let raw = unsafe {
            sys::SDL_OpenCamera(
                id,
                wanted.as_ref().map_or(std::ptr::null(), std::ptr::from_ref),
            )
        };
        if raw.is_null() {
            let error = sdl_error();
            quit();
            return Err(CameraError::Failed(error));
        }
        let wanted = wanted.unwrap_or_default();
        tracing::info!(
            camera = &*name,
            width = wanted.width,
            height = wanted.height,
            fps = fps(&wanted),
            "camera opened"
        );
        Ok(Self { raw, name })
    }

    /// Whether the person has allowed the camera yet.
    #[expect(unsafe_code, reason = "a query on the camera this owns")]
    pub fn permission(&self) -> Permission {
        // SAFETY: `raw` is open until `Drop`.
        let state = unsafe { sys::SDL_GetCameraPermissionState(self.raw) };
        if state == sys::SDL_CAMERA_PERMISSION_STATE_APPROVED {
            Permission::Allowed
        } else if state == sys::SDL_CAMERA_PERMISSION_STATE_DENIED {
            Permission::Refused
        } else {
            Permission::Waiting
        }
    }

    /// The newest frame, copied into `into` (its buffer reused), or `false` when none is new.
    #[expect(
        unsafe_code,
        reason = "SDL's frame is read within its pitch and height, then released once"
    )]
    pub fn frame(&mut self, into: &mut Frame) -> bool {
        let mut stamp = 0;
        // SAFETY: `raw` is open; a frame acquired is released below before the next.
        let frame = unsafe { sys::SDL_AcquireCameraFrame(self.raw, &mut stamp) };
        if frame.is_null() {
            return false;
        }
        // SAFETY: SDL's surface stays valid until released; its pixels are `pitch` times `h`
        // bytes, in the XRGB8888 asked for (SDL converts).
        unsafe {
            let surface = &*frame;
            let (width, height) = (surface.w.max(0) as usize, surface.h.max(0) as usize);
            let pitch = surface.pitch.max(0) as usize;
            let xrgb: sdl3::sys::pixels::SDL_PixelFormat =
                sdl3::pixels::PixelFormat::XRGB8888.into();
            let ok = !surface.pixels.is_null() && pitch >= width * 4 && surface.format == xrgb;
            if ok {
                let bytes = std::slice::from_raw_parts(surface.pixels.cast::<u8>(), pitch * height);
                into.pixels.clear();
                into.pixels.extend_from_slice(bytes);
                (into.width, into.height, into.pitch) = (width, height, pitch);
            }
            sys::SDL_ReleaseCameraFrame(self.raw, frame);
            ok
        }
    }
}

impl Drop for Camera {
    #[expect(
        unsafe_code,
        reason = "closes the camera this owns and lets go of the subsystem open_first started"
    )]
    fn drop(&mut self) {
        // SAFETY: `raw` was opened by `open_first` and is closed only here, once.
        unsafe {
            sys::SDL_CloseCamera(self.raw);
            sdl3::sys::init::SDL_QuitSubSystem(sdl3::sys::init::SDL_INIT_CAMERA);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(width: i32, height: i32, fps: i32) -> sys::SDL_CameraSpec {
        sys::SDL_CameraSpec {
            width,
            height,
            framerate_numerator: fps,
            framerate_denominator: 1,
            ..Default::default()
        }
    }

    #[test]
    fn the_largest_size_up_to_1080p_that_keeps_up_is_chosen() {
        // A C920's list, cut short: its 2304x1536 comes at 2 frames a second.
        let specs = [
            spec(2304, 1536, 2),
            spec(1920, 1080, 30),
            spec(1280, 720, 30),
            spec(640, 480, 30),
        ];
        let chosen = choose(&specs).unwrap();
        assert_eq!(
            (chosen.width, chosen.height, fps(&chosen)),
            (1920, 1080, 30)
        );
        // A slow camera still gives its largest that fits.
        let slow = [spec(1280, 720, 10), spec(640, 480, 10)];
        assert_eq!(choose(&slow).unwrap().width, 1280);
        let quick_small = [spec(1920, 1080, 5), spec(1280, 720, 30)];
        assert_eq!(choose(&quick_small).unwrap().width, 1280);
        assert!(choose(&[spec(3840, 2160, 30)]).is_none());
    }
}
