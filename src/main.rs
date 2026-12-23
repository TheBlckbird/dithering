use std::{env::args, error::Error};

use image::{GenericImageView, ImageBuffer, ImageReader, Luma, Rgba};

const DITHER_QUAD_SIZE: u32 = 4;
#[rustfmt::skip]
const DITHER_MAP: [[u8; 4]; 4] = [
    [ 0, 12,  3, 15],
    [ 8,  4, 11,  7],
    [ 2, 14,  1, 13],
    [10,  6,  9,  5],
];

fn main() -> Result<(), Box<dyn Error>> {
    let input_path = args().nth(1).unwrap();
    let output_path = args().nth(2).unwrap();

    let input = ImageReader::open(input_path)?.decode()?;
    let mut output = ImageBuffer::<Luma<u8>, _>::new(input.width(), input.height());

    for x_quadrant in 0..(input.width() as f32 / DITHER_QUAD_SIZE as f32).ceil() as u32 {
        for y_quadrant in 0..(input.height() as f32 / DITHER_QUAD_SIZE as f32).ceil() as u32 {
            let mut pixels_in_quadrant = Vec::new();

            for delta_x in 0..(input.width() - x_quadrant * DITHER_QUAD_SIZE).clamp(0, 4) {
                for delta_y in 0..(input.height() - y_quadrant * DITHER_QUAD_SIZE).clamp(0, 4) {
                    let x = x_quadrant * DITHER_QUAD_SIZE + delta_x;
                    let y = y_quadrant * DITHER_QUAD_SIZE + delta_y;

                    pixels_in_quadrant.push(input.get_pixel(x, y));
                }
            }

            let mut luminance_sum = 0.0;

            for &Rgba([r, g, b, a]) in &pixels_in_quadrant {
                let luminance = (0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64)
                    * (a as f64 / u8::MAX as f64);
                luminance_sum += luminance;
            }
            let luminance = (luminance_sum / pixels_in_quadrant.len() as f64).round();
            let luminance = (luminance * 16. / 255.) as u8;

            for delta_x in 0..(input.width() - x_quadrant * DITHER_QUAD_SIZE).clamp(0, 4) {
                for delta_y in 0..(input.height() - y_quadrant * DITHER_QUAD_SIZE).clamp(0, 4) {
                    let dither_index = DITHER_MAP[delta_y as usize][delta_x as usize];

                    let pixel = Luma([if dither_index < luminance {
                        u8::MAX
                    } else {
                        u8::MIN
                    }]);

                    output.put_pixel(
                        x_quadrant * DITHER_QUAD_SIZE + delta_x,
                        y_quadrant * DITHER_QUAD_SIZE + delta_y,
                        pixel,
                    );
                }
            }
        }
    }

    output.save(output_path)?;

    Ok(())
}
