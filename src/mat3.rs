//! A 3x3 matrix with fixed-point components.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use fixed96q32::Fixed;

use crate::common::{div_or_zero, recip_or_zero, sin_cos_or_zero, sqrt_or_zero};
use crate::euler::FixedEulerRot;
use crate::quat::FixedQuat;
use crate::vec2::FixedVec2;
use crate::vec3::FixedVec3;

/// A 3x3 matrix stored in column-major order.
///
/// The API mirrors [`glam::Mat3`](https://docs.rs/glam/latest/glam/struct.Mat3.html),
/// but the components are represented by the fixed-point number [`Fixed`].
///
/// The matrix is stored in column-major order: `x_axis` is the first column,
/// `y_axis` is the second one and `z_axis` is the third one. The element
/// `M[r][c]` is component `r` of column `c`.
///
/// # Examples
///
/// ```
/// use fixed_vec::{FixedMat3, FixedVec3};
///
/// let matrix = FixedMat3::from_rotation_z(fixed96q32::consts::FRAC_PI_2);
/// let rotated = matrix * FixedVec3::X;
/// assert!((rotated.y.to_f64() - 1.0).abs() < 1e-6);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FixedMat3 {
    /// The first column of the matrix.
    pub x_axis: FixedVec3,
    /// The second column of the matrix.
    pub y_axis: FixedVec3,
    /// The third column of the matrix.
    pub z_axis: FixedVec3,
}

impl FixedMat3 {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::from_cols(FixedVec3::X, FixedVec3::Y, FixedVec3::Z);

    /// The zero matrix.
    pub const ZERO: Self = Self::from_cols(FixedVec3::ZERO, FixedVec3::ZERO, FixedVec3::ZERO);

