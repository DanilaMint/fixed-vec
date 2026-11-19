//! A 2x2 matrix with fixed-point components.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use fixed96q32::Fixed;

use crate::common::{div_or_zero, sin_cos_or_zero};
use crate::vec2::FixedVec2;

/// A 2x2 matrix stored in column-major order.
///
/// The API follows [`glam::Mat2`](https://docs.rs/glam/latest/glam/struct.Mat2.html),
/// but the components are fixed-point numbers of the [`Fixed`] type.
///
/// The matrix is stored in column-major order: `x_axis` is the first column and
/// `y_axis` is the second one. The element `M[r][c]` is the component `r` of the
/// column `c`.
///
/// # Examples
///
/// ```
/// use fixed_vec::{FixedMat2, FixedVec2};
///
/// let matrix = FixedMat2::from_angle(fixed96q32::consts::FRAC_PI_2);
/// let rotated = matrix * FixedVec2::X;
/// assert!((rotated.y.to_f64() - 1.0).abs() < 1e-6);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FixedMat2 {
    /// The first column of the matrix.
    pub x_axis: FixedVec2,
    /// The second column of the matrix.
    pub y_axis: FixedVec2,
}

impl FixedMat2 {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::from_cols(FixedVec2::X, FixedVec2::Y);

    /// The zero matrix.
    pub const ZERO: Self = Self::from_cols(FixedVec2::ZERO, FixedVec2::ZERO);

    /// Creates a matrix out of two columns.
    #[inline]
    pub const fn from_cols(x_axis: FixedVec2, y_axis: FixedVec2) -> Self {
        Self { x_axis, y_axis }
    }

    /// Creates a matrix out of an array of the components written in column-major
    /// order.
    ///
    /// The order of the components: `x_axis.x`, `x_axis.y`, `y_axis.x`, `y_axis.y`.
    #[inline]
    pub const fn from_cols_array(m: &[Fixed; 4]) -> Self {
        Self::from_cols(FixedVec2::new(m[0], m[1]), FixedVec2::new(m[2], m[3]))
    }

    /// Creates a matrix out of a two dimensional array of the components written
    /// in column-major order.
    ///
    /// The first inner array is the first column of the matrix and the second one
    /// is the second column.
    #[inline]
    pub const fn from_cols_array_2d(m: &[[Fixed; 2]; 2]) -> Self {
        Self::from_cols(
            FixedVec2::new(m[0][0], m[0][1]),
            FixedVec2::new(m[1][0], m[1][1]),
        )
    }

    /// Creates a diagonal matrix with the given diagonal elements.
    #[inline]
    pub const fn from_diagonal(diagonal: FixedVec2) -> Self {
        Self::from_cols(
            FixedVec2::new(diagonal.x, Fixed::ZERO),
            FixedVec2::new(Fixed::ZERO, diagonal.y),
        )
    }

    /// Creates a rotation matrix for the angle `angle` (in radians).
    ///
    /// The rotation is counter-clockwise.
    #[inline]
    pub fn from_angle(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(FixedVec2::new(cos, sin), FixedVec2::new(-sin, cos))
    }

