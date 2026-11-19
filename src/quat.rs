//! A quaternion with fixed-point components.
//!
//! The API mirrors [`glam::Quat`](https://docs.rs/glam/latest/glam/struct.Quat.html),
//! but the components are stored as the fixed-point number [`Fixed`].
//!
//! A quaternion describes a rotation: for an axis `axis` and an angle `angle`
//! the vector part equals `axis * sin(angle / 2)` and the scalar part equals
//! `cos(angle / 2)`.
//!
//! # Examples
//!
//! ```
//! use fixed_vec::{Fixed, FixedQuat, FixedVec3};
//!
//! let angle = Fixed::from_f64(core::f64::consts::FRAC_PI_2);
//! let rotation = FixedQuat::from_rotation_z(angle);
//! let rotated = rotation.mul_vec3(FixedVec3::X);
//! assert!((rotated.y.to_f64() - 1.0).abs() < 1e-6);
//! ```

use core::ops::{Add, Mul, MulAssign, Neg, Sub};

use fixed96q32::Fixed;

use crate::common::{EPSILON, div_or_zero, recip_or_zero, sin_cos_or_zero, sqrt_or_zero};
use crate::euler::FixedEulerRot;
use crate::vec3::FixedVec3;
use crate::vec4::FixedVec4;

/// The threshold at which a quaternion is considered nearly the identity.
///
/// It corresponds to `1 - 1e-6`, that is a rotation angle of about `0.0028`
/// radians.
const NEAR_IDENTITY_THRESHOLD: Fixed = Fixed::from_raw(4_294_963_001);

/// The threshold that defines the degenerate case of extracting Euler angles.
const EULER_GIMBAL_EPSILON: Fixed = Fixed::from_raw(6_871_952);

/// The zero quaternion.
const ZERO: FixedQuat = FixedQuat {
    x: Fixed::ZERO,
    y: Fixed::ZERO,
    z: Fixed::ZERO,
    w: Fixed::ZERO,
};

/// A quaternion.
///
/// The API mirrors [`glam::Quat`](https://docs.rs/glam/latest/glam/struct.Quat.html),
/// but the components are stored as the fixed-point number [`Fixed`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct FixedQuat {
    /// The first component of the quaternion.
    pub x: Fixed,
    /// The second component of the quaternion.
    pub y: Fixed,
    /// The third component of the quaternion.
    pub z: Fixed,
    /// The fourth component of the quaternion.
    pub w: Fixed,
}

impl FixedQuat {
    /// The identity quaternion, which describes no rotation.
    pub const IDENTITY: Self = Self {
        x: Fixed::ZERO,
        y: Fixed::ZERO,
        z: Fixed::ZERO,
        w: Fixed::ONE,
    };

    /// Creates a quaternion from four components.
    #[inline]
    pub const fn from_xyzw(x: Fixed, y: Fixed, z: Fixed, w: Fixed) -> Self {
        Self { x, y, z, w }
    }

    /// Creates a quaternion from an array of components.
    #[inline]
    pub const fn from_array(array: [Fixed; 4]) -> Self {
        Self::from_xyzw(array[0], array[1], array[2], array[3])
    }

    /// Returns the array of quaternion components.
    #[inline]
    pub const fn to_array(self) -> [Fixed; 4] {
        [self.x, self.y, self.z, self.w]
    }

    /// Creates a quaternion from a vector whose length defines the rotation angle.
    ///
    /// The direction of the vector defines the rotation axis and its length the
    /// angle in radians. The zero vector gives the identity quaternion.
    #[inline]
    pub fn from_scaled_axis(axis: FixedVec3) -> Self {
        let length = axis.length();
        if length.is_zero() {
            return Self::IDENTITY;
        }
        let (sin, cos) = sin_cos_or_zero(length * Fixed::HALF);
        let scale = sin * recip_or_zero(length);
        Self::from_xyzw(axis.x * scale, axis.y * scale, axis.z * scale, cos)
    }

