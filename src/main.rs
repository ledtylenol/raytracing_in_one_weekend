mod camera;
mod color;
mod constants;
mod hittable;
mod material;
mod ray;
mod rtweekent;
mod sphere;
mod vec;
use std::rc::Rc;

use image::{DynamicImage, GenericImageView, Rgba};
use rtweekent::*;

fn ppm_to_png(ppm_path: &str, png_path: &str) -> Result<(), image::ImageError> {
    // Load the PPM image
    let ppm_image = image::open(ppm_path)?;

    // Convert the image to RGBA format (required for PNG)
    let rgba_image = ppm_image.to_rgba8();

    // Save the image in PNG format (relative path without slashes)
    rgba_image.save(png_path)?;
    Ok(())
}
fn main() -> Result<(), image::ImageError> {
    let mut world = HittableList::default();

    let material_ground: Rc<dyn MaterialTrait> = Rc::new(Lambertian::from_rgb(0.8, 0.8, 0.0));
    let material_center: Rc<dyn MaterialTrait> = Rc::new(Lambertian::from_rgb(0.1, 0.2, 0.5));
    let material_left: Rc<dyn MaterialTrait> = Rc::new(Dielectric::new(1.5));
    let material_right: Rc<dyn MaterialTrait> = Rc::new(Metal::from_rgbf(0.8, 0.6, 0.2, 0.0));

    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(0.0, -100.5, -1.0),
        100.0,
        Rc::clone(&material_ground),
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(0.0, 0.0, -1.0),
        0.5,
        Rc::clone(&material_center),
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(-1.0, 0.0, -1.0),
        0.5,
        Rc::clone(&material_left),
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(-1.0, 0.0, -1.0),
        -0.4,
        Rc::clone(&material_left),
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(1.0, 0.0, -1.0),
        0.5,
        Rc::clone(&material_right),
    )));
    let mut camera = Camera::default();

    camera.aspect_ratio = 16.0 / 9.0;
    camera.image_width = 1920;
    camera.samples_per_pixel = 100;
    camera.max_depth = 10;

    camera.render(&world);
    let path1 = "image.ppm";
    let path2 = "image.png";

    ppm_to_png(path1, path2)?;
    eprintln!("Done");
    Ok(())
}
