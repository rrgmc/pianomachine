//! A spike, not part of the app: can SDL's camera read the share codes (see `share`), and which
//! decoder reads them: `rxing` (ZXing's port, the default) or `rqrr` (quirc's, `--decoder rqrr`)?
//!
//! `task qr-camera` opens the first camera in a window and reads every frame it can on a thread of
//! its own, printing what each code carries and how long reading took. The window's border turns
//! green while a code reads, and yellow while one is seen but does not read.
//! `task qr-camera -- --write <folder>` writes test codes as PNG pictures instead, each with its link in a `.txt`, of folders of 5
//! to 350 songs and of a song's views, to show on another screen.
//!
//! `task qr-camera -- --bench` reads the test codes with both decoders, drawn blurred into frames at
//! 1.5 to 6 pixels a module and four placements a quarter of a pixel apart.
//!
//! Options: `--camera <n>` picks a camera by its place in the printed list; `--size <w>x<h>` asks
//! for a frame size, which SDL scales to when the camera has no such size; `--seconds <s>` stops
//! after that long.
//!
//! **The `sdl3` crate has no safe camera**: it only starts the subsystem, so this calls SDL's C
//! functions through `sdl3::sys`.

#![allow(
    unsafe_code,
    reason = "SDL's camera has no safe wrapper in the sdl3 crate"
)]

use std::ffi::CStr;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_display::QrMatrix;
use pm_machine_core::share;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::{Color, PixelFormat};
use sdl3::render::FRect;
use sdl3::sys::camera as cam;
use sdl3::sys::pixels::SDL_PixelFormat;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
    };
    if args.iter().any(|a| a == "--bench") {
        return bench();
    }
    if let Some(folder) = value("--write") {
        return write_codes(Path::new(folder));
    }
    let index: usize = value("--camera").map_or(Ok(0), |n| n.parse())?;
    let size = match value("--size") {
        Some(s) => {
            let (w, h) = s.split_once('x').context("--size is <w>x<h>")?;
            Some((w.parse()?, h.parse()?))
        }
        None => None,
    };
    let decoder = match value("--decoder").map(String::as_str) {
        None | Some("rxing") => Decoder::Rxing,
        Some("rqrr") => Decoder::Rqrr,
        Some(other) => bail!("no decoder {other}: rxing or rqrr"),
    };
    let seconds = value("--seconds")
        .map(|s| s.parse().map(Duration::from_secs_f64))
        .transpose()?;
    scan(index, size, seconds, decoder)
}

/// A frame for the reader: its size and one byte of brightness a pixel.
struct Gray {
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

/// The QR decoders tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decoder {
    /// ZXing's, ported: `rxing`.
    Rxing,
    /// quirc's, ported: `rqrr`, what `share`'s tests read their codes back with.
    Rqrr,
}

/// What the reader made of a frame.
struct Read {
    /// Whether it saw a code, read or not (`rqrr` says; `rxing` only says when it reads one).
    found: bool,
    /// Each code it read.
    read: Vec<String>,
    /// How long it took.
    took: Duration,
}

fn read_frame(frame: Gray, decoder: Decoder) -> Read {
    let start = Instant::now();
    let (found, read) = match decoder {
        Decoder::Rxing => {
            let read: Vec<String> = rxing::helpers::detect_in_luma(
                frame.luma,
                frame.width as u32,
                frame.height as u32,
                Some(rxing::BarcodeFormat::QR_CODE),
            )
            .map(|result| vec![result.getText().to_owned()])
            .unwrap_or_default();
            (!read.is_empty(), read)
        }
        Decoder::Rqrr => {
            let mut image =
                rqrr::PreparedImage::prepare_from_greyscale(frame.width, frame.height, |x, y| {
                    frame.luma[y * frame.width + x]
                });
            let grids = image.detect_grids();
            let read = grids
                .iter()
                .filter_map(|grid| grid.decode().ok())
                .map(|(_, text)| text)
                .collect();
            (!grids.is_empty(), read)
        }
    };
    Read {
        found,
        read,
        took: start.elapsed(),
    }
}

/// What a link carries, in a few words.
fn describe(text: &str) -> String {
    match share::read_link(text) {
        None => "not a link of the app's".to_owned(),
        Some(Err(e)) => format!("a damaged link ({e:?})"),
        Some(Ok(share::Shared::Folder(f))) => {
            format!("folder \"{}\", {} songs", f.name, f.songs.len())
        }
        Some(Ok(share::Shared::Views(v))) => {
            format!(
                "views of {}…, {} bytes of JSON",
                &v.song[..12],
                v.json.len()
            )
        }
    }
}

