use png::{BitDepth, ColorType, Compression, Encoder, EncodingError, Filter};

use super::palette::Color;

/// A PNG file with a picture of that many pixels, across and down, which says
/// which colour of a palette each one has.
pub(super) fn png_of(
    size: [usize; 2],
    palette: &[Color],
    places: &[u8],
) -> Result<Vec<u8>, EncodingError> {
    let mut file = Vec::new();
    let [width, height] = size.map(|length| length as u32);
    let mut order: Vec<usize> = (0..palette.len()).collect();
    let mut ranks = [0; 256];

    // Files are lighter when similar colours are next to each other, and only
    // those before the first one that is solid have to say how solid they are.
    order.sort_by_key(|place| {
        let [red, green, blue, alpha] = palette[*place].map(u16::from);

        (alpha == 255, red * 3 + green * 6 + blue)
    });

    for (rank, place) in order.iter().enumerate() {
        ranks[*place] = rank as u8;
    }

    let colors = order.iter().map(|place| palette[*place]);
    let places: Vec<u8> = places.iter().map(|place| ranks[usize::from(*place)]).collect();
    let mut encoder = Encoder::new(&mut file, width, height);

    encoder.set_color(ColorType::Indexed);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_palette(colors.clone().flat_map(straight).collect::<Vec<u8>>());
    encoder.set_trns(
        colors.map(|color| color[3]).take_while(|alpha| *alpha < 255).collect::<Vec<u8>>(),
    );
    encoder.set_compression(Compression::Balanced);
    encoder.set_filter(Filter::NoFilter);

    let mut writer = encoder.write_header()?;

    writer.write_image_data(&places)?;
    writer.finish()?;
    Ok(file)
}

/// The colour itself, which is how files have it.
fn straight([red, green, blue, alpha]: Color) -> [u8; 3] {
    let alpha = u16::from(alpha).max(1);

    [red, green, blue]
        .map(|channel| ((u16::from(channel) * 255 + alpha / 2) / alpha).min(255) as u8)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use png::{Decoder, Transformations};

    use super::*;

    #[test]
    fn should_write_a_file_with_the_same_picture() {
        let palette = [[200, 100, 0, 255], [0; 4], [64, 0, 0, 128], [10, 20, 30, 255]];
        let file = png_of([3, 2], &palette, &[0, 1, 2, 3, 3, 0]).expect("it writes it");
        let mut decoder = Decoder::new(Cursor::new(file));

        decoder.set_transformations(Transformations::EXPAND);

        let mut reader = decoder.read_info().expect("it is a PNG");
        let mut pixels = vec![0; 3 * 2 * 4];

        reader.next_frame(&mut pixels).expect("it has a picture");
        assert_eq!(
            pixels.as_chunks().0,
            [
                [200, 100, 0, 255],
                [0, 0, 0, 0],
                [128, 0, 0, 128],
                [10, 20, 30, 255],
                [10, 20, 30, 255],
                [200, 100, 0, 255]
            ]
        );
    }
}
