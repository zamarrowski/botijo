use std::fmt;

/// A square picture of a bot, with its pixels in rows from the top left
/// corner. What is around the bot is transparent.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Picture {
    pub(super) side: u32,
    pub(super) margin: u32,
    pub(super) pixels: Vec<u8>,
}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { side, margin, .. } = self;

        f.debug_struct("Picture")
            .field("side", side)
            .field("margin", margin)
            .finish_non_exhaustive()
    }
}

impl Picture {
    /// Width and height, in pixels. It includes the margin of both sides.
    pub fn side(&self) -> u32 {
        self.side
    }

    /// Pixels on each side of the canvas of the drawing. Put the picture that
    /// far up and to the left from where the bot goes.
    pub fn margin(&self) -> u32 {
        self.margin
    }

    /// Red, green, blue and alpha of each pixel, from 0 to 255. Colours are
    /// multiplied by their alpha already, as whoever mixes pictures wants.
    pub fn premultiplied(&self) -> &[u8] {
        &self.pixels
    }

    /// Red, green, blue and alpha of each pixel, from 0 to 255, with colours
    /// as they are. This is what a PNG and most libraries want.
    pub fn straight(&self) -> Vec<u8> {
        let mut pixels = self.pixels.clone();

        for [red, green, blue, alpha] in pixels.as_chunks_mut().0 {
            let alpha = u32::from(*alpha);

            if alpha == 0 || alpha == 255 {
                continue;
            }

            for channel in [red, green, blue] {
                *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }

        pixels
    }

    /// Red, green, blue and alpha of a pixel, as in
    /// [`premultiplied`](Self::premultiplied). Outside of the picture there is
    /// nothing, so it is transparent.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= self.side || y >= self.side {
            return [0; 4];
        }

        let at = (y as usize * self.side as usize + x as usize) * 4;

        [0, 1, 2, 3].map(|channel| self.pixels[at + channel])
    }

    /// The picture as a PNG file. A picture with no pixels has none to save, so
    /// it turns into a single transparent one.
    #[cfg(feature = "png")]
    pub fn png(&self) -> Vec<u8> {
        let side = self.side.max(1);
        let mut pixels = self.straight();
        let mut file = Vec::new();

        pixels.resize(side as usize * side as usize * 4, 0);

        let mut encoder = png::Encoder::new(&mut file, side, side);

        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);

        // There is always room in memory, and as many pixels as it expects.
        let _ = encoder.write_header().and_then(|mut file| file.write_image_data(&pixels));

        file
    }
}