    /// Creates a quaternion from a rotation axis and an angle in radians.
    ///
    /// The axis is normalized, so its length does not affect the result.
    #[inline]
    pub fn from_axis_angle(axis: FixedVec3, angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle * Fixed::HALF);
        let axis = axis.normalize_or_zero();
        Self::from_xyzw(axis.x * sin, axis.y * sin, axis.z * sin, cos)
    }

    /// Creates a rotation quaternion around the `x` axis.
    #[inline]
    pub fn from_rotation_x(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle * Fixed::HALF);
        Self::from_xyzw(sin, Fixed::ZERO, Fixed::ZERO, cos)
    }

    /// Creates a rotation quaternion around the `y` axis.
    #[inline]
    pub fn from_rotation_y(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle * Fixed::HALF);
        Self::from_xyzw(Fixed::ZERO, sin, Fixed::ZERO, cos)
    }

    /// Creates a rotation quaternion around the `z` axis.
    #[inline]
    pub fn from_rotation_z(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle * Fixed::HALF);
        Self::from_xyzw(Fixed::ZERO, Fixed::ZERO, sin, cos)
    }

    /// Creates a quaternion from Euler angles.
    ///
    /// The angles correspond to the axes in the order `order`: for
    /// [`FixedEulerRot::XYZ`] the first angle defines the rotation around `x`,
    /// the second one around `y` and the third one around `z`. The other
    /// variants follow the same rule: the first angle corresponds to the first
    /// letter of the order name and so on.
    ///
    /// The rotations are applied in the same order in which the axes are
    /// listed: first the rotation around the first axis, then around the second
    /// one and finally around the third one.
    pub fn from_euler(x: Fixed, y: Fixed, z: Fixed, order: FixedEulerRot) -> Self {
        match order {
            FixedEulerRot::XYZ => Self::from_rotation_x(x)
                .mul_quat(Self::from_rotation_y(y))
                .mul_quat(Self::from_rotation_z(z)),
            FixedEulerRot::XZY => Self::from_rotation_x(x)
                .mul_quat(Self::from_rotation_z(y))
                .mul_quat(Self::from_rotation_y(z)),
            FixedEulerRot::YXZ => Self::from_rotation_y(x)
                .mul_quat(Self::from_rotation_x(y))
                .mul_quat(Self::from_rotation_z(z)),
            FixedEulerRot::YZX => Self::from_rotation_y(x)
                .mul_quat(Self::from_rotation_z(y))
                .mul_quat(Self::from_rotation_x(z)),
            FixedEulerRot::ZXY => Self::from_rotation_z(x)
                .mul_quat(Self::from_rotation_x(y))
                .mul_quat(Self::from_rotation_y(z)),
            FixedEulerRot::ZYX => Self::from_rotation_z(x)
                .mul_quat(Self::from_rotation_y(y))
                .mul_quat(Self::from_rotation_x(z)),
        }
    }

    /// Creates a rotation quaternion along the shortest arc between two
    /// directions.
    ///
    /// The directions are normalized. If they coincide, the identity quaternion
    /// is returned, and if they are opposite, a full turn around any
    /// perpendicular axis.
    pub fn from_rotation_arc(from: FixedVec3, to: FixedVec3) -> Self {
        let from = from.normalize_or_zero();
        let to = to.normalize_or_zero();
        let dot = from.dot(to);

        if dot > Fixed::ONE - EPSILON {
            return Self::IDENTITY;
        }
        if dot < -(Fixed::ONE - EPSILON) {
            return Self::from_axis_angle(any_orthonormal_vector(from), fixed96q32::consts::PI);
        }

        let cross = from.cross(to);
        Self::from_xyzw(cross.x, cross.y, cross.z, Fixed::ONE + dot).normalize_or(Self::IDENTITY)
    }

    /// Returns the rotation axis and the angle in radians.
    ///
    /// For the identity quaternion the `x` axis and a zero angle are returned.
    pub fn to_axis_angle(self) -> (FixedVec3, Fixed) {
        let vector = FixedVec3::new(self.x, self.y, self.z);
        let length = vector.length();
        if length < EPSILON {
            return (FixedVec3::X, Fixed::ZERO);
        }
        let angle = Fixed::from_int(2) * atan2_or_zero(length, self.w);
        (vector * recip_or_zero(length), angle)
    }

    /// Returns a vector whose length equals the rotation angle and whose
    /// direction is the rotation axis.
    pub fn to_scaled_axis(self) -> FixedVec3 {
        let (axis, angle) = self.to_axis_angle();
        axis * angle
    }

    /// Returns the Euler angles in the order `order`.
    ///
    /// The angle values correspond to the axes in the same way as in
    /// [`FixedQuat::from_euler`]. The quaternion must be normalized.
    pub fn to_euler(self, order: FixedEulerRot) -> FixedVec3 {
        let columns = self.to_rotation_columns();
        let (i, j, k, parity_even) = match order {
            FixedEulerRot::XYZ => (0, 1, 2, true),
            FixedEulerRot::XZY => (0, 2, 1, false),
            FixedEulerRot::YXZ => (1, 0, 2, false),
            FixedEulerRot::YZX => (1, 2, 0, true),
            FixedEulerRot::ZXY => (2, 0, 1, true),
            FixedEulerRot::ZYX => (2, 1, 0, false),
        };

        let cy = sqrt_or_zero(columns[i][i] * columns[i][i] + columns[j][i] * columns[j][i]);
        let (first, second, third) = if cy > EULER_GIMBAL_EPSILON {
            (
                atan2_or_zero(columns[k][j], columns[k][k]),
                atan2_or_zero(-columns[k][i], cy),
                atan2_or_zero(columns[j][i], columns[i][i]),
            )
        } else {
            (
                atan2_or_zero(-columns[j][k], columns[j][j]),
                atan2_or_zero(-columns[k][i], cy),
                Fixed::ZERO,
            )
        };

        let sign = if parity_even {
            Fixed::NEG_ONE
        } else {
            Fixed::ONE
        };
        FixedVec3::new(first * sign, second * sign, third * sign)
    }

    /// Returns the rotation angle around the `x` axis in radians.
    ///
    /// For an arbitrary quaternion this returns the Euler decomposition angle in
    /// the `XYZ` order (the roll angle). For a pure rotation around the `x` axis
    /// the exact rotation angle is returned.
    pub fn to_rotation_x(self) -> Fixed {
        let sin = Fixed::from_int(2) * (self.w * self.x + self.y * self.z);
        let cos = Fixed::ONE - Fixed::from_int(2) * (self.x * self.x + self.y * self.y);
        atan2_or_zero(sin, cos)
    }

    /// Returns the rotation angle around the `y` axis in radians.
    ///
    /// For an arbitrary quaternion this returns the Euler decomposition angle in
    /// the `XYZ` order (the pitch angle). The value is restricted to the range
    /// `[-pi / 2, pi / 2]`, just like the pitch angle of any Euler decomposition.
    pub fn to_rotation_y(self) -> Fixed {
        let sin = Fixed::from_int(2) * (self.w * self.y - self.x * self.z);
        sin.clamp(Fixed::NEG_ONE, Fixed::ONE)
            .asin()
            .unwrap_or(Fixed::ZERO)
    }

    /// Returns the rotation angle around the `z` axis in radians.
    ///
    /// For an arbitrary quaternion this returns the Euler decomposition angle in
    /// the `XYZ` order (the yaw angle). For a pure rotation around the `z` axis
    /// the exact rotation angle is returned.
    pub fn to_rotation_z(self) -> Fixed {
        let sin = Fixed::from_int(2) * (self.w * self.z + self.x * self.y);
        let cos = Fixed::ONE - Fixed::from_int(2) * (self.y * self.y + self.z * self.z);
        atan2_or_zero(sin, cos)
    }

    /// Returns the product of two quaternions (the Hamilton product).
    ///
    /// The result describes the rotation that applies `rhs` first and `self`
    /// afterwards.
    #[inline]
    pub fn mul_quat(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
            self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        )
    }

    /// Rotates a vector by the quaternion.
    #[inline]
    pub fn mul_vec3(self, rhs: FixedVec3) -> FixedVec3 {
        let u = FixedVec3::new(self.x, self.y, self.z);
        let two = Fixed::from_int(2);
        rhs * (two * self.w * self.w - Fixed::ONE)
            + u * (two * u.dot(rhs))
            + u.cross(rhs) * (two * self.w)
    }

    /// Rotates a vector by the quaternion, preserving the `w` component.
    #[inline]
    pub fn mul_vec4(self, rhs: FixedVec4) -> FixedVec4 {
        let rotated = self.mul_vec3(FixedVec3::new(rhs.x, rhs.y, rhs.z));
        FixedVec4::new(rotated.x, rotated.y, rotated.z, rhs.w)
    }

    /// Returns the dot product of two quaternions.
    #[inline]
    pub fn dot(self, rhs: Self) -> Fixed {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }

    /// Returns the length of the quaternion.
    #[inline]
    pub fn length(self) -> Fixed {
        sqrt_or_zero(self.length_squared())
    }

    /// Returns the squared length of the quaternion.
    #[inline]
    pub fn length_squared(self) -> Fixed {
        self.dot(self)
    }

    /// Returns the reciprocal of the quaternion length.
    #[inline]
    pub fn length_recip(self) -> Fixed {
        recip_or_zero(self.length())
    }

    /// Returns a quaternion of unit length with the same direction as `self`.
    ///
    /// The zero quaternion is replaced by the identity quaternion.
    #[inline]
    pub fn normalize(self) -> Self {
        self.normalize_or(Self::IDENTITY)
    }

    /// Returns the normalized quaternion or [`None`] if the length is zero.
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let length = self.length();
        if length.is_zero() {
            None
        } else {
            Some(self * recip_or_zero(length))
        }
    }

    /// Returns the normalized quaternion or the zero quaternion.
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        self.try_normalize().unwrap_or(ZERO)
    }

    /// Returns the normalized quaternion or `fallback` if the length is zero.
    #[inline]
    pub fn normalize_or(self, fallback: Self) -> Self {
        self.try_normalize().unwrap_or(fallback)
    }

    /// Returns `true` if the quaternion describes a negligible rotation.
    #[inline]
    pub fn is_near_identity(self) -> bool {
        self.w.abs() > NEAR_IDENTITY_THRESHOLD
    }

    /// Returns the conjugate quaternion.
    #[inline]
    pub fn conjugate(self) -> Self {
        Self::from_xyzw(-self.x, -self.y, -self.z, self.w)
    }

    /// Returns the inverse quaternion.
    ///
    /// For a unit quaternion it coincides with the conjugate. For the zero
    /// quaternion the zero quaternion is returned.
    pub fn inverse(self) -> Self {
        let scale = recip_or_zero(self.length_squared());
        Self::from_xyzw(
            -self.x * scale,
            -self.y * scale,
            -self.z * scale,
            self.w * scale,
        )
    }

    /// Returns the angle between two quaternions in radians.
    ///
    /// The result lies in the range `[0, pi]`.
    pub fn angle_between(self, rhs: Self) -> Fixed {
        let dot = self.dot(rhs).abs().min(Fixed::ONE);
        Fixed::from_int(2) * dot.acos().unwrap_or(Fixed::ZERO)
    }

    /// Performs a spherical interpolation between `self` and `rhs`.
    ///
    /// If the quaternions describe nearly the same rotation, a linear
    /// interpolation with normalization is used.
    pub fn slerp(self, rhs: Self, t: Fixed) -> Self {
        let mut end = rhs;
        let mut dot = self.dot(end);
        if dot < Fixed::ZERO {
            end = -end;
            dot = -dot;
        }
        if dot > Fixed::ONE - EPSILON {
            return self.lerp(end, t);
        }

        let theta = dot.acos().unwrap_or(Fixed::ZERO);
        let sin_theta = theta.sin().unwrap_or(Fixed::ZERO);
        if sin_theta.is_zero() {
            return self.lerp(end, t);
        }

        let scale1 = (theta * (Fixed::ONE - t)).sin().unwrap_or(Fixed::ZERO);
        let scale2 = (theta * t).sin().unwrap_or(Fixed::ZERO);
        (self * scale1 + end * scale2) * recip_or_zero(sin_theta)
    }

    /// Performs a linear interpolation between `self` and `rhs` with
    /// normalization.
    ///
    /// If the rotations are opposite, `rhs` is negated so that the path is the
    /// shortest one.
    pub fn lerp(self, rhs: Self, t: Fixed) -> Self {
        let bias = if self.dot(rhs) >= Fixed::ZERO {
            Fixed::ONE
        } else {
            Fixed::NEG_ONE
        };
        (self * (Fixed::ONE - t) + rhs * (bias * t)).normalize()
    }

    /// Returns `true` if all components are finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        true
    }

    /// Returns `true` if at least one component is `NaN`.
    #[inline]
    pub fn is_nan(self) -> bool {
        false
    }

    /// Returns the columns of the rotation matrix corresponding to the quaternion.
    fn to_rotation_columns(self) -> [FixedVec3; 3] {
        let (x, y, z, w) = (self.x, self.y, self.z, self.w);
        let two = Fixed::from_int(2);
        [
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
        ]
    }
}

