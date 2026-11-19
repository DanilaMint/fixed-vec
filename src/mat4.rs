//! A 4x4 matrix with fixed-point components.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use fixed96q32::Fixed;

use crate::common::{div_or_zero, recip_or_zero, sin_cos_or_zero, sqrt_or_zero};
use crate::euler::FixedEulerRot;
use crate::quat::FixedQuat;
use crate::vec3::FixedVec3;
use crate::vec4::FixedVec4;

/// One quarter.
const QUARTER: Fixed = Fixed::from_raw(1_073_741_824);

/// A 4x4 matrix stored in column-major order.
///
/// The API mirrors [`glam::Mat4`](https://docs.rs/glam/latest/glam/struct.Mat4.html),
/// but the components are represented by the fixed-point number [`Fixed`].
///
/// The matrix is stored in column-major order: `x_axis` is the first column,
/// `y_axis` is the second, `z_axis` is the third and `w_axis` is the fourth.
/// The element `M[r][c]` is the component `r` of the column `c`.
///
/// # Examples
///
/// ```
/// use fixed_vec::{FixedMat4, FixedVec3};
///
/// let matrix = FixedMat4::from_translation(FixedVec3::new(
///     1.0.try_into().unwrap(),
///     2.0.try_into().unwrap(),
///     3.0.try_into().unwrap(),
/// ));
/// let point = FixedVec3::new(
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
/// );
/// assert_eq!(matrix.transform_point3(point).x.to_f64(), 1.0);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FixedMat4 {
    /// The first column of the matrix.
    pub x_axis: FixedVec4,
    /// The second column of the matrix.
    pub y_axis: FixedVec4,
    /// The third column of the matrix.
    pub z_axis: FixedVec4,
    /// The fourth column of the matrix.
    pub w_axis: FixedVec4,
}

impl FixedMat4 {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::from_cols(
        FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
    );

    /// The zero matrix.
    pub const ZERO: Self = Self::from_cols(
        FixedVec4::ZERO,
        FixedVec4::ZERO,
        FixedVec4::ZERO,
        FixedVec4::ZERO,
    );

    /// Creates a matrix from four columns.
    #[inline]
    pub const fn from_cols(
        x_axis: FixedVec4,
        y_axis: FixedVec4,
        z_axis: FixedVec4,
        w_axis: FixedVec4,
    ) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    /// Creates a matrix from an array of components stored in column-major
    /// order.
    ///
    /// The component order is: the four components of `x_axis`, then
    /// `y_axis`, then `z_axis`, then `w_axis`.
    #[inline]
    pub const fn from_cols_array(m: &[Fixed; 16]) -> Self {
        Self::from_cols(
            FixedVec4::new(m[0], m[1], m[2], m[3]),
            FixedVec4::new(m[4], m[5], m[6], m[7]),
            FixedVec4::new(m[8], m[9], m[10], m[11]),
            FixedVec4::new(m[12], m[13], m[14], m[15]),
        )
    }

    /// Creates a matrix from a two-dimensional array of components stored in
    /// column-major order.
    ///
    /// The first inner array is the first column of the matrix, the second one
    /// is the second column, the third one is the third column and the fourth
    /// one is the fourth column.
    #[inline]
    pub const fn from_cols_array_2d(m: &[[Fixed; 4]; 4]) -> Self {
        Self::from_cols(
            FixedVec4::new(m[0][0], m[0][1], m[0][2], m[0][3]),
            FixedVec4::new(m[1][0], m[1][1], m[1][2], m[1][3]),
            FixedVec4::new(m[2][0], m[2][1], m[2][2], m[2][3]),
            FixedVec4::new(m[3][0], m[3][1], m[3][2], m[3][3]),
        )
    }

    /// Creates a diagonal matrix with the given diagonal elements.
    #[inline]
    pub const fn from_diagonal(diagonal: FixedVec4) -> Self {
        Self::from_cols(
            FixedVec4::new(diagonal.x, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, diagonal.y, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, diagonal.z, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, diagonal.w),
        )
    }