/// The SDL error, as text.
fn sdl_error() -> String {
    // SAFETY: SDL_GetError always returns a valid, NUL-terminated string.
    unsafe { CStr::from_ptr(sdl3::sys::error::SDL_GetError()) }
        .to_string_lossy()
        .into_owned()
}

/// The cameras SDL sees, with their names.
fn cameras() -> Vec<(cam::SDL_CameraID, String)> {
    let mut count = 0;
    // SAFETY: SDL_GetCameras writes the count and returns an array of that many ids (or null),
    // which is ours to free.
    unsafe {
        let ids = cam::SDL_GetCameras(&mut count);
        if ids.is_null() {
            return Vec::new();
        }
        let list = (0..count as usize)
            .map(|i| {
                let id = *ids.add(i);
                let name = cam::SDL_GetCameraName(id);
                let name = match name.is_null() {
                    true => "?".to_owned(),
                    false => CStr::from_ptr(name).to_string_lossy().into_owned(),
                };
                (id, name)
            })
            .collect();
        sdl3::sys::stdinc::SDL_free(ids.cast());
        list
    }
}

/// The formats the camera gives without converting.
fn formats(id: cam::SDL_CameraID) -> Vec<cam::SDL_CameraSpec> {
    let mut count = 0;
    // SAFETY: as `cameras`: an array of `count` pointers to specs, freed as one allocation.
    unsafe {
        let specs = cam::SDL_GetCameraSupportedFormats(id, &mut count);
        if specs.is_null() {
            return Vec::new();
        }
        let list = (0..count as usize).map(|i| **specs.add(i)).collect();
        sdl3::sys::stdinc::SDL_free(specs.cast());
        list
    }
}

fn format_name(format: SDL_PixelFormat) -> String {
    // SAFETY: SDL_GetPixelFormatName returns a static string for any value.
    unsafe { CStr::from_ptr(sdl3::sys::pixels::SDL_GetPixelFormatName(format)) }
        .to_string_lossy()
        .into_owned()
}

