pub use std::f64::consts::PI;
pub use std::f64::INFINITY;

pub use crate::camera::*;
pub use crate::color::*;
pub use crate::constants::*;
pub use crate::hittable::*;
pub use crate::material::*;
pub use crate::material::*;
pub use crate::ray::*;
pub use crate::sphere::*;
pub use crate::vec::*;
pub use rand::thread_rng;
pub use rand::Rng;

pub fn _deg_to_rad(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

pub trait Surrounds<T> {
    fn surrounds(&self, x: &T) -> bool;
}

impl<T: PartialOrd> Surrounds<T> for std::ops::Range<T> {
    fn surrounds(&self, x: &T) -> bool {
        self.start < *x && *x < self.end
    }
}

#[macro_export]
macro_rules! gen_random {
    () => {
        rand::thread_rng().gen_range(0.0..1.0)
    };
    ($expr: expr) => {
        rand::thread_rng().gen_range($expr)
    };
}
