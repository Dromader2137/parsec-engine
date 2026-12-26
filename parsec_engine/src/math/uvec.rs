//! Module responsible for unsigned integer vector types.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use serde::{Deserialize, Serialize};

use crate::math::ivec::{Vec2i, Vec3i};

/// A 2D vector of unsigned 32-bit integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec2u {
    /// The x component.
    pub x: u32,
    /// The y component.
    pub y: u32,
}

/// A 3D vector of unsigned 32-bit integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec3u {
    /// The x component.
    pub x: u32,
    /// The y component.
    pub y: u32,
    /// The z component.
    pub z: u32,
}

impl Add for Vec2u {
    type Output = Vec2u;
    fn add(self, rhs: Self) -> Self::Output { Vec2u::new(self.x + rhs.x, self.y + rhs.y) }
}

impl AddAssign for Vec2u {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for Vec3u {
    type Output = Vec3u;
    fn add(self, rhs: Self) -> Self::Output {
        Vec3u::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vec3u {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Div for Vec2u {
    type Output = Vec2u;
    fn div(self, rhs: Self) -> Self::Output { Vec2u::new(self.x / rhs.x, self.y / rhs.y) }
}

impl Div<u32> for Vec2u {
    type Output = Vec2u;
    fn div(self, rhs: u32) -> Self::Output { Vec2u::new(self.x / rhs, self.y / rhs) }
}

impl DivAssign for Vec2u {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

impl DivAssign<u32> for Vec2u {
    fn div_assign(&mut self, rhs: u32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div for Vec3u {
    type Output = Vec3u;
    fn div(self, rhs: Self) -> Self::Output {
        Vec3u::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl Div<u32> for Vec3u {
    type Output = Vec3u;
    fn div(self, rhs: u32) -> Self::Output { Vec3u::new(self.x / rhs, self.y / rhs, self.z / rhs) }
}

impl DivAssign for Vec3u {
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
        self.z /= rhs.z;
    }
}

impl DivAssign<u32> for Vec3u {
    fn div_assign(&mut self, rhs: u32) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Mul<u32> for Vec2u {
    type Output = Vec2u;
    fn mul(self, rhs: u32) -> Self::Output { Vec2u::new(self.x * rhs, self.y * rhs) }
}

impl MulAssign for Vec2u {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl MulAssign<u32> for Vec2u {
    fn mul_assign(&mut self, rhs: u32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul for Vec3u {
    type Output = Vec3u;
    fn mul(self, rhs: Self) -> Self::Output {
        Vec3u::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Mul<u32> for Vec3u {
    type Output = Vec3u;
    fn mul(self, rhs: u32) -> Self::Output { Vec3u::new(self.x * rhs, self.y * rhs, self.z * rhs) }
}

impl MulAssign for Vec3u {
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl MulAssign<u32> for Vec3u {
    fn mul_assign(&mut self, rhs: u32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Sub for Vec2u {
    type Output = Vec2u;
    fn sub(self, rhs: Self) -> Self::Output { Vec2u::new(self.x - rhs.x, self.y - rhs.y) }
}

impl SubAssign for Vec2u {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub for Vec3u {
    type Output = Vec3u;
    fn sub(self, rhs: Self) -> Self::Output {
        Vec3u::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vec3u {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Vec2u {
    /// The zero vector `(0, 0)`.
    pub const ZERO: Vec2u = Vec2u { x: 0, y: 0 };
    /// The vector `(1, 1)` with all components set to one.
    pub const ONE: Vec2u = Vec2u { x: 1, y: 1 };
    /// The up-axis unit vector `(0, 1)`.
    pub const UP: Vec2u = Vec2u { x: 0, y: 1 };
    /// The left-axis unit vector `(1, 0)`.
    pub const LEFT: Vec2u = Vec2u { x: 1, y: 0 };

    /// Creates a new vector from its components.
    pub fn new(x: u32, y: u32) -> Vec2u { Vec2u { x, y } }

    /// Computes the dot product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// - Panics if the component multiplications or their sum overflow.
    pub fn dot(&mut self, vec: Vec2u) -> u32 { self.x * vec.x + self.y * vec.y }

    /// Computes the 2D cross product (z component) of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// - Panics if the component multiplications overflow or the subtraction underflows.
    pub fn cross(&mut self, vec: Vec2u) -> u32 { (self.x * vec.y) - (self.y * vec.x) }

    /// Computes the squared length of this vector.
    ///
    /// # Panics
    ///
    /// - Panics if the squared components or their sum overflow.
    pub fn length_sqr(&mut self) -> u32 { self.x * self.x + self.y * self.y }

    /// Converts this vector to a signed integer vector.
    pub fn signed(&self) -> Vec2i { Vec2i::new(self.x as i32, self.y as i32) }
}

impl Vec3u {
    /// The zero vector `(0, 0, 0)`.
    pub const ZERO: Vec3u = Vec3u { x: 0, y: 0, z: 0 };
    /// The vector `(1, 1, 1)` with all components set to one.
    pub const ONE: Vec3u = Vec3u { x: 1, y: 1, z: 1 };
    /// The up-axis unit vector `(0, 1, 0)`.
    pub const UP: Vec3u = Vec3u { x: 0, y: 1, z: 0 };
    /// The left-axis unit vector `(1, 0, 0)`.
    pub const LEFT: Vec3u = Vec3u { x: 1, y: 0, z: 0 };
    /// The forward-axis unit vector `(0, 0, 1)`.
    pub const FORWARD: Vec3u = Vec3u { x: 0, y: 0, z: 1 };

    /// Creates a new vector from its components.
    pub fn new(x: u32, y: u32, z: u32) -> Vec3u { Vec3u { x, y, z } }

    /// Computes the dot product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// - Panics if the component multiplications or their sum overflow.
    pub fn dot(&mut self, vec: Vec3u) -> u32 { self.x * vec.x + self.y * vec.y + self.z * vec.z }

    /// Computes the 3D cross product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// - Panics if the component multiplications overflow or any subtraction underflows.
    pub fn cross(&mut self, vec: Vec3u) -> Vec3u {
        Vec3u {
            x: (self.y * vec.z) - (self.z * vec.y),
            y: (self.z * vec.x) - (self.x * vec.z),
            z: (self.x * vec.y) - (self.y * vec.x),
        }
    }

    /// Computes the squared length of this vector.
    ///
    /// # Panics
    ///
    /// - Panics if the squared components or their sum overflow.
    pub fn length_sqr(&mut self) -> u32 { self.x * self.x + self.y * self.y + self.z * self.z }

    /// Converts this vector to a signed integer vector.
    pub fn signed(&self) -> Vec3i { Vec3i::new(self.x as i32, self.y as i32, self.z as i32) }
}
