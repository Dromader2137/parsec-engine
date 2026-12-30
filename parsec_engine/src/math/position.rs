use std::ops::{Add, AddAssign, Sub};

use crate::math::{
    ivec::Vec3i,
    vec::{Vec3d, Vec3f},
};

const CHUNK_SIZE: f64 = (1 << 28) as f64;

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Position {
    pub chunk: Vec3i,
    pub offset: Vec3d,
}

impl Position {
    pub fn new_chunk_offset(chunk: Vec3i, offset: Vec3d) -> Self { Self { chunk, offset } }
    pub fn new_vec3f(vec: Vec3f) -> Self { Self { chunk: Vec3i::ZERO, offset: vec.to_vec3d() } }
    pub fn new_vec3d(vec: Vec3d) -> Self { Self { chunk: Vec3i::ZERO, offset: vec } }

    pub fn to_vec(&self) -> Vec3d {
        Vec3d::new(
            self.chunk.x as f64 * CHUNK_SIZE + self.offset.x,
            self.chunk.y as f64 * CHUNK_SIZE + self.offset.y,
            self.chunk.z as f64 * CHUNK_SIZE + self.offset.z,
        )
    }

    pub fn length_sqr(&self) -> f64 { self.to_vec().length_sqr() }

    pub fn length(&self) -> f64 { self.to_vec().length() }

    pub fn normalize(&self) -> Vec3d { self.to_vec() / self.length() }

    fn fix(&mut self) {
        let mut over = self.offset / CHUNK_SIZE;
        over.x = over.x.floor();
        over.y = over.y.floor();
        over.z = over.z.floor();
        self.offset -= over * CHUNK_SIZE;
        self.chunk += Vec3i::new(over.x as i32, over.y as i32, over.z as i32);
    }
}

impl Add<Vec3d> for Position {
    type Output = Position;
    fn add(mut self, rhs: Vec3d) -> Self::Output {
        self.offset += rhs;
        self.fix();
        self
    }
}

impl AddAssign<Vec3d> for Position {
    fn add_assign(&mut self, rhs: Vec3d) {
        self.offset += rhs;
        self.fix();
    }
}

impl Add<Vec3f> for Position {
    type Output = Position;
    fn add(mut self, rhs: Vec3f) -> Self::Output {
        self.offset += rhs.to_vec3d();
        self.fix();
        self
    }
}

impl AddAssign<Vec3f> for Position {
    fn add_assign(&mut self, rhs: Vec3f) {
        self.offset += rhs.to_vec3d();
        self.fix();
    }
}

impl Sub for Position {
    type Output = Position;
    fn sub(mut self, rhs: Position) -> Self::Output {
        self.offset -= rhs.offset;
        self.chunk -= rhs.chunk;
        self.fix();
        self
    }
}