    /// Creates a translation matrix for the vector `translation`.
    #[inline]
    pub const fn from_translation(translation: FixedVec3) -> Self {
        Self::from_cols(
            FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Creates a scale matrix for the vector `scale`.
    #[inline]
    pub const fn from_scale(scale: FixedVec3) -> Self {
        Self::from_cols(
            FixedVec4::new(scale.x, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, scale.y, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, scale.z, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix around the `x` axis by `angle` (in radians).
    ///
    /// The rotation is counter-clockwise when looking along the positive
    /// direction of the `x` axis.
    #[inline]
    pub fn from_rotation_x(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, cos, sin, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, -sin, cos, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix around the `y` axis by `angle` (in radians).
    #[inline]
    pub fn from_rotation_y(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(cos, Fixed::ZERO, -sin, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(sin, Fixed::ZERO, cos, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix around the `z` axis by `angle` (in radians).
    #[inline]
    pub fn from_rotation_z(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(cos, sin, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(-sin, cos, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix for `rotation` with a translation by
    /// `translation`.
    ///
    /// The rotation quaternion must be normalized.
    #[inline]
    pub fn from_rotation_translation(rotation: FixedQuat, translation: FixedVec3) -> Self {
        let (x_axis, y_axis, z_axis) = rotation_columns(rotation);
        Self::from_cols(
            x_axis,
            y_axis,
            z_axis,
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Creates a rotation matrix from the quaternion `rotation`.
    ///
    /// The rotation quaternion must be normalized.
    #[inline]
    pub fn from_quat(rotation: FixedQuat) -> Self {
        Self::from_rotation_translation(rotation, FixedVec3::ZERO)
    }

    /// Creates a rotation matrix around `axis` by `angle` (in radians).
    ///
    /// The axis is normalized, so its length does not affect the result.
    #[inline]
    pub fn from_axis_angle(axis: FixedVec3, angle: Fixed) -> Self {
        Self::from_quat(FixedQuat::from_axis_angle(axis, angle))
    }

    /// Creates a rotation matrix from the Euler angles `euler` in the order
    /// `order`.
    ///
    /// The angles correspond to the axes in the same way as in
    /// [`FixedQuat::from_euler`].
    #[inline]
    pub fn from_euler(euler: FixedVec3, order: FixedEulerRot) -> Self {
        Self::from_quat(FixedQuat::from_euler(euler.x, euler.y, euler.z, order))
    }

    /// Creates a matrix combining scale, rotation and translation.
    ///
    /// The scale is applied to the columns of the rotation matrix and the
    /// translation is stored in the fourth column.
    #[inline]
    pub fn from_scale_rotation_translation(
        scale: FixedVec3,
        rotation: FixedQuat,
        translation: FixedVec3,
    ) -> Self {
        let (x_axis, y_axis, z_axis) = rotation_columns(rotation);
        Self::from_cols(
            FixedVec4::new(
                x_axis.x * scale.x,
                x_axis.y * scale.x,
                x_axis.z * scale.x,
                Fixed::ZERO,
            ),
            FixedVec4::new(
                y_axis.x * scale.y,
                y_axis.y * scale.y,
                y_axis.z * scale.y,
                Fixed::ZERO,
            ),
            FixedVec4::new(
                z_axis.x * scale.z,
                z_axis.y * scale.z,
                z_axis.z * scale.z,
                Fixed::ZERO,
            ),
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Returns an array of the matrix components stored in column-major order.
    ///
    /// The component order is: the four components of `x_axis`, then
    /// `y_axis`, then `z_axis`, then `w_axis`.
    #[inline]
    pub const fn to_cols_array(&self) -> [Fixed; 16] {
        [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.x_axis.w,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.y_axis.w,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
            self.z_axis.w,
            self.w_axis.x,
            self.w_axis.y,
            self.w_axis.z,
            self.w_axis.w,
        ]
    }

    /// Returns a two-dimensional array of the matrix components stored in
    /// column-major order.
    ///
    /// The first inner array holds the components of the first column, the
    /// second one the second column, the third one the third column and the
    /// fourth one the fourth column.
    #[inline]
    pub const fn to_cols_array_2d(&self) -> [[Fixed; 4]; 4] {
        [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
            self.w_axis.to_array(),
        ]
    }

    /// Returns the columns of the matrix.
    #[inline]
    pub const fn to_cols(&self) -> (FixedVec4, FixedVec4, FixedVec4, FixedVec4) {
        (self.x_axis, self.y_axis, self.z_axis, self.w_axis)
    }

    /// Returns the scale, rotation and translation encoded by the matrix.
    ///
    /// The scale is derived from the column lengths, the rotation from the
    /// normalized columns and the translation from the fourth column.
    pub fn to_scale_rotation_translation(&self) -> (FixedVec3, FixedQuat, FixedVec3) {
        let determinant = self.determinant();
        let sign = if determinant.is_negative() {
            Fixed::NEG_ONE
        } else {
            Fixed::ONE
        };

        let x_axis = FixedVec3::new(self.x_axis.x, self.x_axis.y, self.x_axis.z);
        let y_axis = FixedVec3::new(self.y_axis.x, self.y_axis.y, self.y_axis.z);
        let z_axis = FixedVec3::new(self.z_axis.x, self.z_axis.y, self.z_axis.z);

        let scale = FixedVec3::new(x_axis.length() * sign, y_axis.length(), z_axis.length());
        let rotation = quat_from_rotation_columns(
            x_axis * recip_or_zero(scale.x),
            y_axis * recip_or_zero(scale.y),
            z_axis * recip_or_zero(scale.z),
        );
        let translation = FixedVec3::new(self.w_axis.x, self.w_axis.y, self.w_axis.z);

        (scale, rotation, translation)
    }

    /// Returns the transposed matrix.
    ///
    /// The matrix is stored in column-major order, so the rows of the source
    /// matrix become the columns of the result.
    #[inline]
    pub const fn transpose(&self) -> Self {
        Self::from_cols(
            FixedVec4::new(self.x_axis.x, self.y_axis.x, self.z_axis.x, self.w_axis.x),
            FixedVec4::new(self.x_axis.y, self.y_axis.y, self.z_axis.y, self.w_axis.y),
            FixedVec4::new(self.x_axis.z, self.y_axis.z, self.z_axis.z, self.w_axis.z),
            FixedVec4::new(self.x_axis.w, self.y_axis.w, self.z_axis.w, self.w_axis.w),
        )
    }

    /// Returns the determinant of the matrix.
    pub fn determinant(&self) -> Fixed {
        let mut determinant = Fixed::ZERO;
        for column in 0..4 {
            determinant += cofactor(self, 0, column) * element(self, 0, column);
        }
        determinant
    }

    /// Returns the inverse matrix or [`None`] if the matrix is singular.
    ///
    /// [`None`] is also returned when the inverse matrix is not representable
    /// by the [`Fixed`] type.
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        if determinant.is_zero() {
            return None;
        }

        let reciprocal = determinant.recip()?;
        let x_axis = inverse_column(self, 0, reciprocal);
        let y_axis = inverse_column(self, 1, reciprocal);
        let z_axis = inverse_column(self, 2, reciprocal);
        let w_axis = inverse_column(self, 3, reciprocal);

        Some(Self::from_cols(x_axis, y_axis, z_axis, w_axis))
    }

    /// Returns the matrix product `self * rhs`.
    ///
    /// The columns of the result are the result of applying `self` to the
    /// columns of `rhs`.
    #[inline]
    pub fn mul_mat(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.mul_vec(rhs.x_axis),
            self.mul_vec(rhs.y_axis),
            self.mul_vec(rhs.z_axis),
            self.mul_vec(rhs.w_axis),
        )
    }

    /// Returns the result of multiplying the matrix by the column vector `rhs`.
    ///
    /// The result is the linear combination of the matrix columns weighted by
    /// the components of `rhs`, that is `self * rhs`.
    #[inline]
    pub fn mul_vec(&self, rhs: FixedVec4) -> FixedVec4 {
        FixedVec4::new(
            self.x_axis.x * rhs.x
                + self.y_axis.x * rhs.y
                + self.z_axis.x * rhs.z
                + self.w_axis.x * rhs.w,
            self.x_axis.y * rhs.x
                + self.y_axis.y * rhs.y
                + self.z_axis.y * rhs.z
                + self.w_axis.y * rhs.w,
            self.x_axis.z * rhs.x
                + self.y_axis.z * rhs.y
                + self.z_axis.z * rhs.z
                + self.w_axis.z * rhs.w,
            self.x_axis.w * rhs.x
                + self.y_axis.w * rhs.y
                + self.z_axis.w * rhs.z
                + self.w_axis.w * rhs.w,
        )
    }

    /// Returns the component-wise sum of the matrices `self + rhs`.
    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        )
    }

    /// Returns the component-wise difference of the matrices `self - rhs`.
    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        )
    }

    /// Returns the component-wise product of the matrices `self * rhs`.
    ///
    /// Unlike the `*` operator, which performs a matrix product, this method
    /// multiplies the components of one matrix by the components of the
    /// other.
    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis * rhs.x_axis,
            self.y_axis * rhs.y_axis,
            self.z_axis * rhs.z_axis,
            self.w_axis * rhs.w_axis,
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
            div_vec(self.w_axis, rhs.w_axis),
        )
    }

    /// Returns a matrix with component-wise absolute values.
    #[inline]
    pub fn abs(&self) -> Self {
        Self::from_cols(
            self.x_axis.abs(),
            self.y_axis.abs(),
            self.z_axis.abs(),
            self.w_axis.abs(),
        )
    }

    /// Returns the matrix scaled by the scalar `rhs`.
    #[inline]
    pub fn mul_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            self.x_axis * rhs,
            self.y_axis * rhs,
            self.z_axis * rhs,
            self.w_axis * rhs,
        )
    }

    /// Returns the matrix divided by the scalar `rhs`.
    ///
    /// Division by zero yields the zero matrix instead of an error.
    #[inline]
    pub fn div_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            div_vec(self.x_axis, FixedVec4::splat(rhs)),
            div_vec(self.y_axis, FixedVec4::splat(rhs)),
            div_vec(self.z_axis, FixedVec4::splat(rhs)),
            div_vec(self.w_axis, FixedVec4::splat(rhs)),
        )
    }

    /// Transforms `rhs` as a point of the three-dimensional space.
    ///
    /// Computes the product `self * (x, y, z, 1)` and takes the `x`, `y` and
    /// `z` components of the result.
    #[inline]
    pub fn transform_point3(&self, rhs: FixedVec3) -> FixedVec3 {
        let transformed = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ONE));
        FixedVec3::new(transformed.x, transformed.y, transformed.z)
    }

    /// Transforms `rhs` as a direction in the three-dimensional space.
    ///
    /// Computes the product `self * (x, y, z, 0)` and takes the `x`, `y` and
    /// `z` components of the result.
    #[inline]
    pub fn transform_vector3(&self, rhs: FixedVec3) -> FixedVec3 {
        let transformed = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ZERO));
        FixedVec3::new(transformed.x, transformed.y, transformed.z)
    }

