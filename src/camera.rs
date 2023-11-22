use rand::Rng;
use std::f64::INFINITY;

use crate::{
    color::write_color,
    gen_random,
    hittable::{HitRecord, Hittable},
    rtweekent::Ray,
    vec::*,
};
#[derive(Default)]
pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: u32,
    pub max_depth: u32,
    pub samples_per_pixel: u32,
    image_height: u32,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}
impl Camera {
    fn get_ray(&self, i: u32, j: u32) -> Ray {
        let i = i as f64;
        let j = j as f64;
        let pixel_center = self.pixel00_loc + (i * self.pixel_delta_u) + (j * self.pixel_delta_v);
        let pixel_sample = pixel_center + self.pixel_sample_square();

        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }
    pub fn render<T: Hittable>(&mut self, world: &T) {
        self.initialize();

        print!("P3\n {}  {} \n255\n", self.image_width, self.image_height);

        for j in 0..self.image_height {
            eprintln!(
                "{:.4}% remaining",
                ((self.image_height - j) as f64 / self.image_height as f64) * 100.0
            );
            for i in 0..self.image_width {
                let mut pixel_color = Color::splat(0.0);
                for _sample in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color += Camera::ray_color(&r, world, self.max_depth);
                }
                write_color(pixel_color, self.samples_per_pixel as i32);
            }
        }
    }

    fn pixel_sample_square(&self) -> Vec3 {
        let px = -0.5 + gen_random!();
        let py = -0.5 + gen_random!();

        px * self.pixel_delta_u + py * self.pixel_delta_v
    }
    fn ray_color<T: Hittable>(ray: &Ray, world: &T, depth: u32) -> Color {
        let mut rec = HitRecord::default();

        if depth == 0 {
            return Color::splat(0.0);
        }
        if world.hit(ray, &(0.001..INFINITY), &mut rec) {
            let mut scattered: Ray = Ray::new(Vec3::splat(0.0), Vec3::splat(0.0));
            let mut attenuation: Color = Color::default();

            if rec.mat.scatter(ray, &rec, &mut attenuation, &mut scattered) {
                return attenuation * Camera::ray_color(&scattered, world, depth - 1);
            }
            return Color::splat(0.0);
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