fn scan(
    index: usize,
    size: Option<(i32, i32)>,
    seconds: Option<Duration>,
    decoder: Decoder,
) -> Result<()> {
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let _camera_subsystem = sdl.camera()?;
    // SAFETY: the subsystem is started.
    let driver = unsafe { cam::SDL_GetCurrentCameraDriver() };
    if !driver.is_null() {
        // SAFETY: a static string.
        println!(
            "camera driver: {}",
            unsafe { CStr::from_ptr(driver) }.to_string_lossy()
        );
    }
    let fps = |s: &cam::SDL_CameraSpec| s.framerate_numerator / s.framerate_denominator.max(1);
    let list = cameras();
    for (i, (id, name)) in list.iter().enumerate() {
        println!("camera {i}: {name}");
        let mut sizes: Vec<(i32, i32, i32, Vec<String>)> = Vec::new();
        for spec in formats(*id) {
            let format = format_name(spec.format).replace("SDL_PIXELFORMAT_", "");
            match sizes
                .iter_mut()
                .find(|s| (s.0, s.1) == (spec.width, spec.height))
            {
                Some(size) => {
                    size.2 = size.2.max(fps(&spec));
                    if !size.3.contains(&format) {
                        size.3.push(format);
                    }
                }
                None => sizes.push((spec.width, spec.height, fps(&spec), vec![format])),
            }
        }
        for (w, h, best, formats) in sizes {
            println!("    {w}x{h} up to {best} fps ({})", formats.join(", "));
        }
    }
    let Some(&(id, ref name)) = list.get(index) else {
        bail!("no camera {index}: {} found", list.len());
    };
    // The size asked for at its best rate, or else the largest up to 1080p at 15 fps or more:
    // SDL converts whatever the camera gives to XRGB.
    let chosen = formats(id)
        .into_iter()
        .filter(|s| size.is_none_or(|(w, h)| (s.width, s.height) == (w, h)))
        .filter(|s| size.is_some() || s.width * s.height <= 1920 * 1080)
        .max_by_key(|s| (fps(s) >= 15, s.width * s.height, fps(s)));
    let (width, height) = size
        .or(chosen.map(|s| (s.width, s.height)))
        .context("the camera lists no format")?;
    let spec = cam::SDL_CameraSpec {
        format: PixelFormat::XRGB8888.into(),
        width,
        height,
        ..chosen.unwrap_or_default()
    };
    // SAFETY: a camera id from SDL_GetCameras and a spec that outlives the call.
    let camera = unsafe { cam::SDL_OpenCamera(id, &spec) };
    if camera.is_null() {
        bail!("cannot open {name}: {}", sdl_error());
    }
    println!(
        "opened {name}, asking for {width}x{height} at {} fps, as XRGB8888",
        fps(&spec)
    );

    let window = video
        .window("QR camera spike", 1280, 720)
        .resizable()
        .build()?;
    let mut canvas = window.into_canvas();
    let creator = canvas.texture_creator();
    let mut texture = None;

    let (to_reader, frames) = mpsc::sync_channel::<Gray>(1);
    let (to_main, reads) = mpsc::channel::<Read>();
    std::thread::spawn(move || {
        for frame in frames {
            if to_main.send(read_frame(frame, decoder)).is_err() {
                break;
            }
        }
    });

    let mut events = sdl.event_pump()?;
    let mut status = String::from("waiting for the camera's permission");
    let mut border = Color::RGB(60, 60, 60);
    let mut last_seen = Instant::now() - Duration::from_secs(10);
    let mut last_text = String::new();
    let (mut tried, mut total) = (0u32, Duration::ZERO);
    let started = Instant::now();
    let mut first_frame = None;
    let mut frames_seen = 0u32;
    'run: loop {
        if seconds.is_some_and(|s| started.elapsed() > s) {
            break;
        }
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'run,
                _ => {}
            }
        }
        // SAFETY: an open camera.
        let permission = unsafe { cam::SDL_GetCameraPermissionState(camera) };
        if permission == cam::SDL_CAMERA_PERMISSION_STATE_DENIED {
            bail!("the camera was refused");
        }
        let mut stamp = 0;
        // SAFETY: an open camera; a frame is released below before the next is acquired.
        let frame = unsafe { cam::SDL_AcquireCameraFrame(camera, &mut stamp) };
        if !frame.is_null() {
            frames_seen += 1;
            if first_frame.is_none() {
                first_frame = Some(started.elapsed());
                println!("first frame after {:?}", started.elapsed());
                status = "reading".to_owned();
            }
            // SAFETY: a frame SDL just gave, in the XRGB8888 asked for, kept until released.
            let (w, h, pitch, pixels) = unsafe {
                let s = &*frame;
                let pitch = s.pitch as usize;
                let bytes = std::slice::from_raw_parts(s.pixels.cast::<u8>(), pitch * s.h as usize);
                (s.w as usize, s.h as usize, pitch, bytes)
            };
            let tex = texture.get_or_insert_with(|| {
                creator
                    .create_texture_streaming(PixelFormat::XRGB8888, w as u32, h as u32)
                    .expect("a streaming texture")
            });
            tex.update(None, pixels, pitch)?;
            // A copy for the reader only when it is free: it reads the newest frame it can.
            let mut luma = Vec::with_capacity(w * h);
            for row in pixels.chunks(pitch).take(h) {
                luma.extend(row[..w * 4].as_chunks::<4>().0.iter().map(|p| {
                    // XRGB8888 is little-endian B, G, R, X in memory.
                    let (b, g, r) = (u32::from(p[0]), u32::from(p[1]), u32::from(p[2]));
                    ((r * 77 + g * 150 + b * 29) >> 8) as u8
                }));
            }
            let _ = to_reader.try_send(Gray {
                width: w,
                height: h,
                luma,
            });
            // SAFETY: the frame acquired above, released once.
            unsafe { cam::SDL_ReleaseCameraFrame(camera, frame) };
        }
        for read in reads.try_iter() {
            tried += 1;
            total += read.took;
            if let Some(text) = read.read.first() {
                last_seen = Instant::now();
                border = Color::RGB(0, 200, 0);
                if *text != last_text {
                    println!(
                        "read a code of {} characters in {:?}: {}",
                        text.len(),
                        read.took,
                        describe(text)
                    );
                    last_text = text.clone();
                }
                status = format!("read: {}", describe(text));
            } else if read.found {
                border = Color::RGB(220, 200, 0);
                status = format!("a code is seen but does not read ({:?})", read.took);
            } else if last_seen.elapsed() > Duration::from_secs(1) {
                border = Color::RGB(60, 60, 60);
                status = format!("no code ({:?} a frame)", total / tried.max(1));
            }
        }
        canvas
            .window_mut()
            .set_title(&format!("QR camera spike: {status}"))?;
        canvas.set_draw_color(border);
        canvas.clear();
        if let Some(tex) = &texture {
            let (ww, wh) = canvas.output_size()?;
            let q = tex.query();
            let pad = 12.0;
            let scale = ((ww as f32 - 2.0 * pad) / q.width as f32)
                .min((wh as f32 - 2.0 * pad) / q.height as f32);
            let (dw, dh) = (q.width as f32 * scale, q.height as f32 * scale);
            let dst = FRect::new((ww as f32 - dw) / 2.0, (wh as f32 - dh) / 2.0, dw, dh);
            canvas.copy(tex, None, Some(dst))?;
        }
        canvas.present();
        std::thread::sleep(Duration::from_millis(5));
    }
    if let Some(first) = first_frame {
        let shown = started.elapsed().saturating_sub(first).as_secs_f64();
        println!(
            "{frames_seen} frames in {shown:.1} s: {:.1} fps",
            f64::from(frames_seen) / shown
        );
    }
    if tried > 0 {
        println!(
            "{tried} frames read, {:?} a frame on average",
            total / tried
        );
    }
    // SAFETY: the camera opened above, closed once.
    unsafe { cam::SDL_CloseCamera(camera) };
    Ok(())
}