    /// Projects the point `rhs` with a perspective projection.
    ///
    /// Computes the product `self * (x, y, z, 1)` and then divides the result
    /// by its own `w` component.
    #[inline]
    pub fn project_point3(&self, rhs: FixedVec3) -> FixedVec3 {
        let projected = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ONE));
        let reciprocal = recip_or_zero(projected.w);
        FixedVec3::new(
            projected.x * reciprocal,
            projected.y * reciprocal,
            projected.z * reciprocal,
        )
    }

    /// Creates a view matrix for a left-handed coordinate system.
    ///
    /// The camera is placed at `eye` and looks at `center`, the up direction
    /// is given by the vector `up`. If the direction vector has zero length,
    /// the identity matrix is returned.
    #[inline]
    pub fn look_at_lh(eye: FixedVec3, center: FixedVec3, up: FixedVec3) -> Self {
        Self::look_to_lh(eye, center - eye, up)
    }

    /// Creates a view matrix for a right-handed coordinate system.
    ///
    /// The camera is placed at `eye` and looks at `center`, the up direction
    /// is given by the vector `up`. If the direction vector has zero length,
    /// the identity matrix is returned.
    #[inline]
    pub fn look_at_rh(eye: FixedVec3, center: FixedVec3, up: FixedVec3) -> Self {
        Self::look_to_rh(eye, center - eye, up)
    }

    /// Creates a view matrix for a left-handed coordinate system from a
    /// direction.
    ///
    /// The camera is placed at `eye` and looks along `direction`, the up
    /// direction is given by the vector `up`. If the direction vector has zero
    /// length, the identity matrix is returned.
    pub fn look_to_lh(eye: FixedVec3, direction: FixedVec3, up: FixedVec3) -> Self {
        let forward = direction.normalize_or_zero();
        if forward.length().is_zero() {
            return Self::IDENTITY;
        }

        let right = up.cross(forward).normalize_or_zero();
        let upwards = forward.cross(right);

        Self::from_cols(
            FixedVec4::new(right.x, upwards.x, forward.x, Fixed::ZERO),
            FixedVec4::new(right.y, upwards.y, forward.y, Fixed::ZERO),
            FixedVec4::new(right.z, upwards.z, forward.z, Fixed::ZERO),
            FixedVec4::new(
                -right.dot(eye),
                -upwards.dot(eye),
                -forward.dot(eye),
                Fixed::ONE,
            ),
        )
    }

    /// Creates a view matrix for a right-handed coordinate system from a
    /// direction.
    ///
    /// The camera is placed at `eye` and looks along `direction`, the up
    /// direction is given by the vector `up`. If the direction vector has zero
    /// length, the identity matrix is returned.
    pub fn look_to_rh(eye: FixedVec3, direction: FixedVec3, up: FixedVec3) -> Self {
        let forward = direction.normalize_or_zero();
        if forward.length().is_zero() {
            return Self::IDENTITY;
        }

        let right = forward.cross(up).normalize_or_zero();
        let upwards = right.cross(forward);

        Self::from_cols(
            FixedVec4::new(right.x, upwards.x, -forward.x, Fixed::ZERO),
            FixedVec4::new(right.y, upwards.y, -forward.y, Fixed::ZERO),
            FixedVec4::new(right.z, upwards.z, -forward.z, Fixed::ZERO),
            FixedVec4::new(
                -right.dot(eye),
                -upwards.dot(eye),
                forward.dot(eye),
                Fixed::ONE,
            ),
        )
    }

    /// Creates a perspective projection matrix for a right-handed coordinate
    /// system.
    ///
    /// The values correspond to the `gluPerspective` call: `fov_y_radians` is
    /// the vertical field of view in radians, `aspect` is the aspect ratio,
    /// `near` and `far` are the distances to the near and far clipping
    /// planes.
    pub fn perspective_rh_gl(fov_y_radians: Fixed, aspect: Fixed, near: Fixed, far: Fixed) -> Self {
        let two = Fixed::from_int(2);
        let tangent = (fov_y_radians * Fixed::HALF).tan().unwrap_or(Fixed::ZERO);
        let focal = recip_or_zero(tangent);
        let inverse_range = recip_or_zero(far - near);

        Self::from_cols(
            FixedVec4::new(
                focal * recip_or_zero(aspect),
                Fixed::ZERO,
                Fixed::ZERO,
                Fixed::ZERO,
            ),
            FixedVec4::new(Fixed::ZERO, focal, Fixed::ZERO, Fixed::ZERO),
            // The matrix is stored in column-major order, so the row `2` of
            // the `glu` matrix is split across the columns: `z_axis.z` and
            // `w_axis.z`.
            FixedVec4::new(
                Fixed::ZERO,
                Fixed::ZERO,
                -(far + near) * inverse_range,
                Fixed::NEG_ONE,
            ),
            FixedVec4::new(
                Fixed::ZERO,
                Fixed::ZERO,
                -two * far * near * inverse_range,
                Fixed::ZERO,
            ),
        )
    }

    /// Creates an orthographic projection matrix for a right-handed coordinate
    /// system.
    ///
    /// The values correspond to the `gluOrtho` call: `left`, `right`, `bottom`
    /// and `top` are the bounds of the visible area, `near` and `far` are the
    /// distances to the near and far clipping planes.
    pub fn orthographic_rh_gl(
        left: Fixed,
        right: Fixed,
        bottom: Fixed,
        top: Fixed,
        near: Fixed,
        far: Fixed,
    ) -> Self {
        let two = Fixed::from_int(2);
        let inverse_width = recip_or_zero(right - left);
        let inverse_height = recip_or_zero(top - bottom);
        let inverse_depth = recip_or_zero(far - near);

        Self::from_cols(
            FixedVec4::new(two * inverse_width, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, two * inverse_height, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, -two * inverse_depth, Fixed::ZERO),
            FixedVec4::new(
                (right + left) * recip_or_zero(left - right),
                (top + bottom) * recip_or_zero(bottom - top),
                -(far + near) * inverse_depth,
                Fixed::ONE,
            ),
        )
    }

    /// Returns `true` if all components are finite.
    ///
    /// The [`Fixed`] type has no representation for infinity and `NaN`, so the
    /// result is always `true`.
    #[inline]
    pub fn is_finite(&self) -> bool {
        true
    }

    /// Returns `true` if at least one component is `NaN`.
    ///
    /// The [`Fixed`] type has no representation for `NaN`, so the result is
    /// always `false`.
    #[inline]
    pub fn is_nan(&self) -> bool {
        false
    }
}

