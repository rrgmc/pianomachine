//! A camera's picture, shown in a list where a QR code would be: what the camera sees while it
//! looks for a code to read (see `pm-machine-core`'s `scan`).

use sdl3::pixels::PixelFormat;
use sdl3::render::{FRect, WindowCanvas};

use crate::ui::{Shapes, theme};

/// One picture from a camera, small enough to send to the screen every frame.
#[derive(Debug, Clone, Default)]
pub struct CameraPicture {
    /// Its width, in pixels.
    pub width: u32,
    /// Its height, in pixels.
    pub height: u32,
    /// Row after row, four bytes a pixel, XRGB8888 (in memory B, G, R, X). Empty before the
    /// camera's first picture: a dark box of the picture's shape stands in.
    pub pixels: Vec<u8>,
    /// Which picture this is, counting from the first: two pictures are the same when their
    /// numbers are, so a list showing one compares as cheaply as a list showing none.
    pub serial: u64,
}

impl PartialEq for CameraPicture {
    fn eq(&self, other: &Self) -> bool {
        self.serial == other.serial && (self.width, self.height) == (other.width, other.height)
    }
}

impl Eq for CameraPicture {}

impl CameraPicture {
    /// A stand-in of `width` by `height` before the camera's first picture.
    pub fn waiting(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ..Self::default()
        }
    }

    /// The picture's height for a width of one.
    pub fn aspect(&self) -> f32 {
        self.height.max(1) as f32 / self.width.max(1) as f32
    }

    /// Draws the picture filling `rect`, or the dark box standing in for it.
    pub fn draw(&self, canvas: &mut WindowCanvas, rect: FRect) -> Result<(), sdl3::Error> {
        let mut pen = Shapes::default();
        pen.rounded(rect, 6.0, theme::RAISED);
        pen.draw(canvas)?;
        let row = self.width as usize * 4;
        if self.pixels.len() < row * self.height as usize || row == 0 {
            return Ok(());
        }
        // A picture that cannot be sent to the screen leaves the box: the camera still reads.
        let creator = canvas.texture_creator();
        let mut texture =
            match creator.create_texture_static(PixelFormat::XRGB8888, self.width, self.height) {
                Ok(texture) => texture,
                Err(e) => {
                    tracing::debug!("no texture for the camera's picture: {e}");
                    return Ok(());
                }
            };
        let shown = match texture.update(None, &self.pixels, row) {
            Ok(()) => canvas.copy(&texture, None, Some(rect)),
            Err(e) => {
                tracing::debug!("cannot fill the camera's picture: {e}");
                Ok(())
            }
        };
        free(texture);
        shown
    }
}

/// Frees a texture made this frame.
#[expect(
    unsafe_code,
    reason = "with `unsafe_textures` a texture is freed by hand; this one was made on the canvas \
              drawing this frame, whose renderer is alive"
)]
fn free(texture: sdl3::render::Texture) {
    // SAFETY: made on the only renderer, which is drawing this frame.
    unsafe { texture.destroy() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_told_apart_by_their_number() {
        let a = CameraPicture {
            width: 2,
            height: 1,
            pixels: vec![0; 8],
            serial: 1,
        };
        let mut b = a.clone();
        b.pixels = vec![255; 8];
        assert_eq!(a, b, "the same number is the same picture");
        b.serial = 2;
        assert_ne!(a, b);
        assert!((CameraPicture::waiting(640, 360).aspect() - 0.5625).abs() < 1e-6);
    }
}
