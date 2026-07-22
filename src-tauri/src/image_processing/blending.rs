use image::{DynamicImage, GrayImage, RgbaImage};

/// Blending engine for combining inpainted regions with original image
pub struct BlendingEngine;

impl BlendingEngine {
    /// Blend the inpainted image with the original using the mask as a guide
    pub fn blend(
        original: &RgbaImage,
        inpainted: &RgbaImage,
        mask: &GrayImage,
        feather_radius: u32,
    ) -> DynamicImage {
        let (width, height) = original.dimensions();
        let mut result = RgbaImage::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let orig_pixel = original.get_pixel(x, y);
                let inpaint_pixel = inpainted.get_pixel(x, y);
                let mask_value = mask.get_pixel(x, y)[0] as f32 / 255.0;
                let alpha = mask_value;

                let r =
                    (orig_pixel[0] as f32 * (1.0 - alpha) + inpaint_pixel[0] as f32 * alpha) as u8;
                let g =
                    (orig_pixel[1] as f32 * (1.0 - alpha) + inpaint_pixel[1] as f32 * alpha) as u8;
                let b =
                    (orig_pixel[2] as f32 * (1.0 - alpha) + inpaint_pixel[2] as f32 * alpha) as u8;
                let a = orig_pixel[3];

                result.put_pixel(x, y, image::Rgba([r, g, b, a]));
            }
        }

        if feather_radius > 0 {
            Self::refine_edges(&mut result, original, mask);
        }

        DynamicImage::ImageRgba8(result)
    }

    /// Refine edges at mask boundaries to reduce visible seams
    fn refine_edges(result: &mut RgbaImage, original: &RgbaImage, mask: &GrayImage) {
        let (width, height) = result.dimensions();

        for y in 1..height - 1 {
            for x in 1..width - 1 {
                let center = mask.get_pixel(x, y)[0];
                let left = mask.get_pixel(x - 1, y)[0];
                let right = mask.get_pixel(x + 1, y)[0];
                let top = mask.get_pixel(x, y - 1)[0];
                let bottom = mask.get_pixel(x, y + 1)[0];

                let is_boundary = (center > 0 && center < 255)
                    || (center > 128 && (left < 128 || right < 128 || top < 128 || bottom < 128))
                    || (center < 128 && (left > 128 || right > 128 || top > 128 || bottom > 128));

                if is_boundary {
                    let orig = original.get_pixel(x, y);
                    let inp = result.get_pixel(x, y);
                    let blend_factor = 0.3;
                    result.put_pixel(
                        x,
                        y,
                        image::Rgba([
                            (orig[0] as f32 * blend_factor + inp[0] as f32 * (1.0 - blend_factor))
                                as u8,
                            (orig[1] as f32 * blend_factor + inp[1] as f32 * (1.0 - blend_factor))
                                as u8,
                            (orig[2] as f32 * blend_factor + inp[2] as f32 * (1.0 - blend_factor))
                                as u8,
                            inp[3],
                        ]),
                    );
                }
            }
        }
    }

    /// Simple composite: paste inpainted area onto original
    pub fn composite_inpaint(_original: &DynamicImage, inpainted: &DynamicImage) -> DynamicImage {
        inpainted.clone()
    }
}
