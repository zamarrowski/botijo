//! Saves bots as PNG files, where the command runs.
//!
//! ```sh
//! cargo run --release --features png --example png -- ada                 # ada.png
//! cargo run --release --features png --example png -- ada plush sleeping  # with a finish and a state
//! cargo run --release --features png --example png                        # sheet.png, with all of them
//! ```

use std::{env, error::Error, fs, time::Instant};

use botijo::{Drawing, Finish, Options, Painter, Picture, Rgb, State};

/// How large a bot is on its own, and on a sheet, and the room around it.
const SIZE: u32 = 512;
const CELL: u32 = 96;
const MARGIN: f64 = 0.125;

const LIGHT: Rgb = Rgb(0xfa, 0xfa, 0xfa);
const DARK: Rgb = Rgb(0x14, 0x14, 0x18);

/// A bot with whatever finish and state the words after its name say.
fn bot_called(name: &str, words: &[String]) -> Result<Options, String> {
    words.iter().try_fold(Options::new(name).size(SIZE.into()), |options, word| {
        if let Ok(finish) = word.parse::<Finish>() {
            Ok(options.finish(finish))
        } else if let Ok(state) = word.parse::<State>() {
            Ok(options.state(state))
        } else {
            Err(format!("there is no finish or state called \"{word}\""))
        }
    })
}

/// A pixel with the one of a bot over it, which is multiplied by its alpha.
fn over(pixel: [u8; 3], [red, green, blue, alpha]: [u8; 4]) -> [u8; 3] {
    let left = 255 - u32::from(alpha);
    let under = pixel.map(|channel| ((u32::from(channel) * left + 127) / 255) as u8);

    [under[0] + red, under[1] + green, under[2] + blue]
}

/// Many bots on the same picture, which has no transparent pixels.
struct Sheet {
    width: usize,
    pixels: Vec<[u8; 3]>,
}

impl Sheet {
    /// Adds rows of pixels at the bottom, all of the same colour. Returns which
    /// one is the first.
    fn grow(&mut self, rows: usize, Rgb(red, green, blue): Rgb) -> usize {
        let top = self.pixels.len() / self.width;

        self.pixels.resize((top + rows) * self.width, [red, green, blue]);
        top
    }

    /// Puts a picture over what there is.
    fn put(&mut self, picture: &Picture, left: usize, top: usize) {
        let side = picture.side() as usize;
        let rows = picture.premultiplied().as_chunks::<4>().0.chunks_exact(side);

        for (row, colors) in rows.enumerate() {
            let start = (top + row) * self.width + left;

            for (pixel, color) in self.pixels[start..start + side].iter_mut().zip(colors) {
                *pixel = over(*pixel, *color);
            }
        }
    }

    fn png(&self) -> Result<Vec<u8>, png::EncodingError> {
        let mut file = Vec::new();
        let [width, height] = [self.width, self.pixels.len() / self.width].map(|side| side as u32);
        let mut encoder = png::Encoder::new(&mut file, width, height);

        encoder.set_color(png::ColorType::Rgb);
        encoder.write_header()?.write_image_data(self.pixels.as_flattened())?;
        Ok(file)
    }
}

/// Every finish in every state, on light and then on dark. Each bot is called
/// like its state, so there is a bit of everything.
fn sheet() -> Sheet {
    let mut painter = Painter::new().margin(MARGIN);
    let side = CELL as usize + (f64::from(CELL) * MARGIN) as usize * 2;
    let mut sheet = Sheet { width: State::ALL.len() * side, pixels: Vec::new() };

    for (back, text) in [(LIGHT, DARK), (DARK, LIGHT)] {
        // The eyes of a bot of glass are as the text around it.
        painter.set_text_color(text);

        for finish in Finish::ALL {
            let top = sheet.grow(side, back);

            for (column, state) in State::ALL.iter().enumerate() {
                let bot = Options::new(state.to_string()).finish(*finish).state(*state);
                let drawing = Drawing::still(&bot.size(CELL.into()));

                sheet.put(painter.paint(&drawing, CELL), column * side, top);
            }
        }
    }

    sheet
}

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = env::args().skip(1).collect();
    let start = Instant::now();
    let (file, png) = match words.split_first() {
        Some((name, words)) => {
            let drawing = Drawing::still(&bot_called(name, words)?);
            let mut painter = Painter::new().margin(MARGIN);

            (format!("{}.png", name.replace(['/', '\\'], "-")), painter.paint(&drawing, SIZE).png())
        }
        None => ("sheet.png".to_owned(), sheet().png()?),
    };

    fs::write(&file, &png)?;
    println!("{file}, {:.1} kB in {:.1?}", png.len() as f64 / 1000.0, start.elapsed());

    Ok(())
}
