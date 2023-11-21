use std::f64::INFINITY;

use crate::{
    color::write_color,
    hittable::{HitRecord, Hittable},
    rtweekent::Ray,
    vec::*,
};
#[derive(Default)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: u32,
    image_height: u32,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}
impl Camera {
    pub fn render<T: Hittable>(&mut self, world: &T) {
        self.initialize();

        print!("P3\n {}  {} \n255\n", self.image_width, self.image_height);

        for j in 0..self.image_height {
            for i in 0..self.image_width {
                let i = i as f64;
                let j = j as f64;
                let pixel_center =
                    self.pixel00_loc + (i * self.pixel_delta_u) + (j * self.pixel_delta_v);
                let ray_direction = pixel_center - self.center;

                let ray = Ray::new(self.center, ray_direction);
                let pixel_color = Camera::ray_color(&ray, world);
                write_color(pixel_color);
            }
        }
    }
    fn ray_color<T: Hittable>(ray: &Ray, world: &T) -> Color {
        let mut rec = HitRecord::default();

        if world.hit(ray, &(0.0..INFINITY), &mut rec) {
            let direction = Vec3::random_on_hemisphere(&rec.normal);
            let r = Ray::new(rec.p, direction);
            return 0.5 * Camera::ray_color(&r, world);
        }
        let unit_dir = unit_vector(&ray.direction);
        let a = 0.5 * (unit_dir.y + 1.0);
        (1.0 - a) * Color::splat(1.0) + a * Color::new_xyz(0.5, 0.7, 1.0)
    }
    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as u32;

        self.image_height = if self.image_height < 1 {
            1
        } else {
            self.image_height
        };

        self.center = Point3::splat(0.0);

        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        let viewport_u = Vec3::new_xyz(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new_xyz(0.0, -viewport_height, 0.0);

        self.pixel_delta_u = viewport_u / self.image_width;
        self.pixel_delta_v = viewport_v / self.image_height;

        let viewport_upper_left = self.center
            - Vec3::new_xyz(0.0, 0.0, focal_length)
            - viewport_u / 2.0
            - viewport_v / 2.0;

        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }
}