impl FixedQuat {
    /// Creates a rotation quaternion from a 3x3 matrix.
    ///
    /// The Shepperd algorithm is used: the branch that does not lose precision
    /// is selected from the matrix elements. The matrix must be orthogonal with
    /// a positive determinant, that is, it must describe a pure rotation.
    ///
    /// # Examples
    ///
    /// ```
    /// use fixed96q32::Fixed;
    /// use fixed_vec::{FixedMat3, FixedQuat};
    ///
    /// let matrix = FixedMat3::from_rotation_z(Fixed::from_f64(std::f64::consts::FRAC_PI_2));
    /// let quat = FixedQuat::from_mat3(&matrix);
    /// assert!((quat.to_rotation_z().to_f64() - std::f64::consts::FRAC_PI_2).abs() < 1e-6);
    /// ```
    pub fn from_mat3(matrix: &crate::mat3::FixedMat3) -> Self {
        let trace = matrix.x_axis.x + matrix.y_axis.y + matrix.z_axis.z;

        if trace > Fixed::ZERO {
            let scale = sqrt_or_zero(trace + Fixed::ONE) * Fixed::from_int(2);
            Self::from_xyzw(
                div_or_zero(matrix.y_axis.z - matrix.z_axis.y, scale),
                div_or_zero(matrix.z_axis.x - matrix.x_axis.z, scale),
                div_or_zero(matrix.x_axis.y - matrix.y_axis.x, scale),
                scale * Fixed::from_parts(0, 1_073_741_824),
            )
        } else if matrix.x_axis.x > matrix.y_axis.y && matrix.x_axis.x > matrix.z_axis.z {
            let scale =
                sqrt_or_zero(Fixed::ONE + matrix.x_axis.x - matrix.y_axis.y - matrix.z_axis.z)
                    * Fixed::from_int(2);
            Self::from_xyzw(
                scale * Fixed::from_parts(0, 1_073_741_824),
                div_or_zero(matrix.x_axis.y + matrix.y_axis.x, scale),
                div_or_zero(matrix.x_axis.z + matrix.z_axis.x, scale),
                div_or_zero(matrix.y_axis.z - matrix.z_axis.y, scale),
            )
        } else if matrix.y_axis.y > matrix.z_axis.z {
            let scale =
                sqrt_or_zero(Fixed::ONE + matrix.y_axis.y - matrix.x_axis.x - matrix.z_axis.z)
                    * Fixed::from_int(2);
            Self::from_xyzw(
                div_or_zero(matrix.x_axis.y + matrix.y_axis.x, scale),
                scale * Fixed::from_parts(0, 1_073_741_824),
                div_or_zero(matrix.y_axis.z + matrix.z_axis.y, scale),
                div_or_zero(matrix.z_axis.x - matrix.x_axis.z, scale),
            )
        } else {
            let scale =
                sqrt_or_zero(Fixed::ONE + matrix.z_axis.z - matrix.x_axis.x - matrix.y_axis.y)
                    * Fixed::from_int(2);
            Self::from_xyzw(
                div_or_zero(matrix.x_axis.z + matrix.z_axis.x, scale),
                div_or_zero(matrix.y_axis.z + matrix.z_axis.y, scale),
                scale * Fixed::from_parts(0, 1_073_741_824),
                div_or_zero(matrix.x_axis.y - matrix.y_axis.x, scale),
            )
        }
    }