/// Returns the column of the matrix with the given index.
///
/// An index outside the range `0..4` yields the zero column.
#[inline]
fn matrix_column(matrix: &FixedMat4, index: usize) -> FixedVec4 {
    match index {
        0 => matrix.x_axis,
        1 => matrix.y_axis,
        2 => matrix.z_axis,
        3 => matrix.w_axis,
        _ => FixedVec4::ZERO,
    }
}

/// Returns the matrix element `matrix[row][column]`.
#[inline]
fn element(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    matrix_column(matrix, column)[row]
}

/// Returns the minor of the matrix: the determinant of the 3x3 submatrix
/// obtained by removing the row `row` and the column `column`.
fn minor3(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    let mut rows = [0usize; 3];
    let mut columns = [0usize; 3];

    let mut row_index = 0;
    for index in 0..4 {
        if index != row {
            rows[row_index] = index;
            row_index += 1;
        }
    }

    let mut column_index = 0;
    for index in 0..4 {
        if index != column {
            columns[column_index] = index;
            column_index += 1;
        }
    }

    let first = matrix_column(matrix, columns[0]);
    let second = matrix_column(matrix, columns[1]);
    let third = matrix_column(matrix, columns[2]);

    let a = FixedVec3::new(first[rows[0]], first[rows[1]], first[rows[2]]);
    let b = FixedVec3::new(second[rows[0]], second[rows[1]], second[rows[2]]);
    let c = FixedVec3::new(third[rows[0]], third[rows[1]], third[rows[2]]);

    a.x * (b.y * c.z - b.z * c.y) - b.x * (a.y * c.z - a.z * c.y) + c.x * (a.y * b.z - a.z * b.y)
}

