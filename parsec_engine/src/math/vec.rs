//! Module responsible for floating-point vector types.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use serde::{Deserialize, Serialize};

/// A two-dimensional vector of `f32` components.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec2f {
    /// The x component.
    pub x: f32,
    /// The y component.
    pub y: f32,
}

/// A three-dimensional vector of `f32` components.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec3f {
    /// The x component.
    pub x: f32,
    /// The y component.
    pub y: f32,
    /// The z component.
    pub z: f32,
}

/// A four-dimensional vector of `f32` components.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec4f {
    /// The x component.
    pub x: f32,
    /// The y component.
    pub y: f32,
    /// The z component.
    pub z: f32,
    /// The w component.
    pub w: f32,
}

/// A two-dimensional vector of `f64` components.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec2d {
    /// The x component.
    pub x: f64,
    /// The y component.
    pub y: f64,
}

/// A three-dimensional vector of `f64` components.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec3d {
    /// The x component.
    pub x: f64,
    /// The y component.
    pub y: f64,
    /// The z component.
    pub z: f64,
}

impl Add for Vec2f {
    type Output = Vec2f;
    fn add(self, rhs: Self) -> Self::Output { Vec2f::new(self.x + rhs.x, self.y + rhs.y) }
}

impl AddAssign for Vec2f {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for Vec3f {
    type Output = Vec3f;
    fn add(self, rhs: Self) -> Self::Output {
        Vec3f::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vec3f {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Add for Vec2d {
    type Output = Vec2d;
    fn add(self, rhs: Self) -> Self::Output { Vec2d::new(self.x + rhs.x, self.y + rhs.y) }
}

impl AddAssign for Vec2d {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for Vec3d {
    type Output = Vec3d;
    fn add(self, rhs: Self) -> Self::Output {
        Vec3d::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vec3d {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Div for Vec2f {
    type Output = Vec2f;
    fn div(self, rhs: Self) -> Self::Output { Vec2f::new(self.x / rhs.x, self.y / rhs.y) }
}

impl Div<f32> for Vec2f {
    type Output = Vec2f;
    fn div(self, rhs: f32) -> Self::Output { Vec2f::new(self.x / rhs, self.y / rhs) }
}

impl DivAssign for Vec2f {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

impl DivAssign<f32> for Vec2f {
    fn div_assign(&mut self, rhs: f32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div for Vec3f {
    type Output = Vec3f;
    fn div(self, rhs: Self) -> Self::Output {
        Vec3f::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl Div<f32> for Vec3f {
    type Output = Vec3f;
    fn div(self, rhs: f32) -> Self::Output { Vec3f::new(self.x / rhs, self.y / rhs, self.z / rhs) }
}

impl DivAssign for Vec3f {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
        self.z /= rhs.z;
    }
}

impl DivAssign<f32> for Vec3f {
    fn div_assign(&mut self, rhs: f32) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Div for Vec2d {
    type Output = Vec2d;
    fn div(self, rhs: Self) -> Self::Output { Vec2d::new(self.x / rhs.x, self.y / rhs.y) }
}

impl Div<f64> for Vec2d {
    type Output = Vec2d;
    fn div(self, rhs: f64) -> Self::Output { Vec2d::new(self.x / rhs, self.y / rhs) }
}

impl DivAssign for Vec2d {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

impl DivAssign<f64> for Vec2d {
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div for Vec3d {
    type Output = Vec3d;
    fn div(self, rhs: Self) -> Self::Output {
        Vec3d::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl Div<f64> for Vec3d {
    type Output = Vec3d;
    fn div(self, rhs: f64) -> Self::Output { Vec3d::new(self.x / rhs, self.y / rhs, self.z / rhs) }
}

impl DivAssign for Vec3d {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
        self.z /= rhs.z;
    }
}

impl DivAssign<f64> for Vec3d {
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Mul<f32> for Vec2f {
    type Output = Vec2f;
    fn mul(self, rhs: f32) -> Self::Output { Vec2f::new(self.x * rhs, self.y * rhs) }
}

impl MulAssign for Vec2f {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl MulAssign<f32> for Vec2f {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul for Vec3f {
    type Output = Vec3f;
    fn mul(self, rhs: Self) -> Self::Output {
        Vec3f::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Mul<f32> for Vec3f {
    type Output = Vec3f;
    fn mul(self, rhs: f32) -> Self::Output { Vec3f::new(self.x * rhs, self.y * rhs, self.z * rhs) }
}

impl MulAssign for Vec3f {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl MulAssign<f32> for Vec3f {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Mul for Vec2d {
    type Output = Vec2d;
    fn mul(self, rhs: Self) -> Self::Output { Vec2d::new(self.x * rhs.x, self.y * rhs.y) }
}

impl Mul<f64> for Vec2d {
    type Output = Vec2d;
    fn mul(self, rhs: f64) -> Self::Output { Vec2d::new(self.x * rhs, self.y * rhs) }
}

impl MulAssign for Vec2d {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl MulAssign<f64> for Vec2d {
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul for Vec3d {
    type Output = Vec3d;
    fn mul(self, rhs: Self) -> Self::Output {
        Vec3d::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Mul<f64> for Vec3d {
    type Output = Vec3d;
    fn mul(self, rhs: f64) -> Self::Output { Vec3d::new(self.x * rhs, self.y * rhs, self.z * rhs) }
}

impl MulAssign for Vec3d {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl MulAssign<f64> for Vec3d {
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Sub for Vec2f {
    type Output = Vec2f;
    fn sub(self, rhs: Self) -> Self::Output { Vec2f::new(self.x - rhs.x, self.y - rhs.y) }
}

impl SubAssign for Vec2f {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub for Vec3f {
    type Output = Vec3f;
    fn sub(self, rhs: Self) -> Self::Output {
        Vec3f::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vec3f {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Sub for Vec2d {
    type Output = Vec2d;
    fn sub(self, rhs: Self) -> Self::Output { Vec2d::new(self.x - rhs.x, self.y - rhs.y) }
}

impl SubAssign for Vec2d {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}
impl Sub for Vec3d {
    type Output = Vec3d;
    fn sub(self, rhs: Self) -> Self::Output {
        Vec3d::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vec3d {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Vec2f {
    /// The zero vector `(0, 0)`.
    pub const ZERO: Vec2f = Vec2f { x: 0.0, y: 0.0 };
    /// The vector with all components set to one, `(1, 1)`.
    pub const ONE: Vec2f = Vec2f { x: 1.0, y: 1.0 };
    /// The unit vector pointing up, `(0, 1)`.
    pub const UP: Vec2f = Vec2f { x: 0.0, y: 1.0 };
    /// The unit vector pointing down, `(0, -1)`.
    pub const DOWN: Vec2f = Vec2f { x: 0.0, y: -1.0 };
    /// The unit vector pointing left.
    pub const LEFT: Vec2f = Vec2f { x: 1.0, y: 0.0 };
    /// The unit vector pointing right.
    pub const RIGHT: Vec2f = Vec2f { x: -1.0, y: 0.0 };

    /// Creates a new vector from its `x` and `y` components.
    pub fn new(x: f32, y: f32) -> Vec2f { Vec2f { x, y } }

    /// Converts a double-precision vector into a single-precision vector.
    pub fn from_vec2d(val: Vec2d) -> Vec2f { Vec2f { x: val.x as f32, y: val.y as f32 } }

    /// Converts this vector into a double-precision vector.
    pub fn to_vec2d(&self) -> Vec2d { Vec2d { x: self.x as f64, y: self.y as f64 } }

    /// Computes the dot product of this vector with another vector.
    pub fn dot(&mut self, vec: Vec2f) -> f32 { self.x * vec.x + self.y * vec.y }

    /// Computes the two-dimensional cross product (perpendicular dot product) with another vector.
    pub fn cross(&mut self, vec: Vec2f) -> f32 { (self.x * vec.y) - (self.y * vec.x) }
}

impl Vec3f {
    /// The zero vector `(0, 0, 0)`.
    pub const ZERO: Vec3f = Vec3f { x: 0.0, y: 0.0, z: 0.0 };
    /// The vector with all components set to one, `(1, 1, 1)`.
    pub const ONE: Vec3f = Vec3f { x: 1.0, y: 1.0, z: 1.0 };
    /// The unit vector pointing up, `(0, 1, 0)`.
    pub const UP: Vec3f = Vec3f { x: 0.0, y: 1.0, z: 0.0 };
    /// The unit vector pointing down, `(0, -1, 0)`.
    pub const DOWN: Vec3f = Vec3f { x: 0.0, y: -1.0, z: 0.0 };
    /// The unit vector pointing left.
    pub const LEFT: Vec3f = Vec3f { x: 1.0, y: 0.0, z: 0.0 };
    /// The unit vector pointing right.
    pub const RIGHT: Vec3f = Vec3f { x: -1.0, y: 0.0, z: 0.0 };
    /// The unit vector pointing forward, `(0, 0, 1)`.
    pub const FORWARD: Vec3f = Vec3f { x: 0.0, y: 0.0, z: 1.0 };
    /// The unit vector pointing backward, `(0, 0, -1)`.
    pub const BACK: Vec3f = Vec3f { x: 0.0, y: 0.0, z: -1.0 };

    /// Creates a new vector from its `x`, `y`, and `z` components.
    pub fn new(x: f32, y: f32, z: f32) -> Vec3f { Vec3f { x, y, z } }

    /// Converts a double-precision vector into a single-precision vector.
    pub fn from_vec3d(val: Vec3d) -> Vec3f {
        Vec3f { x: val.x as f32, y: val.y as f32, z: val.z as f32 }
    }

    /// Converts this vector into a double-precision vector.
    pub fn to_vec3d(&self) -> Vec3d {
        Vec3d { x: self.x as f64, y: self.y as f64, z: self.z as f64 }
    }

    /// Computes the dot product of this vector with another vector.
    pub fn dot(&mut self, vec: Vec3f) -> f32 { self.x * vec.x + self.y * vec.y + self.z * vec.z }

    /// Computes the cross product of this vector with another vector.
    pub fn cross(&mut self, vec: Vec3f) -> Vec3f {
        Vec3f {
            x: (self.y * vec.z) - (self.z * vec.y),
            y: (self.z * vec.x) - (self.x * vec.z),
            z: (self.x * vec.y) - (self.y * vec.x),
        }
    }

    /// Computes the squared Euclidean length of this vector.
    pub fn length_sqr(&mut self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z }

    /// Computes the Euclidean length of this vector.
    pub fn length(&mut self) -> f32 { self.length_sqr().sqrt() }

    /// Returns a unit-length vector pointing in the same direction as this vector.
    pub fn normalize(&mut self) -> Vec3f {
        let len = self.length();
        Vec3f { x: self.x / len, y: self.y / len, z: self.z / len }
    }
}

impl Vec2d {
    /// The zero vector `(0, 0)`.
    pub const ZERO: Vec2d = Vec2d { x: 0.0, y: 0.0 };
    /// The vector with all components set to one, `(1, 1)`.
    pub const ONE: Vec2d = Vec2d { x: 1.0, y: 1.0 };
    /// The unit vector pointing up, `(0, 1)`.
    pub const UP: Vec2d = Vec2d { x: 0.0, y: 1.0 };
    /// The unit vector pointing down, `(0, -1)`.
    pub const DOWN: Vec2d = Vec2d { x: 0.0, y: -1.0 };
    /// The unit vector pointing left.
    pub const LEFT: Vec2d = Vec2d { x: 1.0, y: 0.0 };
    /// The unit vector pointing right.
    pub const RIGHT: Vec2d = Vec2d { x: -1.0, y: 0.0 };

    /// Creates a new vector from its `x` and `y` components.
    pub fn new(x: f64, y: f64) -> Vec2d { Vec2d { x, y } }

    /// Converts a single-precision vector into a double-precision vector.
    pub fn from_vec2f(val: Vec2f) -> Vec2d { Vec2d { x: val.x as f64, y: val.y as f64 } }

    /// Converts this vector into a single-precision vector.
    pub fn to_vec2f(&self) -> Vec2f { Vec2f { x: self.x as f32, y: self.y as f32 } }

    /// Computes the dot product of this vector with another vector.
    pub fn dot(&mut self, vec: Vec2d) -> f64 { self.x * vec.x + self.y * vec.y }

    /// Computes the two-dimensional cross product (perpendicular dot product) with another vector.
    pub fn cross(&mut self, vec: Vec2d) -> f64 { (self.x * vec.y) - (self.y * vec.x) }
}

impl Vec3d {
    /// The zero vector `(0, 0, 0)`.
    pub const ZERO: Vec3d = Vec3d { x: 0.0, y: 0.0, z: 0.0 };
    /// The vector with all components set to one, `(1, 1, 1)`.
    pub const ONE: Vec3d = Vec3d { x: 1.0, y: 1.0, z: 1.0 };
    /// The unit vector pointing up, `(0, 1, 0)`.
    pub const UP: Vec3d = Vec3d { x: 0.0, y: 1.0, z: 0.0 };
    /// The unit vector pointing down, `(0, -1, 0)`.
    pub const DOWN: Vec3d = Vec3d { x: 0.0, y: -1.0, z: 0.0 };
    /// The unit vector pointing left.
    pub const LEFT: Vec3d = Vec3d { x: 1.0, y: 0.0, z: 0.0 };
    /// The unit vector pointing right.
    pub const RIGHT: Vec3d = Vec3d { x: -1.0, y: 0.0, z: 0.0 };
    /// The unit vector pointing forward, `(0, 0, 1)`.
    pub const FORWARD: Vec3d = Vec3d { x: 0.0, y: 0.0, z: 1.0 };
    /// The unit vector pointing backward, `(0, 0, -1)`.
    pub const BACK: Vec3d = Vec3d { x: 0.0, y: 0.0, z: -1.0 };

    /// Creates a new vector from its `x`, `y`, and `z` components.
    pub fn new(x: f64, y: f64, z: f64) -> Vec3d { Vec3d { x, y, z } }

    /// Converts a single-precision vector into a double-precision vector.
    pub fn from_vec3f(val: Vec3f) -> Vec3d {
        Vec3d { x: val.x as f64, y: val.y as f64, z: val.z as f64 }
    }

    /// Converts this vector into a single-precision vector.
    pub fn to_vec3f(&self) -> Vec3f {
        Vec3f { x: self.x as f32, y: self.y as f32, z: self.z as f32 }
    }

    /// Computes the dot product of this vector with another vector.
    pub fn dot(&mut self, vec: Vec3d) -> f64 { self.x * vec.x + self.y * vec.y + self.z * vec.z }

    /// Computes the cross product of this vector with another vector.
    pub fn cross(&mut self, vec: Vec3d) -> Vec3d {
        Vec3d {
            x: (self.y * vec.z) - (self.z * vec.y),
            y: (self.z * vec.x) - (self.x * vec.z),
            z: (self.x * vec.y) - (self.y * vec.x),
        }
    }

    /// Computes the squared Euclidean length of this vector.
    pub fn length_sqr(&mut self) -> f64 { self.x * self.x + self.y * self.y + self.z * self.z }

    /// Computes the Euclidean length of this vector.
    pub fn length(&mut self) -> f64 { self.length_sqr().sqrt() }

    /// Returns a unit-length vector pointing in the same direction as this vector.
    pub fn normalize(&mut self) -> Vec3d {
        let len = self.length();
        Vec3d { x: self.x / len, y: self.y / len, z: self.z / len }
    }
}

impl From<Vec4f> for Vec3f {
    fn from(value: Vec4f) -> Self { Vec3f::new(value.x, value.y, value.z) }
}

impl From<Vec3f> for Vec4f {
    fn from(value: Vec3f) -> Self { Vec4f::new(value.x, value.y, value.z, 1.0) }
}

impl Vec4f {
    /// The zero vector `(0, 0, 0, 0)`.
    pub const ZERO: Vec4f = Vec4f { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
    /// The vector with all components set to one, `(1, 1, 1, 1)`.
    pub const ONE: Vec4f = Vec4f { x: 1.0, y: 1.0, z: 1.0, w: 1.0 };

    /// Creates a new vector from its `x`, `y`, `z`, and `w` components.
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Vec4f { Vec4f { x, y, z, w } }

    /// Computes the squared Euclidean length of the `x`, `y`, and `z` components.
    pub fn length_sqr_xyz(&mut self) -> f32 { self.x * self.x + self.y * self.y + self.z * self.z }

    /// Computes the Euclidean length of the `x`, `y`, and `z` components.
    pub fn length_xyz(&mut self) -> f32 { self.length_sqr_xyz().sqrt() }

    /// Returns a vector with normalized `x`, `y`, and `z` components and an unchanged `w` component.
    pub fn normalize_xyz(&mut self) -> Vec4f {
        let len = self.length_xyz();
        Vec4f { x: self.x / len, y: self.y / len, z: self.z / len, w: self.w }
    }
}