/// Reads each test code drawn into a 1920x1080 frame at a few pixels a module, softened as a lens
/// softens it, and says which read and how long it took: the least a camera must resolve.
fn bench() -> Result<()> {
    let (width, height) = (1920, 1080);
    for songs in [5, 20, 50, 100, 200, 350] {
        let keys: Vec<String> = (0..songs).map(key).collect();
        let (link, _) =
            share::folder_link("Practice", false, &keys).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let qr = QrMatrix::encode(&link).context("too large for a QR code")?;
        println!("{songs:3} songs, version {:2}:", (qr.size - 17) / 4);
        for decoder in [Decoder::Rxing, Decoder::Rqrr] {
            let mut line = format!("    {:6}", format!("{decoder:?}").to_lowercase());
            for tenths in [15, 20, 25, 30, 40, 60] {
                let module = f64::from(tenths) / 10.0;
                let side = (qr.size + 8) as f64 * module;
                if side > height as f64 {
                    line.push_str(&format!(" {module:.1}px –  "));
                    continue;
                }
                // Four placements a quarter of a pixel apart, since where module edges fall on the
                // pixels changes what a camera sees.
                let (mut ok, mut took) = (0, Duration::ZERO);
                for quarter in 0..4 {
                    let shift = f64::from(quarter) / 4.0;
                    let x0 = (width as f64 - side) / 2.0 + shift;
                    let y0 = (height as f64 - side) / 2.0 + shift;
                    let luma = render(&qr, width, height, x0, y0, module);
                    let read = read_frame(
                        Gray {
                            width,
                            height,
                            luma,
                        },
                        decoder,
                    );
                    ok += usize::from(read.read.contains(&link));
                    took += read.took;
                }
                line.push_str(&format!(
                    " {module:.1}px {ok}/4 {:3}ms",
                    (took / 4).as_millis()
                ));
            }
            println!("{line}");
        }
    }
    Ok(())
}

/// `qr` as a camera might see it in a `width` by `height` frame, its corner at `(x0, y0)` and
/// `module` pixels a module: each pixel the share of dark in the square it covers, then softened
/// by a 3x3 blur, as a lens softens; a screen's black not black and its white not white.
fn render(qr: &QrMatrix, width: usize, height: usize, x0: f64, y0: f64, module: f64) -> Vec<u8> {
    let mut sharp = vec![200u8; width * height];
    let side = (qr.size + 8) as f64 * module;
    let (left, top) = (x0.floor() as usize, y0.floor() as usize);
    let (right, bottom) = (
        ((x0 + side).ceil() as usize + 1).min(width),
        ((y0 + side).ceil() as usize + 1).min(height),
    );
    for y in top..bottom {
        for x in left..right {
            let mut dark = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = (x as f64 + (f64::from(sx) + 0.5) / 4.0 - x0) / module;
                    let fy = (y as f64 + (f64::from(sy) + 0.5) / 4.0 - y0) / module;
                    if fx >= 4.0 && fy >= 4.0 {
                        dark += usize::from(qr.is_dark(fx as usize - 4, fy as usize - 4));
                    }
                }
            }
            sharp[y * width + x] = (200 - dark * 150 / 16) as u8;
        }
    }
    let mut soft = sharp.clone();
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let sum: u32 = (y - 1..=y + 1)
                .flat_map(|yy| (x - 1..=x + 1).map(move |xx| (xx, yy)))
                .map(|(xx, yy)| u32::from(sharp[yy * width + xx]))
                .sum();
            soft[y * width + x] = (sum / 9) as u8;
        }
    }
    soft
}

