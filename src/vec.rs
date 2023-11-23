use crate::gen_random;
use crate::vec_random;
use rand::Rng;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub type Color = Vec3;
pub type Point3 = Vec3;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Default for Vec3 {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
impl Vec3 {
    pub fn new_vec(vector: &Vec3) -> Vec3 {
        Vec3 {
            x: vector.x,
            y: vector.y,
            z: vector.z,
        }
    }
    pub fn new_xyz(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }
    pub fn length_squared(&self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }
    pub fn normalized(&self) -> Vec3 {
        Vec3 {
            x: self.x / self.length(),
            y: self.y / self.length(),
            z: self.z / self.length(),
        }
    }
    pub fn splat(val: f64) -> Vec3 {
        Vec3::new_xyz(val, val, val)
    }
    pub fn random_in_unit_sphere() -> Vec3 {
        loop {
            let p = vec_random!(-1.0..1.0);
            if p.length_squared() < 1.0 {
                break p;
            }
        }
    }
    pub fn random_in_unit_disk() -> Vec3 {
        loop {
            let p = vec_random!(-1.0..1.0, -1.0..1.0, 0.0..=0.0);
            if p.length_squared() < 1.0 {
                break p;
            }
        }
    }
    pub fn random_unit_vector() -> Vec3 {
        unit_vector(&Vec3::random_in_unit_sphere())
    }
    pub fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
        let on_unit_sphere = Vec3::random_unit_vector();
        if dot(&on_unit_sphere, normal) > 0.0 {
            return on_unit_sphere;
        }
        -on_unit_sphere
    }
    pub fn near_zero(&self) -> bool {
        let s = 1e-8;
        self.x.abs() < s && self.y.abs() < s && self.z.abs() < s
    }

    pub fn reflect(v: &Vec3, n: &Vec3) -> Vec3 {
        *v - 2.0 * dot(v, n) * *n
    }

    pub fn refract(uv: &Vec3, n: &Vec3, etai_over_etat: f64) -> Vec3 {
        let cos_theta = 1.0f64.min(dot(&-*uv, n));
        let r_out_perp = etai_over_etat * (*uv + cos_theta * *n);
        let r_out_parallel = -((1.0 - r_out_perp.length_squared()).abs().sqrt()) * *n;
        r_out_perp + r_out_parallel
    }
}
impl Neg for Vec3 {
    type Output = Vec3;

    fn neg(self) -> Self::Output {
        Vec3 {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl<T> MulAssign<T> for Vec3
where
    T: Into<f64>,
{
    fn mul_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x *= rhs;
        self.y *= rhs;
        self.x *= rhs;
    }
}
impl<T> SubAssign<T> for Vec3
where
    T: Into<f64>,
{
    fn sub_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x -= rhs;
        self.y -= rhs;
        self.z -= rhs;
    }
}
impl<T> AddAssign<T> for Vec3
where
    T: Into<f64>,
{
    fn add_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x += rhs;
        self.y += rhs;
        self.z += rhs;
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Vec3) {
        *self = *self + rhs;
    }
}

impl<T> DivAssign<T> for Vec3
where
    T: Into<f64>,
{
    fn div_assign(&mut self, rhs: T) {
        let rhs = rhs.into();
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl<T> Add<T> for Vec3
where
    T: Into<f64>,
{
    type Output = Vec3;

    fn add(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        Vec3 {
            x: self.x + rhs,
            y: self.y + rhs,
            z: self.z + rhs,
        }
    }
}
impl Add<Vec3> for f64 {
    type Output = Vec3;

    fn add(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self + rhs.x,
            y: self + rhs.y,
            z: self + rhs.z,
        }
    }
}
impl Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}
impl Add for Vec3 {
    type Output = Vec3;

    fn add(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}
impl<T> Mul<T> for Vec3
where
    T: Into<f64>,
{
    type Output = Vec3;

    fn mul(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}
impl Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self * rhs.x,
            y: self * rhs.y,
            z: self * rhs.z,
        }
    }
}

impl Mul for Vec3 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}
impl<T> Sub<T> for Vec3
where
    T: Into<f64>,
{
    type Output = Vec3;

    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        Vec3 {
            x: self.x - rhs,
            y: self.y - rhs,
            z: self.z - rhs,
        }
    }
}

impl<T> Div<T> for Vec3
where
    T: Into<f64>,
{
    type Output = Vec3;

    fn div(self, rhs: T) -> Self::Output {
        let rhs = rhs.into();
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}
pub fn _cross(u: &Vec3, v: &Vec3) -> Vec3 {
    Vec3 {
        x: u.y * v.z - u.z * v.y,
        y: u.z * v.x - u.x * v.z,
        z: u.x * v.y - u.y * v.x,
    }
}

pub fn dot(u: &Vec3, v: &Vec3) -> f64 {
    u.x * v.x + u.y * v.y + u.z * v.z
}

pub fn unit_vector(v: &Vec3) -> Vec3 {
    *v / v.length()
}
#[macro_export]
macro_rules! vec_random {
    () => {
        Vec3::new_xyz(gen_random!(), gen_random!(), gen_random!())
    };
    ($range:expr) => {{
        Vec3::new_xyz(
            gen_random!($range),
            gen_random!($range),
            gen_random!($range),
        )
    }};
    ($range1:expr, $range2:expr, $range3:expr) => {{
        Vec3::new_xyz(
            gen_random!($range1),
            gen_random!($range2),
            gen_random!($range3),
        )
    }};
}
