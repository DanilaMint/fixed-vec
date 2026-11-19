//! An affine transform with fixed-point components.
//!
//! The API follows [`glam::Affine3A`](https://docs.rs/glam/latest/glam/struct.Affine3A.html),
//! but the components are fixed-point numbers of the [`Fixed`] type.
//!
//! The transform consists of a linear part (a 3x3 matrix) and a translation.
//! A point `p` is mapped to `matrix3 * p + translation` and a direction `d` is
//! mapped to `matrix3 * d`.
//!
//! # Examples
//!
//! ```
//! use fixed_vec::{Fixed, FixedAffine3A, FixedQuat, FixedVec3};
//!
//! let transform = FixedAffine3A::from_scale_rotation_translation(
//!     FixedVec3::splat(Fixed::from_int(2)),
//!     FixedQuat::IDENTITY,
//!     FixedVec3::X,
//! );
//! let point = transform.transform_point3(FixedVec3::X);
//! assert!((point.x.to_f64() - 3.0).abs() < 1e-6);
//! ```

use core::ops::{Mul, MulAssign};

use crate::common::recip_or_zero;
use crate::mat3::FixedMat3;
use crate::quat::FixedQuat;
use crate::vec3::FixedVec3;

/// An affine transform.
///
/// The API follows [`glam::Affine3A`](https://docs.rs/glam/latest/glam/struct.Affine3A.html),
/// but the components are fixed-point numbers of the [`Fixed`](crate::Fixed) type.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FixedAffine3A {
    /// The linear part of the transform.
    pub matrix3: FixedMat3,
    /// The translation of the transform.
    pub translation: FixedVec3,
}

impl FixedAffine3A {
    /// The identity transform: the identity matrix and the zero translation.
    pub const IDENTITY: Self = Self {
        matrix3: FixedMat3::IDENTITY,
        translation: FixedVec3::ZERO,
    };

    /// The zero transform: the zero matrix and the zero translation.
    pub const ZERO: Self = Self {
        matrix3: FixedMat3::ZERO,
        translation: FixedVec3::ZERO,
    };

    /// Creates a transform out of a scale, a rotation and a translation.
    ///
    /// The scale is applied to the coordinate axes before the rotation: the vector
    /// is multiplied by the components of `scale` first, then it is rotated by the
    /// quaternion `rotation` and only after that `translation` is added.
    #[inline]
    pub fn from_scale_rotation_translation(
        scale: FixedVec3,
        rotation: FixedQuat,
        translation: FixedVec3,
    ) -> Self {
        let rotation = FixedMat3::from_quat(rotation);

        Self {
            matrix3: FixedMat3::from_cols(
                rotation.x_axis * scale.x,
                rotation.y_axis * scale.y,
                rotation.z_axis * scale.z,
            ),
            translation,
        }
    }

    /// Creates a transform out of a matrix and a translation.
    #[inline]
    pub const fn from_matrix_translation(matrix3: FixedMat3, translation: FixedVec3) -> Self {
        Self {
            matrix3,
            translation,
        }
    }

    /// Transforms the point `rhs`: the result equals `matrix3 * rhs + translation`.
    #[inline]
    pub fn transform_point3(&self, rhs: FixedVec3) -> FixedVec3 {
        self.matrix3.mul_vec(rhs) + self.translation
    }

    /// Transforms the direction `rhs`: the result equals `matrix3 * rhs`.
    ///
    /// The translation of the transform is ignored.
    #[inline]
    pub fn transform_vector3(&self, rhs: FixedVec3) -> FixedVec3 {
        self.matrix3.mul_vec(rhs)
    }

    /// Decomposes the transform into a scale, a rotation and a translation.
    ///
    /// The scale equals the lengths of the columns of the matrix and the rotation is
    /// restored from the normalized columns. The sign of the scale is defined by the
    /// sign of the determinant of the matrix, so the rotation is always a proper
    /// rotation.
    ///
    /// The result agrees with
    /// [`FixedAffine3A::from_scale_rotation_translation`] up to the rounding error.
    pub fn to_scale_rotation_translation(&self) -> (FixedVec3, FixedQuat, FixedVec3) {
        let sign = self.matrix3.determinant().signum();

        let scale = FixedVec3::new(
            self.matrix3.x_axis.length() * sign,
            self.matrix3.y_axis.length() * sign,
            self.matrix3.z_axis.length() * sign,
        );

        let rotation = FixedQuat::from_mat3(&FixedMat3::from_cols(
            self.matrix3.x_axis * recip_or_zero(scale.x),
            self.matrix3.y_axis * recip_or_zero(scale.y),
            self.matrix3.z_axis * recip_or_zero(scale.z),
        ))
        .normalize();

        (scale, rotation, self.translation)
    }

    /// Returns the inverse transform or [`None`] if the linear part is singular.
    ///
    /// The inverse transform maps a point `p` to `R⁻¹ * (p - t)`.
    #[inline]
    pub fn inverse(&self) -> Option<Self> {
        let matrix3 = self.matrix3.inverse()?;
        let translation = -(matrix3.mul_vec(self.translation));

        Some(Self {
            matrix3,
            translation,
        })
    }

    /// Returns the composition of the transforms `self ∘ rhs`.
    ///
    /// The result applies `rhs` first and `self` afterwards.
    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self {
            matrix3: self.matrix3.mul_mat(&rhs.matrix3),
            translation: self.matrix3.mul_vec(rhs.translation) + self.translation,
        }
    }

    /// Returns `true` if all the components are finite.
    ///
    /// The [`Fixed`](crate::Fixed) type has no representation of the infinity and of
    /// `NaN`, so the result is always `true`.
    #[inline]
    pub fn is_finite(&self) -> bool {
        true
    }

    /// Returns `true` if at least one component equals `NaN`.
    ///
    /// The [`Fixed`](crate::Fixed) type has no representation of `NaN`, so the
    /// result is always `false`.
    #[inline]
    pub fn is_nan(&self) -> bool {
        false
    }
}

impl Default for FixedAffine3A {
    /// Returns the identity transform.
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl core::fmt::Debug for FixedAffine3A {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedAffine3A({:?}, {:?})",
            self.matrix3, self.translation
        )
    }
}

impl core::fmt::Display for FixedAffine3A {
    /// Prints the transform row by row, like the matrices do: three rows, each one
    /// holding the three components of the linear part and the translation.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let matrix = &self.matrix3;

        write!(
            formatter,
            "({}, {}, {}, {})\n({}, {}, {}, {})\n({}, {}, {}, {})",
            matrix.x_axis.x,
            matrix.y_axis.x,
            matrix.z_axis.x,
            self.translation.x,
            matrix.x_axis.y,
            matrix.y_axis.y,
            matrix.z_axis.y,
            self.translation.y,
            matrix.x_axis.z,
            matrix.y_axis.z,
            matrix.z_axis.z,
            self.translation.z,
        )
    }
}

impl Mul for FixedAffine3A {
    type Output = Self;

    /// Performs the **composition of the transforms** `self * rhs`.
    ///
    /// The result applies `rhs` first and `self` afterwards.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        // An explicit call of the method: without it the `self.mul` call would
        // resolve to the `Mul` trait implementation, which takes a value and not a
        // reference.
        FixedAffine3A::mul(&self, &rhs)
    }
}

impl MulAssign for FixedAffine3A {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = FixedAffine3A::mul(self, &rhs);
    }
}
