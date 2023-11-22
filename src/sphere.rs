use std::ops::Range;
use std::rc::Rc;

use crate::hittable::*;
use crate::material::MaterialTrait;
use crate::ray::Ray;

use crate::vec::*;
pub struct Sphere {
    pub center: Point3,
    pub radius: f64,
    pub material: Rc<dyn MaterialTrait>,
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: &Range<f64>, rec: &mut HitRecord) -> bool {
        let oc = r.origin - self.center;
        let a = r.direction.length_squared();
        let half_b = dot(&oc, &r.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return false;
        }
        let sqrtd = discriminant.sqrt();
        let mut root = (-half_b - sqrtd) / a;
        let ray_t = ray_t.start..=ray_t.end;
        if !ray_t.contains(&root) {
            root = (-half_b + sqrtd) / a;
            if !ray_t.contains(&root) {
                return false;
            }
        }

        rec.t = root;
        rec.p = r.at(rec.t);
        rec.mat = Rc::clone(&self.material);
        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, &outward_normal);

        true
    }
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, material: Rc<dyn MaterialTrait>) -> Sphere {
        Sphere {
            center,
            radius,
            material,
        }
    }
}
