use std::mem;

use crate::gen_random;
use crate::vec::{dot, unit_vector, Vec3};
use crate::{hittable::HitRecord, rtweekent::Ray, vec::Color};
use rand::Rng;
#[derive(Clone, Copy, PartialEq)]
pub struct Lambertian {
    pub albedo: Color,
}

pub struct Metal {
    pub albedo: Color,
    pub fuzz: f64,
}

pub struct Dielectric {
    pub index_of_refraction: f64,
}
pub trait MaterialTrait {
    fn scatter(
        &self,
        r_in: &Ray,
        hit_record: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool;
}
impl MaterialTrait for Dielectric {
    fn scatter(
        &self,
        r_in: &Ray,
        hit_record: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let _ = mem::replace(attenuation, Vec3::splat(1.0));
        let refraction_ratio = if hit_record.front_face {
            1.0 / self.index_of_refraction
        } else {
            self.index_of_refraction
        };

        let unit_direction = unit_vector(&r_in.direction);

        let cos_theta = 1.0f64.min(dot(&-unit_direction, &hit_record.normal));
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = refraction_ratio * sin_theta > 1.0;

        let direction = if cannot_refract
            || Dielectric::reflectance(cos_theta, refraction_ratio) > gen_random!()
        {
            Vec3::reflect(&unit_direction, &hit_record.normal)
        } else {
            Vec3::refract(&unit_direction, &hit_record.normal, refraction_ratio)
        };
        let direction = Ray::new(hit_record.p, direction);

        let _ = mem::replace(scattered, direction);
        true
    }
}

impl Dielectric {
    fn reflectance(cosine: f64, ref_idx: f64) -> f64 {
        //shlick stuff
        let mut r0 = (1.0 - ref_idx) / (1.0 + ref_idx);
        r0 = r0 * r0;
        r0 + (1.0 - r0) * (1.0 - cosine).powf(5.0)
    }
    pub fn new(index_of_refraction: f64) -> Dielectric {
        Dielectric {
            index_of_refraction,
        }
    }
}

impl Lambertian {
    pub fn _from_vec(albedo: Vec3) -> Lambertian {
        Lambertian { albedo }
    }
    pub fn from_rgb(x: f64, y: f64, z: f64) -> Lambertian {
        Lambertian {
            albedo: Vec3::new_xyz(x, y, z),
        }
    }
}

impl Metal {
    pub fn _from_vec(albedo: Vec3, fuzz: f64) -> Metal {
        Metal { albedo, fuzz }
    }
    pub fn from_rgbf(x: f64, y: f64, z: f64, fuzz: f64) -> Metal {
        Metal {
            albedo: Vec3::new_xyz(x, y, z),
            fuzz,
        }
    }
}
impl MaterialTrait for Metal {
    fn scatter(
        &self,
        r_in: &Ray,
        hit_record: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let reflected = Vec3::reflect(&r_in.direction, &hit_record.normal);
        let new_ray = Ray::new(
            hit_record.p,
            reflected + self.fuzz * Vec3::random_unit_vector(),
        );
        let _ = mem::replace(scattered, new_ray);
        let _ = mem::replace(attenuation, self.albedo);

        true
    }
}
impl MaterialTrait for Lambertian {
    fn scatter(
        &self,
        _r_in: &Ray,
        hit_record: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let mut scatter_direction = hit_record.normal + Vec3::random_unit_vector();
        if scatter_direction.near_zero() {
            scatter_direction = hit_record.normal;
        }
        let _ = mem::replace(scattered, Ray::new(hit_record.p, scatter_direction));
        let _ = mem::replace(attenuation, self.albedo);
        true
    }
}