/// A packaged song's key: a hash made up from `n`.
fn key(n: u32) -> String {
    let mut x = u64::from(n).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5851_f42d_4c95_7f2d;
    (0..4)
        .map(|_| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            format!("{x:016x}")
        })
        .collect()
}

/// A song's views as the app keeps them: `views` views of four parts each.
fn views_json(views: usize) -> String {
    let parts = [
        "Acoustic Grand Piano",
        "Acoustic Bass",
        "String Ensemble 1",
        "Drums",
    ];
    let view = |v: usize| {
        let parts: Vec<String> = parts
            .iter()
            .enumerate()
            .map(|(i, name)| {
                format!(
                    r#"{{"name":"{name}","channels":[{i}],"played":{},"muted":false,"solo":false}}"#,
                    i == v % 4
                )
            })
            .collect();
        format!(
            r#"{{"name":"View {}","parts":[{}]}}"#,
            v + 1,
            parts.join(",")
        )
    };
    let all: Vec<String> = (0..views).map(view).collect();
    format!(
        r#"{{"views_version":2,"title":"Hey Jude","views":[{}]}}"#,
        all.join(",")
    )
}

fn write_codes(folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut links = Vec::new();
    for songs in [5, 20, 50, 100, 200, 350] {
        let keys: Vec<String> = (0..songs).map(key).collect();
        let (link, _) =
            share::folder_link("Practice", false, &keys).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        links.push((format!("folder-{songs:03}-songs"), link));
    }
    for views in [1, 3, 8] {
        let link =
            share::views_link(&key(7), &views_json(views)).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        links.push((format!("views-{views}"), link));
    }
    for (name, link) in links {
        let qr = QrMatrix::encode(&link).context("too large for a QR code")?;
        let path = folder.join(format!("{name}.png"));
        write_png(&path, &qr)?;
        std::fs::write(path.with_extension("txt"), &link)?;
        println!(
            "{}: {} characters, version {}, {} modules",
            path.display(),
            link.len(),
            (qr.size - 17) / 4,
            qr.size
        );
    }
    Ok(())
}

/// Writes `qr` as a grayscale PNG, eight pixels a module and a quiet zone of four.
fn write_png(path: &Path, qr: &QrMatrix) -> Result<()> {
    const CELL: usize = 8;
    const QUIET: usize = 4;
    let side = (qr.size + 2 * QUIET) * CELL;
    let mut pixels = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            let (mx, my) = (
                (x / CELL).wrapping_sub(QUIET),
                (y / CELL).wrapping_sub(QUIET),
            );
            pixels.push(if qr.is_dark(mx, my) { 0 } else { 255 });
        }
    }
    write_gray(path, side, side, &pixels)
}

/// Writes `pixels`, `width` by `height` bytes of brightness, as a grayscale PNG.
fn write_gray(path: &Path, width: usize, height: usize, pixels: &[u8]) -> Result<()> {
    let mut raw = Vec::with_capacity((width + 1) * height);
    for row in pixels.chunks(width).take(height) {
        raw.push(0); // no filter
        raw.extend_from_slice(row);
    }
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    zlib.write_all(&raw)?;
    let data = zlib.finish()?;

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], body: &[u8]| {
        png.extend((body.len() as u32).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(kind);
        crc.update(body);
        png.extend(kind);
        png.extend(body);
        png.extend(crc.sum().to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend((width as u32).to_be_bytes());
    header.extend((height as u32).to_be_bytes());
    header.extend([8, 0, 0, 0, 0]); // 8-bit grayscale, deflate, no filter method, no interlace
    chunk(b"IHDR", &header);
    chunk(b"IDAT", &data);
    chunk(b"IEND", &[]);
    std::fs::write(path, png)?;
    Ok(())
}
