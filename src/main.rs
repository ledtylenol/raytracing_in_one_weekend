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

    //make a big, ground sphere
    let ground_material: Rc<dyn MaterialTrait> = Rc::new(Lambertian::from_rgb(0.5, 0.5, 0.5));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    //make a bunch of small, random spheres that can either be
    //lambertian, metallic or dielectric
    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = gen_random!();
            let center: Point3 = Point3::new_xyz(
                a as f64 + 0.9 * gen_random!(),
                0.2,
                b as f64 + 0.9 * gen_random!(),
            );

            if (center - Point3::new_xyz(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    let albedo = vec_random!() * vec_random!();
                    let material_lambertian = Rc::new(Lambertian::_from_vec(albedo));
                    world.add(Rc::new(Sphere::new(center, 0.2, material_lambertian)));
                } else if choose_mat < 0.95 {
                    let albedo = vec_random!(0.5..1.0);
                    let fuzz = gen_random!(0.0..0.5);
                    let material = Rc::new(Metal::_from_vec(albedo, fuzz));
                    world.add(Rc::new(Sphere::new(center, 0.2, material)));
                } else {
                    let material = Rc::new(Dielectric::new(1.5));
                    world.add(Rc::new(Sphere::new(center, 0.2, material)));
                }
            }
        }
    }
    //make 3 more spheres that are always the same in the same spot

    let material1 = Rc::new(Dielectric::new(1.5));
    world.add(Rc::new(Sphere::new(
        Vec3::new_xyz(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));
    let material2 = Rc::new(Lambertian::from_rgb(0.4, 0.2, 0.1));
    world.add(Rc::new(Sphere::new(
        Vec3::new_xyz(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));
    let material3 = Rc::new(Metal::from_rgbf(0.7, 0.6, 0.5, 0.0));
    world.add(Rc::new(Sphere::new(
        Vec3::new_xyz(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));
    let mut camera = Camera::default();

    //setup camera variables and render
    camera.aspect_ratio = 16.0 / 9.0;
    camera.image_width = 1200;
    camera.samples_per_pixel = 500;
    camera.max_depth = 50;

    camera.vfov = 20.0;
    camera.lookfrom = Point3::new_xyz(13.0, 2.0, 3.0);
    camera.lookat = Point3::new_xyz(0.0, 0.0, 0.0);
    camera.vup = Vec3::new_xyz(0.0, 1.0, 0.0);

    camera.defocus_angle = 0.6;
    camera.focus_dist = 10.0;
    camera.render(&world);
    //set path to convert from ppm to png after the image renders
    let path1 = "image.ppm";
    let path2 = "image.png";

    eprintln!("Finished generating image, converting to png");
    ppm_to_png(path1, path2)?;
    eprintln!("Done");
    Ok(())
}
