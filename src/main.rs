mod camera;
mod color;
mod constants;
mod hittable;
mod ray;
mod rtweekent;
mod sphere;
mod vec;
use std::rc::Rc;

use rtweekent::*;

fn main() {
    let mut world = HittableList::default();

    world.add(Rc::new(Sphere::new(Point3::new_xyz(0.0, 0.0, -1.), 0.5)));
    world.add(Rc::new(Sphere::new(
        Point3::new_xyz(0.0, -100.5, 5.1),
        100.0,
    )));
    let mut camera = Camera::default();

    camera.aspect_ratio = 16.0 / 9.0;
    camera.image_width = 400;

    camera.render(&world);
    eprintln!("Done");
}