    /// Creates a rotation quaternion from a 4x4 matrix.
    ///
    /// The linear part of the matrix is used, that is, the first three columns.
    pub fn from_mat4(matrix: &crate::mat4::FixedMat4) -> Self {
        let linear = crate::mat3::FixedMat3::from_cols(
            FixedVec3::new(matrix.x_axis.x, matrix.x_axis.y, matrix.x_axis.z),
            FixedVec3::new(matrix.y_axis.x, matrix.y_axis.y, matrix.y_axis.z),
            FixedVec3::new(matrix.z_axis.x, matrix.z_axis.y, matrix.z_axis.z),
        );

        Self::from_mat3(&linear)
    }
}

/// Returns the arc tangent `atan2(y, x)` or zero if the computation is impossible.
fn atan2_or_zero(y: Fixed, x: Fixed) -> Fixed {
    y.atan2(x).unwrap_or(Fixed::ZERO)
}

/// Returns a unit vector perpendicular to `vector`.
fn any_orthonormal_vector(vector: FixedVec3) -> FixedVec3 {
    let axis = if vector.x.abs() <= vector.y.abs() && vector.x.abs() <= vector.z.abs() {
        FixedVec3::X
    } else if vector.y.abs() <= vector.z.abs() {
        FixedVec3::Y
    } else {
        FixedVec3::Z
    };
    vector.cross(axis).normalize_or(FixedVec3::X)
}

