use image::{ImageReader, imageops::FilterType};

const INPUT: &str = "resources/AppIcon.appiconset/AppIcon-white-inset20-mac-512x512@2x.png";
const OUTPUT_2X: &str = "resources/CaffeinateUI.iconset/icon_512x512@2x.png";
const OUTPUT_1X: &str = "resources/CaffeinateUI.iconset/icon_512x512.png";
const SAMPLES: u32 = 4;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut icon = ImageReader::open(INPUT)?.decode()?.into_rgba8();
    let (width, height) = icon.dimensions();

    if width != height {
        return Err("Input image must be square".into());
    }

    let radius = width as f64 * 0.22;

    for (x, y, pixel) in icon.enumerate_pixels_mut() {
        let mut inside = 0u16;

        for sample_y in 0..SAMPLES {
            for sample_x in 0..SAMPLES {
                let px = x as f64 + (sample_x as f64 + 0.5) / SAMPLES as f64;
                let py = y as f64 + (sample_y as f64 + 0.5) / SAMPLES as f64;

                if inside_rounded_rect(px, py, width as f64, height as f64, radius) {
                    inside += 1;
                }
            }
        }

        pixel.0[3] = ((pixel.0[3] as u16 * inside) / (SAMPLES * SAMPLES) as u16) as u8;
    }

    icon.save(OUTPUT_2X)?;

    let small = image::imageops::resize(&icon, 512, 512, FilterType::Lanczos3);
    small.save(OUTPUT_1X)?;

    println!("Created rounded icon");
    Ok(())
}

fn inside_rounded_rect(x: f64, y: f64, width: f64, height: f64, radius: f64) -> bool {
    let dx = (x - width / 2.0).abs() - (width / 2.0 - radius);
    let dy = (y - height / 2.0).abs() - (height / 2.0 - radius);
    let outside_x = dx.max(0.0);
    let outside_y = dy.max(0.0);

    outside_x * outside_x + outside_y * outside_y <= radius * radius
}
