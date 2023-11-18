pub use std::f64::consts::PI;
pub use std::f64::INFINITY;

pub use crate::color::*;
pub use crate::hittable::*;
pub use crate::ray::*;
pub use crate::sphere::*;
pub use crate::vec::*;

pub fn deg_to_rad(degrees: f64) -> f64 {
    degrees * PI / 180.0
}