impl core::fmt::Debug for FixedQuat {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedQuat({}, {}, {}, {})",
            self.x, self.y, self.z, self.w
        )
    }
}

impl core::fmt::Display for FixedQuat {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {}, {}, {})",
            self.x, self.y, self.z, self.w
        )
    }
}

impl Mul for FixedQuat {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_quat(rhs)
    }
}

impl MulAssign for FixedQuat {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = self.mul_quat(rhs);
    }
}

impl Mul<FixedVec3> for FixedQuat {
    type Output = FixedVec3;

    #[inline]
    fn mul(self, rhs: FixedVec3) -> FixedVec3 {
        self.mul_vec3(rhs)
    }
}

impl Mul<FixedVec4> for FixedQuat {
    type Output = FixedVec4;

    #[inline]
    fn mul(self, rhs: FixedVec4) -> FixedVec4 {
        self.mul_vec4(rhs)
    }
}

impl Mul<Fixed> for FixedQuat {
    type Output = Self;

    /// Multiplies all components of the quaternion by a scalar.
    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        Self::from_xyzw(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

impl Neg for FixedQuat {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::from_xyzw(-self.x, -self.y, -self.z, -self.w)
    }
}

impl Add for FixedQuat {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}

impl Sub for FixedQuat {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl core::iter::Sum for FixedQuat {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(ZERO, |accumulator, value| accumulator + value)
    }
}

impl core::iter::Product for FixedQuat {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::IDENTITY, |accumulator, value| {
            accumulator.mul_quat(value)
        })
    }
}

