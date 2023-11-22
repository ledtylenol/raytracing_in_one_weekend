use crate::vec::*;

type Color = Vec3;

pub fn write_color(pixel_color: Color, samples_per_pixel: i32) {
    let mut r = pixel_color.x;
    let mut g = pixel_color.y;
    let mut b = pixel_color.z;

    let scale = 1.0 / samples_per_pixel as f64;
    r *= scale;
    g *= scale;
    b *= scale;

    r = linear_to_gamma(r);
    g = linear_to_gamma(g);
    b = linear_to_gamma(b);
    println!(
        "{} {} {}",
        (255.999 * r.clamp(0.0, 1.0)) as i32,
        (255.999 * g.clamp(0.0, 1.0)) as i32,
        (255.999 * b.clamp(0.0, 1.0)) as i32
    );
}

fn linear_to_gamma(linear_comp: f64) -> f64 {
    linear_comp.sqrt()
}