/// Returns the cofactor of the element `matrix[row][column]`.
fn cofactor(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    let minor = minor3(matrix, row, column);
    if (row + column).is_multiple_of(2) {
        minor
    } else {
        -minor
    }
}

/// Returns the column of the inverse matrix with the given index.
///
/// The inverse matrix is the transposed matrix of cofactors divided by the
/// determinant.
fn inverse_column(matrix: &FixedMat4, index: usize, reciprocal: Fixed) -> FixedVec4 {
    let x = cofactor(matrix, index, 0) * reciprocal;
    let y = cofactor(matrix, index, 1) * reciprocal;
    let z = cofactor(matrix, index, 2) * reciprocal;
    let w = cofactor(matrix, index, 3) * reciprocal;
    FixedVec4::new(x, y, z, w)
}

/// Returns the component-wise quotient of two vectors.
///
/// Division by zero yields zero instead of an error.
#[inline]
fn div_vec(lhs: FixedVec4, rhs: FixedVec4) -> FixedVec4 {
    FixedVec4::new(
        div_or_zero(lhs.x, rhs.x),
        div_or_zero(lhs.y, rhs.y),
        div_or_zero(lhs.z, rhs.z),
        div_or_zero(lhs.w, rhs.w),
    )
}

/// Returns the columns of the rotation matrix corresponding to the
/// quaternion.
///
/// The formula matches the one used in the quaternion module, but it is
/// duplicated here because the module does not expose it.
fn rotation_columns(rotation: FixedQuat) -> (FixedVec4, FixedVec4, FixedVec4) {
    let (x, y, z, w) = (rotation.x, rotation.y, rotation.z, rotation.w);
    let two = Fixed::from_int(2);
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let yz = y * z;
    let zx = z * x;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    (
        FixedVec4::new(
            Fixed::ONE - two * (yy + zz),
            two * (xy + wz),
            two * (zx - wy),
            Fixed::ZERO,
        ),
        FixedVec4::new(
            two * (xy - wz),
            Fixed::ONE - two * (xx + zz),
            two * (yz + wx),
            Fixed::ZERO,
        ),
        FixedVec4::new(
            two * (zx + wy),
            two * (yz - wx),
            Fixed::ONE - two * (xx + yy),
            Fixed::ZERO,
        ),
    )
}

