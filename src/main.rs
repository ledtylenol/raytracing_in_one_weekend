mod color;
mod hittable;
mod ray;
mod rtweekent;
mod sphere;
mod vec;
use rtweekent::*;

const IMAGE_WIDTH: u32 = 1920 * 3;

const ASPECT_RATIO: f64 = 16.0 / 9.0;

const IMAGE_HEIGHT: u32 = if ((IMAGE_WIDTH as f64 / ASPECT_RATIO) as u32) > 1 {
    (IMAGE_WIDTH as f64 / ASPECT_RATIO) as u32
} else {
    1
};

const VIEWPORT_HEIGHT: f64 = 2.0;
const VIEWPORT_WIDTH: f64 = VIEWPORT_HEIGHT * (IMAGE_WIDTH as f64 / IMAGE_HEIGHT as f64);
fn ray_color(ray: &Ray) -> Color {
    let t = todo!();
    if t > 0.0 {
        let n = unit_vector(&(ray.at(t) - Vec3::new_xyz(0.0, 0.0, -1.0)));
        return 0.5 * Color::new_xyz(n.x + 1.0, n.y + 1.0, n.z + 1.0);
    }
    let unit_dir = ray.direction.normalized();
    let a = 0.5 * (unit_dir.y + 1.0);
    (1.0 - a) * Color::splat(1.0) + a * Color::new_xyz(0.5, 0.7, 1.0)
}

fn main() {
    let focal_length = 1.0;
    let camera_center = Point3::splat(0.0);
    let viewport_u = Vec3::new_xyz(VIEWPORT_WIDTH, 0.0, 0.0);
    let viewport_v = Vec3::new_xyz(0.0, -VIEWPORT_HEIGHT, 0.0);

    let pixel_delta_u = viewport_u / IMAGE_WIDTH;
    let pixel_delta_v = viewport_v / IMAGE_HEIGHT;

    let viewport_upper_left =
        camera_center - Vec3::new_xyz(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;

    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_v + pixel_delta_u);
    print!("P3\n {}  {} \n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);
    for j in 0..IMAGE_HEIGHT {
        for i in 0..IMAGE_WIDTH {
            let i = i as f64;
            let j = j as f64;
            let pixel_center = pixel00_loc + (i * pixel_delta_u) + (j * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;

            let ray = Ray::new(camera_center, ray_direction);
            let pixel_color = ray_color(&ray);
            write_color(pixel_color);
        }
    }
    eprintln!("Done");
}