    /// Creates a matrix from three columns.
    #[inline]
    pub const fn from_cols(x_axis: FixedVec3, y_axis: FixedVec3, z_axis: FixedVec3) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
        }
    }

    /// Creates a matrix from an array of components written in column-major
    /// order.
    ///
    /// The component order is: `x_axis.x`, `x_axis.y`, `x_axis.z`, `y_axis.x`,
    /// `y_axis.y`, `y_axis.z`, `z_axis.x`, `z_axis.y`, `z_axis.z`.
    #[inline]
    pub const fn from_cols_array(m: &[Fixed; 9]) -> Self {
        Self::from_cols(
            FixedVec3::new(m[0], m[1], m[2]),
            FixedVec3::new(m[3], m[4], m[5]),
            FixedVec3::new(m[6], m[7], m[8]),
        )
    }

    /// Creates a matrix from a two-dimensional array of components written in
    /// column-major order.
    ///
    /// The first inner array is the first column of the matrix, the second one
    /// is the second column and the third one is the third column.
    #[inline]
    pub const fn from_cols_array_2d(m: &[[Fixed; 3]; 3]) -> Self {
        Self::from_cols(
            FixedVec3::new(m[0][0], m[0][1], m[0][2]),
            FixedVec3::new(m[1][0], m[1][1], m[1][2]),
            FixedVec3::new(m[2][0], m[2][1], m[2][2]),
        )
    }

    /// Creates a diagonal matrix with the given diagonal elements.
    #[inline]
    pub const fn from_diagonal(diagonal: FixedVec3) -> Self {
        Self::from_cols(
            FixedVec3::new(diagonal.x, Fixed::ZERO, Fixed::ZERO),
            FixedVec3::new(Fixed::ZERO, diagonal.y, Fixed::ZERO),
            FixedVec3::new(Fixed::ZERO, Fixed::ZERO, diagonal.z),
        )
    }

    /// Creates a matrix of scale and rotation in the `xy` plane.
    ///
    /// The rotation is counterclockwise around the `z` axis, and the scale is
    /// applied to the `x` and `y` axes before the rotation.
    #[inline]
    pub fn from_scale_angle(scale: FixedVec2, angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec3::new(cos * scale.x, sin * scale.x, Fixed::ZERO),
            FixedVec3::new(-sin * scale.y, cos * scale.y, Fixed::ZERO),
            FixedVec3::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix around the `x` axis by the angle `angle` (in
    /// radians).
    #[inline]
    pub fn from_rotation_x(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec3::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            FixedVec3::new(Fixed::ZERO, cos, sin),
            FixedVec3::new(Fixed::ZERO, -sin, cos),
        )
    }

    /// Creates a rotation matrix around the `y` axis by the angle `angle` (in
    /// radians).
    #[inline]
    pub fn from_rotation_y(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec3::new(cos, Fixed::ZERO, -sin),
            FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
            FixedVec3::new(sin, Fixed::ZERO, cos),
        )
    }

    /// Creates a rotation matrix around the `z` axis by the angle `angle` (in
    /// radians).
    #[inline]
    pub fn from_rotation_z(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec3::new(cos, sin, Fixed::ZERO),
            FixedVec3::new(-sin, cos, Fixed::ZERO),
            FixedVec3::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix from Euler angles.
    ///
    /// The angles correspond to the axes in the same way as in
    /// [`FixedQuat::from_euler`].
    #[inline]
    pub fn from_euler(euler: FixedVec3, order: FixedEulerRot) -> Self {
        Self::from_quat(FixedQuat::from_euler(euler.x, euler.y, euler.z, order))
    }

    /// Creates a rotation matrix from an axis and an angle in radians.
    ///
    /// The axis is normalized, so its length does not affect the result.
    #[inline]
    pub fn from_axis_angle(axis: FixedVec3, angle: Fixed) -> Self {
        Self::from_quat(FixedQuat::from_axis_angle(axis, angle))
    }

    /// Creates a rotation matrix from a quaternion.
    ///
    /// The quaternion must be normalized, otherwise the matrix will not be
    /// orthogonal.
    #[inline]
    pub fn from_quat(q: FixedQuat) -> Self {
        let two = Fixed::from_int(2);
        let (x, y, z, w) = (q.x, q.y, q.z, q.w);
        Self::from_cols(
            FixedVec3::new(
                Fixed::ONE - two * (y * y + z * z),
                two * (x * y + w * z),
                two * (x * z - w * y),
            ),
            FixedVec3::new(
                two * (x * y - w * z),
                Fixed::ONE - two * (x * x + z * z),
                two * (y * z + w * x),
            ),
            FixedVec3::new(
                two * (x * z + w * y),
                two * (y * z - w * x),
                Fixed::ONE - two * (x * x + y * y),
            ),
        )
    }

    /// Creates a matrix of a two-dimensional affine transform.
    ///
    /// The scale is applied to the `x` and `y` columns of the rotation, and
    /// the translation is written into the third column:
    /// `z_axis = (translation.x, translation.y, 1)`.
    #[inline]
    pub fn from_scale_rotation_translation(
        scale: FixedVec2,
        rotation: FixedQuat,
        translation: FixedVec2,
    ) -> Self {
        let rotation = Self::from_quat(rotation);
        Self::from_cols(
            rotation.x_axis * scale.x,
            rotation.y_axis * scale.y,
            FixedVec3::new(translation.x, translation.y, Fixed::ONE),
        )
    }

    /// Returns the array of matrix components written in column-major order.
    ///
    /// The component order is: `x_axis.x`, `x_axis.y`, `x_axis.z`, `y_axis.x`,
    /// `y_axis.y`, `y_axis.z`, `z_axis.x`, `z_axis.y`, `z_axis.z`.
    #[inline]
    pub const fn to_cols_array(&self) -> [Fixed; 9] {
        [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
        ]
    }

    /// Returns the two-dimensional array of matrix components written in
    /// column-major order.
    ///
    /// The first inner array holds the components of the first column, the
    /// second one the second column and the third one the third column.
    #[inline]
    pub const fn to_cols_array_2d(&self) -> [[Fixed; 3]; 3] {
        [
            [self.x_axis.x, self.x_axis.y, self.x_axis.z],
            [self.y_axis.x, self.y_axis.y, self.y_axis.z],
            [self.z_axis.x, self.z_axis.y, self.z_axis.z],
        ]
    }

    /// Returns the columns of the matrix.
    #[inline]
    pub const fn to_cols(&self) -> (FixedVec3, FixedVec3, FixedVec3) {
        (self.x_axis, self.y_axis, self.z_axis)
    }

    /// Returns the scale, rotation and translation of a two-dimensional affine
    /// transform.
    ///
    /// The scale equals the lengths of the `x_axis` and `y_axis` columns in
    /// the `xy` plane, the translation is taken from the third column and the
    /// rotation is restored from the normalized columns.
    pub fn to_scale_rotation_translation(&self) -> (FixedVec2, FixedQuat, FixedVec2) {
        let scale = FixedVec2::new(
            sqrt_or_zero(self.x_axis.x * self.x_axis.x + self.x_axis.y * self.x_axis.y),
            sqrt_or_zero(self.y_axis.x * self.y_axis.x + self.y_axis.y * self.y_axis.y),
        );

        let x_axis = self.x_axis * recip_or_zero(scale.x);
        let y_axis = self.y_axis * recip_or_zero(scale.y);
        let z_axis = x_axis.cross(y_axis);
        let rotation = quat_from_rotation_columns(x_axis, y_axis, z_axis);

        let translation = FixedVec2::new(self.z_axis.x, self.z_axis.y);
        (scale, rotation, translation)
    }

    /// Returns the transposed matrix.
    ///
    /// The matrix is stored in column-major order, so the rows of the original
    /// matrix become the columns of the result.
    #[inline]
    pub const fn transpose(&self) -> Self {
        Self::from_cols(
            FixedVec3::new(self.x_axis.x, self.y_axis.x, self.z_axis.x),
            FixedVec3::new(self.x_axis.y, self.y_axis.y, self.z_axis.y),
            FixedVec3::new(self.x_axis.z, self.y_axis.z, self.z_axis.z),
        )
    }

    /// Returns the determinant of the matrix.
    #[inline]
    pub fn determinant(&self) -> Fixed {
        self.x_axis.dot(self.y_axis.cross(self.z_axis))
    }

    /// Returns the inverse matrix or [`None`] if the matrix is singular.
    ///
    /// [`None`] is also returned when the inverse matrix cannot be represented
    /// by the [`Fixed`] type.
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        if determinant.is_zero() {
            return None;
        }

        let reciprocal = determinant.recip()?;

        // The matrix components in the `m[r][c]` notation, where `c` is the
        // column index.
        let m00 = self.x_axis.x;
        let m10 = self.x_axis.y;
        let m20 = self.x_axis.z;
        let m01 = self.y_axis.x;
        let m11 = self.y_axis.y;
        let m21 = self.y_axis.z;
        let m02 = self.z_axis.x;
        let m12 = self.z_axis.y;
        let m22 = self.z_axis.z;

        // The adjugate matrix: `adj[r][c]` is the element of row `r`, column
        // `c`.
        let adj00 = m11 * m22 - m12 * m21;
        let adj01 = m02 * m21 - m01 * m22;
        let adj02 = m01 * m12 - m02 * m11;
        let adj10 = m12 * m20 - m10 * m22;
        let adj11 = m00 * m22 - m02 * m20;
        let adj12 = m02 * m10 - m00 * m12;
        let adj20 = m10 * m21 - m11 * m20;
        let adj21 = m01 * m20 - m00 * m21;
        let adj22 = m00 * m11 - m01 * m10;

        Some(Self::from_cols(
            FixedVec3::new(adj00, adj10, adj20) * reciprocal,
            FixedVec3::new(adj01, adj11, adj21) * reciprocal,
            FixedVec3::new(adj02, adj12, adj22) * reciprocal,
        ))
    }

    /// Returns the matrix product `self * rhs`.
    ///
    /// The columns of the result are `self` applied to the columns of `rhs`.
    #[inline]
    pub fn mul_mat(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.mul_vec(rhs.x_axis),
            self.mul_vec(rhs.y_axis),
            self.mul_vec(rhs.z_axis),
        )
    }

    /// Returns the result of multiplying the matrix by the column vector `rhs`.
    ///
    /// The result is `M * v`: the linear combination of the matrix columns
    /// weighted by the components of `rhs`.
    #[inline]
    pub fn mul_vec(&self, rhs: FixedVec3) -> FixedVec3 {
        FixedVec3::new(
            self.x_axis.x * rhs.x + self.y_axis.x * rhs.y + self.z_axis.x * rhs.z,
            self.x_axis.y * rhs.x + self.y_axis.y * rhs.y + self.z_axis.y * rhs.z,
            self.x_axis.z * rhs.x + self.y_axis.z * rhs.y + self.z_axis.z * rhs.z,
        )
    }

    /// Returns the component-wise sum of the matrices `self + rhs`.
    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
        )
    }

    /// Returns the component-wise difference of the matrices `self - rhs`.
    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
        )
    }

    /// Returns the component-wise product of the matrices `self * rhs`.
    ///
    /// Unlike the `*` operator, which performs a matrix product, this method
    /// multiplies the components pairwise.
    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis * rhs.x_axis,
            self.y_axis * rhs.y_axis,
            self.z_axis * rhs.z_axis,
        )
    }

    /// Returns the component-wise quotient of the matrices `self / rhs`.
    ///
    /// Division by zero yields zero instead of an error.
    #[inline]
    pub fn div(&self, rhs: &Self) -> Self {
        Self::from_cols(
            div_vec(self.x_axis, rhs.x_axis),
            div_vec(self.y_axis, rhs.y_axis),
            div_vec(self.z_axis, rhs.z_axis),
        )
    }

    /// Returns the matrix with component-wise absolute values.
    #[inline]
    pub fn abs(&self) -> Self {
        Self::from_cols(self.x_axis.abs(), self.y_axis.abs(), self.z_axis.abs())
    }

    /// Returns the matrix multiplied by the scalar `rhs`.
    #[inline]
    pub fn mul_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(self.x_axis * rhs, self.y_axis * rhs, self.z_axis * rhs)
    }

    /// Returns the matrix divided by the scalar `rhs`.
    ///
    /// Division by zero yields the zero matrix instead of an error.
    #[inline]
    pub fn div_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            div_vec_scalar(self.x_axis, rhs),
            div_vec_scalar(self.y_axis, rhs),
            div_vec_scalar(self.z_axis, rhs),
        )
    }

    /// Applies the matrix to a point of the `xy` plane.
    ///
    /// The point is treated as the column vector `(x, y, 1)`, and only the `x`
    /// and `y` components of the result are taken.
    #[inline]
    pub fn transform_point2(&self, rhs: FixedVec2) -> FixedVec2 {
        let transformed = self.mul_vec(FixedVec3::new(rhs.x, rhs.y, Fixed::ONE));
        FixedVec2::new(transformed.x, transformed.y)
    }

    /// Applies the matrix to a vector of the `xy` plane.
    ///
    /// The vector is treated as the column vector `(x, y, 0)`, and only the `x`
    /// and `y` components of the result are taken.
    #[inline]
    pub fn transform_vector2(&self, rhs: FixedVec2) -> FixedVec2 {
        let transformed = self.mul_vec(FixedVec3::new(rhs.x, rhs.y, Fixed::ZERO));
        FixedVec2::new(transformed.x, transformed.y)
    }

    /// Returns `true` if all components are finite.
    ///
    /// The [`Fixed`] type has no infinity or `NaN` representation, so the
    /// result is always `true`.
    #[inline]
    pub fn is_finite(&self) -> bool {
        true
    }

    /// Returns `true` if at least one component is `NaN`.
    ///
    /// The [`Fixed`] type has no `NaN` representation, so the result is always
    /// `false`.
    #[inline]
    pub fn is_nan(&self) -> bool {
        false
    }
}