/// Returns the rotation quaternion corresponding to the columns of the
/// matrix.
///
/// The columns must form an orthonormal basis with a positive orientation.
fn quat_from_rotation_columns(
    x_axis: FixedVec3,
    y_axis: FixedVec3,
    z_axis: FixedVec3,
) -> FixedQuat {
    let m00 = x_axis.x;
    let m01 = y_axis.x;
    let m02 = z_axis.x;
    let m10 = x_axis.y;
    let m11 = y_axis.y;
    let m12 = z_axis.y;
    let m20 = x_axis.z;
    let m21 = y_axis.z;
    let m22 = z_axis.z;

    let trace = m00 + m11 + m22;

    if trace > Fixed::ZERO {
        let s = sqrt_or_zero(trace + Fixed::ONE) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m21 - m12) * reciprocal,
            (m02 - m20) * reciprocal,
            (m10 - m01) * reciprocal,
            s * QUARTER,
        )
    } else if m00 > m11 && m00 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m00 - m11 - m22) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            s * QUARTER,
            (m01 + m10) * reciprocal,
            (m02 + m20) * reciprocal,
            (m21 - m12) * reciprocal,
        )
    } else if m11 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m11 - m00 - m22) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m01 + m10) * reciprocal,
            s * QUARTER,
            (m12 + m21) * reciprocal,
            (m02 - m20) * reciprocal,
        )
    } else {
        let s = sqrt_or_zero(Fixed::ONE + m22 - m00 - m11) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m02 + m20) * reciprocal,
            (m12 + m21) * reciprocal,
            s * QUARTER,
            (m10 - m01) * reciprocal,
        )
    }
}

