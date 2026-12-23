//! Integer vector types.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use serde::{Deserialize, Serialize};

/// A two-dimensional integer vector with `i32` components.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec2i {
    /// The x component.
    pub x: i32,
    /// The y component.
    pub y: i32,
}

/// A three-dimensional integer vector with `i32` components.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(C)]
pub struct Vec3i {
    /// The x component.
    pub x: i32,
    /// The y component.
    pub y: i32,
    /// The z component.
    pub z: i32,
}

impl Add for Vec2i {
    type Output = Vec2i;
    /// Adds two vectors component-wise.
    ///
    /// # Panics
    ///
    /// Panics on `i32` addition overflow when overflow checks are enabled.
    fn add(self, rhs: Self) -> Self::Output { Vec2i::new(self.x + rhs.x, self.y + rhs.y) }
}

impl AddAssign for Vec2i {
    /// Adds `rhs` component-wise to this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` addition overflow when overflow checks are enabled.
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add for Vec3i {
    type Output = Vec3i;
    /// Adds two vectors component-wise.
    ///
    /// # Panics
    ///
    /// Panics on `i32` addition overflow when overflow checks are enabled.
    fn add(self, rhs: Self) -> Self::Output {
        Vec3i::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vec3i {
    /// Adds `rhs` component-wise to this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` addition overflow when overflow checks are enabled.
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Div for Vec2i {
    type Output = Vec2i;
    /// Divides this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is zero, or on overflow when dividing
    /// `i32::MIN` by `-1`.
    fn div(self, rhs: Self) -> Self::Output { Vec2i::new(self.x / rhs.x, self.y / rhs.y) }
}

impl Div<i32> for Vec2i {
    type Output = Vec2i;
    /// Divides each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if `rhs` is zero, or on overflow when dividing `i32::MIN` by `-1`.
    fn div(self, rhs: i32) -> Self::Output { Vec2i::new(self.x / rhs, self.y / rhs) }
}

impl DivAssign for Vec2i {
    /// Divides this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is zero, or on overflow when dividing
    /// `i32::MIN` by `-1`.
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
    }
}

impl DivAssign<i32> for Vec2i {
    /// Divides each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if `rhs` is zero, or on overflow when dividing `i32::MIN` by `-1`.
    fn div_assign(&mut self, rhs: i32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Div for Vec3i {
    type Output = Vec3i;
    /// Divides this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is zero, or on overflow when dividing
    /// `i32::MIN` by `-1`.
    fn div(self, rhs: Self) -> Self::Output {
        Vec3i::new(self.x / rhs.x, self.y / rhs.y, self.z / rhs.z)
    }
}

impl Div<i32> for Vec3i {
    type Output = Vec3i;
    /// Divides each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if `rhs` is zero, or on overflow when dividing `i32::MIN` by `-1`.
    fn div(self, rhs: i32) -> Self::Output { Vec3i::new(self.x / rhs, self.y / rhs, self.z / rhs) }
}

impl DivAssign for Vec3i {
    /// Divides this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if any component of `rhs` is zero, or on overflow when dividing
    /// `i32::MIN` by `-1`.
    fn div_assign(&mut self, rhs: Self) {
        self.x /= rhs.x;
        self.y /= rhs.y;
        self.z /= rhs.z;
    }
}

impl DivAssign<i32> for Vec3i {
    /// Divides each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics if `rhs` is zero, or on overflow when dividing `i32::MIN` by `-1`.
    fn div_assign(&mut self, rhs: i32) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl Mul<i32> for Vec2i {
    type Output = Vec2i;
    /// Multiplies each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul(self, rhs: i32) -> Self::Output { Vec2i::new(self.x * rhs, self.y * rhs) }
}

impl MulAssign for Vec2i {
    /// Multiplies this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

impl MulAssign<i32> for Vec2i {
    /// Multiplies each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul_assign(&mut self, rhs: i32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl Mul for Vec3i {
    type Output = Vec3i;
    /// Multiplies two vectors component-wise.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul(self, rhs: Self) -> Self::Output {
        Vec3i::new(self.x * rhs.x, self.y * rhs.y, self.z * rhs.z)
    }
}

impl Mul<i32> for Vec3i {
    type Output = Vec3i;
    /// Multiplies each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul(self, rhs: i32) -> Self::Output { Vec3i::new(self.x * rhs, self.y * rhs, self.z * rhs) }
}

impl MulAssign for Vec3i {
    /// Multiplies this vector component-wise by `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul_assign(&mut self, rhs: Self) {
        self.x *= rhs.x;
        self.y *= rhs.y;
        self.z *= rhs.z;
    }
}

impl MulAssign<i32> for Vec3i {
    /// Multiplies each component of this vector by the scalar `rhs`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow when overflow checks are enabled.
    fn mul_assign(&mut self, rhs: i32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Sub for Vec2i {
    type Output = Vec2i;
    /// Subtracts two vectors component-wise.
    ///
    /// # Panics
    ///
    /// Panics on `i32` subtraction overflow when overflow checks are enabled.
    fn sub(self, rhs: Self) -> Self::Output { Vec2i::new(self.x - rhs.x, self.y - rhs.y) }
}

impl SubAssign for Vec2i {
    /// Subtracts `rhs` component-wise from this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` subtraction overflow when overflow checks are enabled.
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Sub for Vec3i {
    type Output = Vec3i;
    /// Subtracts two vectors component-wise.
    ///
    /// # Panics
    ///
    /// Panics on `i32` subtraction overflow when overflow checks are enabled.
    fn sub(self, rhs: Self) -> Self::Output {
        Vec3i::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vec3i {
    /// Subtracts `rhs` component-wise from this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` subtraction overflow when overflow checks are enabled.
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Vec2i {
    /// The zero vector `(0, 0)`.
    pub const ZERO: Vec2i = Vec2i { x: 0, y: 0 };
    /// The vector with all components equal to `1`, `(1, 1)`.
    pub const ONE: Vec2i = Vec2i { x: 1, y: 1 };
    /// The up direction `(0, 1)`.
    pub const UP: Vec2i = Vec2i { x: 0, y: 1 };
    /// The down direction `(0, -1)`.
    pub const DOWN: Vec2i = Vec2i { x: 0, y: -1 };
    /// The left direction `(1, 0)`.
    pub const LEFT: Vec2i = Vec2i { x: 1, y: 0 };
    /// The right direction `(-1, 0)`.
    pub const RIGHT: Vec2i = Vec2i { x: -1, y: 0 };

    /// Creates a new 2D integer vector from its components.
    pub fn new(x: i32, y: i32) -> Vec2i { Vec2i { x, y } }

    /// Computes the dot product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// addition overflow when summing the component products.
    pub fn dot(&mut self, vec: Vec2i) -> i32 { self.x * vec.x + self.y * vec.y }

    /// Computes the 2D cross product (z component of the 3D cross product) with `vec`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// subtraction overflow when subtracting the component products.
    pub fn cross(&mut self, vec: Vec2i) -> i32 { (self.x * vec.y) - (self.y * vec.x) }

    /// Computes the squared length (magnitude squared) of this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// addition overflow when summing the squared components.
    pub fn length_sqr(&mut self) -> i32 { self.x * self.x + self.y * self.y }
}

impl Vec3i {
    /// The zero vector `(0, 0, 0)`.
    pub const ZERO: Vec3i = Vec3i { x: 0, y: 0, z: 0 };
    /// The vector with all components equal to `1`, `(1, 1, 1)`.
    pub const ONE: Vec3i = Vec3i { x: 1, y: 1, z: 1 };
    /// The up direction `(0, 1, 0)`.
    pub const UP: Vec3i = Vec3i { x: 0, y: 1, z: 0 };
    /// The down direction `(0, -1, 0)`.
    pub const DOWN: Vec3i = Vec3i { x: 0, y: -1, z: 0 };
    /// The left direction `(1, 0, 0)`.
    pub const LEFT: Vec3i = Vec3i { x: 1, y: 0, z: 0 };
    /// The right direction `(-1, 0, 0)`.
    pub const RIGHT: Vec3i = Vec3i { x: -1, y: 0, z: 0 };
    /// The forward direction `(0, 0, 1)`.
    pub const FORWARD: Vec3i = Vec3i { x: 0, y: 0, z: 1 };
    /// The backward direction `(0, 0, -1)`.
    pub const BACK: Vec3i = Vec3i { x: 0, y: 0, z: -1 };

    /// Creates a new 3D integer vector from its components.
    pub fn new(x: i32, y: i32, z: i32) -> Vec3i { Vec3i { x, y, z } }

    /// Computes the dot product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// addition overflow when summing the component products.
    pub fn dot(&mut self, vec: Vec3i) -> i32 { self.x * vec.x + self.y * vec.y + self.z * vec.z }

    /// Computes the 3D cross product of this vector and `vec`.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// subtraction overflow when subtracting the component products.
    pub fn cross(&mut self, vec: Vec3i) -> Vec3i {
        Vec3i {
            x: (self.y * vec.z) - (self.z * vec.y),
            y: (self.z * vec.x) - (self.x * vec.z),
            z: (self.x * vec.y) - (self.y * vec.x),
        }
    }

    /// Computes the squared length (magnitude squared) of this vector.
    ///
    /// # Panics
    ///
    /// Panics on `i32` multiplication overflow (when overflow checks are enabled) or
    /// addition overflow when summing the squared components.
    pub fn length_sqr(&mut self) -> i32 { self.x * self.x + self.y * self.y + self.z * self.z }
}