/// Returns the component-wise quotient of two vectors.
///
/// Division by zero yields zero instead of an error.
#[inline]
fn div_vec(lhs: FixedVec3, rhs: FixedVec3) -> FixedVec3 {
    FixedVec3::new(
        div_or_zero(lhs.x, rhs.x),
        div_or_zero(lhs.y, rhs.y),
        div_or_zero(lhs.z, rhs.z),
    )
}

/// Returns the vector whose components are divided by the scalar.
///
/// Division by zero yields zero instead of an error.
#[inline]
fn div_vec_scalar(lhs: FixedVec3, rhs: Fixed) -> FixedVec3 {
    FixedVec3::new(
        div_or_zero(lhs.x, rhs),
        div_or_zero(lhs.y, rhs),
        div_or_zero(lhs.z, rhs),
    )
}

/// Returns the rotation quaternion for the orthonormal columns of the matrix.
///
/// The columns must form a right-handed orthonormal basis, otherwise the
/// result is approximate.
fn quat_from_rotation_columns(
    x_axis: FixedVec3,
    y_axis: FixedVec3,
    z_axis: FixedVec3,
) -> FixedQuat {
    // The matrix components in the `m[r][c]` notation, where `c` is the
    // column index.
    let m00 = x_axis.x;
    let m10 = x_axis.y;
    let m20 = x_axis.z;
    let m01 = y_axis.x;
    let m11 = y_axis.y;
    let m21 = y_axis.z;
    let m02 = z_axis.x;
    let m12 = z_axis.y;
    let m22 = z_axis.z;

    let trace = m00 + m11 + m22;
    let four = Fixed::from_int(4);

    let (x, y, z, w) = if trace > Fixed::ZERO {
        let s = sqrt_or_zero(trace + Fixed::ONE) * Fixed::from_int(2);
        let inverse = recip_or_zero(s);
        (
            (m21 - m12) * inverse,
            (m02 - m20) * inverse,
            (m10 - m01) * inverse,
            s / four,
        )
    } else if m00 > m11 && m00 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m00 - m11 - m22) * Fixed::from_int(2);
        let inverse = recip_or_zero(s);
        (
            s / four,
            (m01 + m10) * inverse,
            (m02 + m20) * inverse,
            (m21 - m12) * inverse,
        )
    } else if m11 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m11 - m00 - m22) * Fixed::from_int(2);
        let inverse = recip_or_zero(s);
        (
            (m01 + m10) * inverse,
            s / four,
            (m12 + m21) * inverse,
            (m02 - m20) * inverse,
        )
    } else {
        let s = sqrt_or_zero(Fixed::ONE + m22 - m00 - m11) * Fixed::from_int(2);
        let inverse = recip_or_zero(s);
        (
            (m02 + m20) * inverse,
            (m12 + m21) * inverse,
            s / four,
            (m10 - m01) * inverse,
        )
    };

    FixedQuat::from_xyzw(x, y, z, w).normalize()
}