impl Default for FixedMat4 {
    /// Returns the identity matrix.
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl core::fmt::Debug for FixedMat4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedMat4({:?}, {:?}, {:?}, {:?})",
            self.x_axis, self.y_axis, self.z_axis, self.w_axis
        )
    }
}

impl core::fmt::Display for FixedMat4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {}, {}, {})\n({}, {}, {}, {})\n({}, {}, {}, {})\n({}, {}, {}, {})",
            self.x_axis.x,
            self.y_axis.x,
            self.z_axis.x,
            self.w_axis.x,
            self.x_axis.y,
            self.y_axis.y,
            self.z_axis.y,
            self.w_axis.y,
            self.x_axis.z,
            self.y_axis.z,
            self.z_axis.z,
            self.w_axis.z,
            self.x_axis.w,
            self.y_axis.w,
            self.z_axis.w,
            self.w_axis.w,
        )
    }
}

impl Add for FixedMat4 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        )
    }
}

impl AddAssign for FixedMat4 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedMat4 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        )
    }
}

impl SubAssign for FixedMat4 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedMat4 {
    type Output = Self;

    /// Performs a **matrix product** `self * rhs`.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_mat(&rhs)
    }
}

impl MulAssign for FixedMat4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<FixedVec4> for FixedMat4 {
    type Output = FixedVec4;

    #[inline]
    fn mul(self, rhs: FixedVec4) -> FixedVec4 {
        self.mul_vec(rhs)
    }
}

impl Mul<Fixed> for FixedMat4 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        self.mul_scalar(rhs)
    }
}

impl MulAssign<Fixed> for FixedMat4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div<Fixed> for FixedMat4 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        self.div_scalar(rhs)
    }
}

impl DivAssign<Fixed> for FixedMat4 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}