impl From<[Fixed; 4]> for FixedQuat {
    #[inline]
    fn from(array: [Fixed; 4]) -> Self {
        Self::from_array(array)
    }
}

impl From<FixedQuat> for [Fixed; 4] {
    #[inline]
    fn from(quaternion: FixedQuat) -> Self {
        quaternion.to_array()
    }
}

impl From<(Fixed, Fixed, Fixed, Fixed)> for FixedQuat {
    #[inline]
    fn from((x, y, z, w): (Fixed, Fixed, Fixed, Fixed)) -> Self {
        Self::from_xyzw(x, y, z, w)
    }
}

impl From<FixedQuat> for (Fixed, Fixed, Fixed, Fixed) {
    #[inline]
    fn from(quaternion: FixedQuat) -> Self {
        (quaternion.x, quaternion.y, quaternion.z, quaternion.w)
    }
}

impl IntoIterator for FixedQuat {
    type Item = Fixed;
    type IntoIter = core::array::IntoIter<Fixed, 4>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.to_array().into_iter()
    }
}

impl<'a> IntoIterator for &'a FixedQuat {
    type Item = &'a Fixed;
    type IntoIter = core::array::IntoIter<&'a Fixed, 4>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        [&self.x, &self.y, &self.z, &self.w].into_iter()
    }
}