impl Default for FixedMat3 {
    /// Returns the identity matrix.
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl core::fmt::Debug for FixedMat3 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedMat3({:?}, {:?}, {:?})",
            self.x_axis, self.y_axis, self.z_axis
        )
    }
}

impl core::fmt::Display for FixedMat3 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {}, {})\n({}, {}, {})\n({}, {}, {})",
            self.x_axis.x,
            self.y_axis.x,
            self.z_axis.x,
            self.x_axis.y,
            self.y_axis.y,
            self.z_axis.y,
            self.x_axis.z,
            self.y_axis.z,
            self.z_axis.z
        )
    }
}

impl Add for FixedMat3 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
        )
    }
}

impl AddAssign for FixedMat3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedMat3 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
        )
    }
}

impl SubAssign for FixedMat3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedMat3 {
    type Output = Self;

    /// Performs a **matrix product** `self * rhs`.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_mat(&rhs)
    }
}

impl MulAssign for FixedMat3 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<FixedVec3> for FixedMat3 {
    type Output = FixedVec3;

    #[inline]
    fn mul(self, rhs: FixedVec3) -> FixedVec3 {
        self.mul_vec(rhs)
    }
}

impl Mul<Fixed> for FixedMat3 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        self.mul_scalar(rhs)
    }
}

impl MulAssign<Fixed> for FixedMat3 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div<Fixed> for FixedMat3 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        self.div_scalar(rhs)
    }
}

impl DivAssign<Fixed> for FixedMat3 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}
