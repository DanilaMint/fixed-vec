//! Fixed-point mathematics modelled after the [`glam`](https://docs.rs/glam) library.
//!
//! The crate provides vectors, matrices, a quaternion and an affine transform
//! built on top of the [`Fixed`] scalar of the `fixed96q32` crate (1 sign bit,
//! 95 integral bits and 32 fractional bits).
//!
//! The set of types:
//!
//! * [`FixedVec2`], [`FixedVec3`], [`FixedVec4`] — vectors;
//! * [`FixedMat2`], [`FixedMat3`], [`FixedMat4`] — matrices;
//! * [`FixedQuat`] — a quaternion;
//! * [`FixedAffine3A`] — an affine transform.
//!
//! The API follows `glam`: vectors and matrices are stored in column-major
//! order, the matrices describe transformations, and the operator overloads
//! match the component-wise operations.
//!
//! The scalar values of the vectors are available in the `f64` form through
//! the methods with the `_f64` suffix, for example `FixedVec3::length_f64`.
//!
//! # Examples
//!
//! ```
//! use fixed_vec::{FixedMat4, FixedVec3};
//!
//! let translation = FixedMat4::from_translation(FixedVec3::new(
//!     1.0.try_into().unwrap(),
//!     2.0.try_into().unwrap(),
//!     3.0.try_into().unwrap(),
//! ));
//! let point = FixedVec3::new(
//!     0.0.try_into().unwrap(),
//!     0.0.try_into().unwrap(),
//!     0.0.try_into().unwrap(),
//! );
//! assert_eq!(translation.transform_point3(point).x.to_f64(), 1.0);
//! ```

#![no_std]

#[cfg(test)]
extern crate std;

/// The examples of the readme file are checked as the documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

mod affine3;
mod common;
mod euler;
mod mat2;
mod mat3;
mod mat4;
mod quat;
mod vec2;
mod vec3;
mod vec4;

pub use affine3::FixedAffine3A;
pub use euler::FixedEulerRot;
pub use mat2::FixedMat2;
pub use mat3::FixedMat3;
pub use mat4::FixedMat4;
pub use quat::FixedQuat;
pub use vec2::FixedVec2;
pub use vec3::FixedVec3;
pub use vec4::FixedVec4;

/// The scalar type every vector and matrix of the crate is built on.
pub use fixed96q32::Fixed;