    /// Creates a matrix of the scaling and of the rotation by the angle `angle`
    /// (in radians).
    ///
    /// The scale of every axis is applied before the rotation.
    #[inline]
    pub fn from_scale_angle(scale: FixedVec2, angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec2::new(cos * scale.x, sin * scale.x),
            FixedVec2::new(-sin * scale.y, cos * scale.y),
        )
    }

    /// Returns the array of the components of the matrix written in column-major
    /// order.
    ///
    /// The order of the components: `x_axis.x`, `x_axis.y`, `y_axis.x`, `y_axis.y`.
    #[inline]
    pub const fn to_cols_array(&self) -> [Fixed; 4] {
        [self.x_axis.x, self.x_axis.y, self.y_axis.x, self.y_axis.y]
    }

    /// Returns the two dimensional array of the components of the matrix written
    /// in column-major order.
    ///
    /// The first row of the array holds the components of the first column and the
    /// second one holds the components of the second column.
    #[inline]
    pub const fn to_cols_array_2d(&self) -> [[Fixed; 2]; 2] {
        [
            [self.x_axis.x, self.x_axis.y],
            [self.y_axis.x, self.y_axis.y],
        ]
    }

    /// Returns the columns of the matrix.
    #[inline]
    pub const fn to_cols(&self) -> (FixedVec2, FixedVec2) {
        (self.x_axis, self.y_axis)
    }

    /// Returns the transposed matrix.
    ///
    /// The matrix is stored in column-major order, so the rows of the source matrix
    /// become the columns of the result.
    #[inline]
    pub const fn transpose(&self) -> Self {
        Self::from_cols(
            FixedVec2::new(self.x_axis.x, self.y_axis.x),
            FixedVec2::new(self.x_axis.y, self.y_axis.y),
        )
    }

    /// Returns the determinant of the matrix.
    #[inline]
    pub fn determinant(&self) -> Fixed {
        self.x_axis.x * self.y_axis.y - self.x_axis.y * self.y_axis.x
    }

    /// Returns the inverse matrix or [`None`] if the matrix is singular.
    ///
    /// [`None`] is returned as well when the inverse matrix is not representable by
    /// the [`Fixed`] type.
    #[inline]
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        if determinant.is_zero() {
            return None;
        }

        let reciprocal = determinant.recip()?;

        Some(Self::from_cols(
            FixedVec2::new(self.y_axis.y * reciprocal, -self.x_axis.y * reciprocal),
            FixedVec2::new(-self.y_axis.x * reciprocal, self.x_axis.x * reciprocal),
        ))
    }

    /// Returns the matrix product `self * rhs`.
    ///
    /// The columns of the result are the result of applying `self` to the columns
    /// of `rhs`.
    #[inline]
    pub fn mul_mat(&self, rhs: &Self) -> Self {
        Self::from_cols(self.mul_vec(rhs.x_axis), self.mul_vec(rhs.y_axis))
    }

    /// Returns the result of the multiplication of the matrix by the column vector
    /// `rhs`.
    #[inline]
    pub fn mul_vec(&self, rhs: FixedVec2) -> FixedVec2 {
        FixedVec2::new(
            self.x_axis.x * rhs.x + self.y_axis.x * rhs.y,
            self.x_axis.y * rhs.x + self.y_axis.y * rhs.y,
        )
    }

    /// Returns the component-wise sum of the matrices `self + rhs`.
    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self::from_cols(self.x_axis + rhs.x_axis, self.y_axis + rhs.y_axis)
    }

    /// Returns the component-wise difference of the matrices `self - rhs`.
    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self::from_cols(self.x_axis - rhs.x_axis, self.y_axis - rhs.y_axis)
    }

    /// Returns the component-wise product of the matrices `self * rhs`.
    ///
    /// Unlike the `*` operator, which performs the matrix product, this method
    /// multiplies the components by each other.
    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_cols(self.x_axis * rhs.x_axis, self.y_axis * rhs.y_axis)
    }

    /// Returns the component-wise quotient of the matrices `self / rhs`.
    ///
    /// A division by zero gives zero instead of an error.
    #[inline]
    pub fn div(&self, rhs: &Self) -> Self {
        Self::from_cols(
            div_vec(self.x_axis, rhs.x_axis),
            div_vec(self.y_axis, rhs.y_axis),
        )
    }

    /// Returns the matrix with the component-wise absolute values.
    #[inline]
    pub fn abs(&self) -> Self {
        Self::from_cols(self.x_axis.abs(), self.y_axis.abs())
    }

    /// Returns the matrix multiplied by the scalar `rhs`.
    #[inline]
    pub fn mul_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(self.x_axis * rhs, self.y_axis * rhs)
    }

    /// Returns the matrix divided by the scalar `rhs`.
    ///
    /// A division by zero gives the zero matrix instead of an error.
    #[inline]
    pub fn div_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            FixedVec2::new(
                div_or_zero(self.x_axis.x, rhs),
                div_or_zero(self.x_axis.y, rhs),
            ),
            FixedVec2::new(
                div_or_zero(self.y_axis.x, rhs),
                div_or_zero(self.y_axis.y, rhs),
            ),
        )
    }

    /// Returns `true` if all the components are finite.
    ///
    /// The [`Fixed`] type has no representation of the infinity and of `NaN`, so the
    /// result is always `true`.
    #[inline]
    pub fn is_finite(&self) -> bool {
        true
    }

    /// Returns `true` if at least one component equals `NaN`.
    ///
    /// The [`Fixed`] type has no representation of `NaN`, so the result is always
    /// `false`.
    #[inline]
    pub fn is_nan(&self) -> bool {
        false
    }
}

/// Returns the component-wise quotient of the two vectors.
///
/// A division by zero gives zero instead of an error.
#[inline]
fn div_vec(lhs: FixedVec2, rhs: FixedVec2) -> FixedVec2 {
    FixedVec2::new(div_or_zero(lhs.x, rhs.x), div_or_zero(lhs.y, rhs.y))
}

impl Default for FixedMat2 {
    /// Returns the identity matrix.
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl core::fmt::Debug for FixedMat2 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "FixedMat2({:?}, {:?})", self.x_axis, self.y_axis)
    }
}

impl core::fmt::Display for FixedMat2 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {})\n({}, {})",
            self.x_axis.x, self.y_axis.x, self.x_axis.y, self.y_axis.y
        )
    }
}

impl Add for FixedMat2 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_cols(self.x_axis + rhs.x_axis, self.y_axis + rhs.y_axis)
    }
}

impl AddAssign for FixedMat2 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedMat2 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(self.x_axis - rhs.x_axis, self.y_axis - rhs.y_axis)
    }
}

impl SubAssign for FixedMat2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedMat2 {
    type Output = Self;

    /// Performs the **matrix product** `self * rhs`.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_mat(&rhs)
    }
}

impl MulAssign for FixedMat2 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<FixedVec2> for FixedMat2 {
    type Output = FixedVec2;

    #[inline]
    fn mul(self, rhs: FixedVec2) -> FixedVec2 {
        self.mul_vec(rhs)
    }
}

impl Mul<Fixed> for FixedMat2 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        self.mul_scalar(rhs)
    }
}

impl MulAssign<Fixed> for FixedMat2 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div<Fixed> for FixedMat2 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        self.div_scalar(rhs)
    }
}

impl DivAssign<Fixed> for FixedMat2 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}
