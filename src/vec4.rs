//! A four-dimensional vector with fixed-point components.

use core::cmp::Ordering;
use core::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
    SubAssign,
};

use fixed96q32::Fixed;

use crate::common::{EPSILON, approx_eq, div_or_zero, recip_or_zero, sqrt_or_zero};
use crate::vec3::FixedVec3;

/// A four-component vector.
///
/// The API mirrors [`glam::Vec4`](https://docs.rs/glam/latest/glam/struct.Vec4.html),
/// but the components are stored as the fixed-point number [`Fixed`].
///
/// # Examples
///
/// ```
/// use fixed_vec::FixedVec4;
///
/// let vector = FixedVec4::new(
///     1.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
/// );
/// assert_eq!(vector.length_squared().to_f64(), 1.0);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct FixedVec4 {
    /// The first component of the vector.
    pub x: Fixed,
    /// The second component of the vector.
    pub y: Fixed,
    /// The third component of the vector.
    pub z: Fixed,
    /// The fourth component of the vector.
    pub w: Fixed,
}

impl FixedVec4 {
    /// The zero vector.
    pub const ZERO: Self = Self::splat(Fixed::ZERO);
    /// A vector with all components equal to one.
    pub const ONE: Self = Self::splat(Fixed::ONE);
    /// A unit vector along the `x` axis.
    pub const X: Self = Self::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
    /// A unit vector along the `y` axis.
    pub const Y: Self = Self::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO);
    /// A unit vector along the `z` axis.
    pub const Z: Self = Self::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO);
    /// A unit vector along the `w` axis.
    pub const W: Self = Self::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE);
    /// The vector `(-1, 0, 0, 0)`.
    pub const NEG_X: Self = Self::new(Fixed::NEG_ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
    /// The vector `(0, -1, 0, 0)`.
    pub const NEG_Y: Self = Self::new(Fixed::ZERO, Fixed::NEG_ONE, Fixed::ZERO, Fixed::ZERO);
    /// The vector `(0, 0, -1, 0)`.
    pub const NEG_Z: Self = Self::new(Fixed::ZERO, Fixed::ZERO, Fixed::NEG_ONE, Fixed::ZERO);
    /// The vector `(0, 0, 0, -1)`.
    pub const NEG_W: Self = Self::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::NEG_ONE);
    /// The vector `(-1, -1, -1, -1)`.
    pub const NEG_ONE: Self = Self::splat(Fixed::NEG_ONE);

    /// Creates a vector from four components.
    #[inline]
    pub const fn new(x: Fixed, y: Fixed, z: Fixed, w: Fixed) -> Self {
        Self { x, y, z, w }
    }

    /// Creates a vector with all components equal to `value`.
    #[inline]
    pub const fn splat(value: Fixed) -> Self {
        Self {
            x: value,
            y: value,
            z: value,
            w: value,
        }
    }

    /// Creates a vector from an array of components.
    #[inline]
    pub const fn from_array(array: [Fixed; 4]) -> Self {
        Self::new(array[0], array[1], array[2], array[3])
    }

    /// Returns the array of vector components.
    #[inline]
    pub const fn to_array(self) -> [Fixed; 4] {
        [self.x, self.y, self.z, self.w]
    }

    /// Returns a reference to the array of vector components.
    #[inline]
    pub fn as_array(&self) -> &[Fixed] {
        // SAFETY: `FixedVec4` has a `repr(C)` representation and consists of four
        // consecutive `Fixed` fields, so its layout matches the layout of the
        // `[Fixed; 4]` array.
        unsafe { &*(self as *const FixedVec4 as *const [Fixed; 4]) }
    }

    /// Returns a mutable reference to the array of vector components.
    #[inline]
    pub fn as_mut_array(&mut self) -> &mut [Fixed] {
        // SAFETY: `FixedVec4` has a `repr(C)` representation and consists of four
        // consecutive `Fixed` fields, so its layout matches the layout of the
        // `[Fixed; 4]` array.
        unsafe { &mut *(self as *mut FixedVec4 as *mut [Fixed; 4]) }
    }

    /// Creates a four-dimensional vector from a three-dimensional one, adding
    /// the fourth component.
    #[inline]
    pub const fn from_vec3(vector: FixedVec3, w: Fixed) -> Self {
        Self::new(vector.x, vector.y, vector.z, w)
    }

    /// Drops the fourth component of the vector.
    #[inline]
    pub const fn truncate(self) -> FixedVec3 {
        FixedVec3::new(self.x, self.y, self.z)
    }

    /// Returns the dot product of the vector and `rhs`.
    #[inline]
    pub fn dot(self, rhs: Self) -> Fixed {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }

    /// Returns the length of the vector.
    #[inline]
    pub fn length(self) -> Fixed {
        sqrt_or_zero(self.length_squared())
    }

    /// Returns the squared length of the vector.
    #[inline]
    pub fn length_squared(self) -> Fixed {
        self.dot(self)
    }

    /// Returns the reciprocal of the vector length.
    #[inline]
    pub fn length_recip(self) -> Fixed {
        recip_or_zero(self.length())
    }

    /// Returns the distance between two points.
    #[inline]
    pub fn distance(self, rhs: Self) -> Fixed {
        (self - rhs).length()
    }

    /// Returns the squared distance between two points.
    #[inline]
    pub fn distance_squared(self, rhs: Self) -> Fixed {
        (self - rhs).length_squared()
    }

    /// Returns a vector of unit length with the same direction as `self`.
    ///
    /// The zero vector stays zero.
    #[inline]
    pub fn normalize(self) -> Self {
        self.normalize_or(Self::ZERO)
    }

    /// Returns the normalized vector or [`None`] if the length is zero.
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let length = self.length();
        if length.is_zero() {
            None
        } else {
            Some(self * (Fixed::ONE / length))
        }
    }

    /// Returns the normalized vector or the zero vector.
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        self.try_normalize().unwrap_or(Self::ZERO)
    }

    /// Returns the normalized vector or `fallback` if the length is zero.
    #[inline]
    pub fn normalize_or(self, fallback: Self) -> Self {
        self.try_normalize().unwrap_or(fallback)
    }

    /// Returns `true` if the vector has unit length.
    #[inline]
    pub fn is_normalized(self) -> bool {
        approx_eq(self.length(), Fixed::ONE, EPSILON)
    }

    /// Returns `true` if all components are finite.
    ///
    /// The [`Fixed`] type has no representation for infinity or `NaN`, so the
    /// result is always `true`.
    #[inline]
    pub fn is_finite(self) -> bool {
        true
    }

    /// Returns `true` if at least one component is `NaN`.
    ///
    /// The [`Fixed`] type has no representation for `NaN`, so the result is
    /// always `false`.
    #[inline]
    pub fn is_nan(self) -> bool {
        false
    }

    /// Returns the component-wise minimum of two vectors.
    #[inline]
    pub fn min(self, rhs: Self) -> Self {
        Self::new(
            self.x.min(rhs.x),
            self.y.min(rhs.y),
            self.z.min(rhs.z),
            self.w.min(rhs.w),
        )
    }

    /// Returns the component-wise maximum of two vectors.
    #[inline]
    pub fn max(self, rhs: Self) -> Self {
        Self::new(
            self.x.max(rhs.x),
            self.y.max(rhs.y),
            self.z.max(rhs.z),
            self.w.max(rhs.w),
        )
    }

    /// Clamps the component-wise values of the vector to the given range.
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// Clamps the length of the vector to the given range.
    #[inline]
    pub fn clamp_length(self, min: Fixed, max: Fixed) -> Self {
        let length = self.length();
        if length < min {
            self * (min / length)
        } else if length > max {
            self * (max / length)
        } else {
            self
        }
    }

    /// Returns the smallest of the vector components.
    #[inline]
    pub fn min_element(self) -> Fixed {
        self.x.min(self.y).min(self.z).min(self.w)
    }

    /// Returns the largest of the vector components.
    #[inline]
    pub fn max_element(self) -> Fixed {
        self.x.max(self.y).max(self.z).max(self.w)
    }

    /// Returns a vector whose components are taken from `self` if the condition
    /// holds and from `other` otherwise.
    #[inline]
    pub fn select(self, other: Self, condition: bool) -> Self {
        if condition { self } else { other }
    }

    /// Returns the component-wise comparison `self == rhs`.
    ///
    /// A result component equals the matching component of `self` if the
    /// comparison holds and is zero otherwise.
    #[inline]
    pub fn cmpeq(self, rhs: Self) -> Self {
        Self::new(
            if self.x == rhs.x { self.x } else { Fixed::ZERO },
            if self.y == rhs.y { self.y } else { Fixed::ZERO },
            if self.z == rhs.z { self.z } else { Fixed::ZERO },
            if self.w == rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self != rhs`.
    #[inline]
    pub fn cmpne(self, rhs: Self) -> Self {
        Self::new(
            if self.x != rhs.x { self.x } else { Fixed::ZERO },
            if self.y != rhs.y { self.y } else { Fixed::ZERO },
            if self.z != rhs.z { self.z } else { Fixed::ZERO },
            if self.w != rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self >= rhs`.
    #[inline]
    pub fn cmpge(self, rhs: Self) -> Self {
        Self::new(
            if self.x >= rhs.x { self.x } else { Fixed::ZERO },
            if self.y >= rhs.y { self.y } else { Fixed::ZERO },
            if self.z >= rhs.z { self.z } else { Fixed::ZERO },
            if self.w >= rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self > rhs`.
    #[inline]
    pub fn cmpgt(self, rhs: Self) -> Self {
        Self::new(
            if self.x > rhs.x { self.x } else { Fixed::ZERO },
            if self.y > rhs.y { self.y } else { Fixed::ZERO },
            if self.z > rhs.z { self.z } else { Fixed::ZERO },
            if self.w > rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self <= rhs`.
    #[inline]
    pub fn cmple(self, rhs: Self) -> Self {
        Self::new(
            if self.x <= rhs.x { self.x } else { Fixed::ZERO },
            if self.y <= rhs.y { self.y } else { Fixed::ZERO },
            if self.z <= rhs.z { self.z } else { Fixed::ZERO },
            if self.w <= rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self < rhs`.
    #[inline]
    pub fn cmplt(self, rhs: Self) -> Self {
        Self::new(
            if self.x < rhs.x { self.x } else { Fixed::ZERO },
            if self.y < rhs.y { self.y } else { Fixed::ZERO },
            if self.z < rhs.z { self.z } else { Fixed::ZERO },
            if self.w < rhs.w { self.w } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise absolute values.
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs())
    }

    /// Returns the component-wise signs of the values.
    #[inline]
    pub fn signum(self) -> Self {
        Self::new(
            self.x.signum(),
            self.y.signum(),
            self.z.signum(),
            self.w.signum(),
        )
    }

    /// Returns the component-wise values rounded down.
    #[inline]
    pub fn floor(self) -> Self {
        Self::new(
            self.x.floor(),
            self.y.floor(),
            self.z.floor(),
            self.w.floor(),
        )
    }

    /// Returns the component-wise values rounded up.
    #[inline]
    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil(), self.z.ceil(), self.w.ceil())
    }

    /// Returns the component-wise values rounded to the nearest integer.
    #[inline]
    pub fn round(self) -> Self {
        Self::new(
            self.x.round(),
            self.y.round(),
            self.z.round(),
            self.w.round(),
        )
    }

    /// Returns the component-wise values truncated towards zero.
    #[inline]
    pub fn trunc(self) -> Self {
        Self::new(
            self.x.trunc(),
            self.y.trunc(),
            self.z.trunc(),
            self.w.trunc(),
        )
    }

    /// Returns the component-wise fractional parts of the values.
    #[inline]
    pub fn fract(self) -> Self {
        Self::new(
            self.x.fract(),
            self.y.fract(),
            self.z.fract(),
            self.w.fract(),
        )
    }

    /// Returns the component-wise reciprocal values.
    #[inline]
    pub fn recip(self) -> Self {
        Self::new(
            recip_or_zero(self.x),
            recip_or_zero(self.y),
            recip_or_zero(self.z),
            recip_or_zero(self.w),
        )
    }

    /// Returns the component-wise exponentiation.
    #[inline]
    pub fn powf(self, rhs: Self) -> Self {
        Self::new(
            self.x.powf(rhs.x).unwrap_or(Fixed::ZERO),
            self.y.powf(rhs.y).unwrap_or(Fixed::ZERO),
            self.z.powf(rhs.z).unwrap_or(Fixed::ZERO),
            self.w.powf(rhs.w).unwrap_or(Fixed::ZERO),
        )
    }

    /// Returns the component-wise exponential.
    #[inline]
    pub fn exp(self) -> Self {
        Self::new(
            self.x.exp().unwrap_or(Fixed::ZERO),
            self.y.exp().unwrap_or(Fixed::ZERO),
            self.z.exp().unwrap_or(Fixed::ZERO),
            self.w.exp().unwrap_or(Fixed::ZERO),
        )
    }

    /// Returns the component-wise integer exponentiation.
    #[inline]
    pub fn powi(self, rhs: i32) -> Self {
        Self::new(
            self.x.powi(rhs).unwrap_or(Fixed::ZERO),
            self.y.powi(rhs).unwrap_or(Fixed::ZERO),
            self.z.powi(rhs).unwrap_or(Fixed::ZERO),
            self.w.powi(rhs).unwrap_or(Fixed::ZERO),
        )
    }

    /// Returns the result of the expression `self * rhs + addend`.
    #[inline]
    pub fn mul_add(self, rhs: Self, addend: Self) -> Self {
        self * rhs + addend
    }

    /// Returns the component-wise Euclidean quotient.
    #[inline]
    pub fn div_euclid(self, rhs: Self) -> Self {
        Self::new(
            div_euclid(self.x, rhs.x),
            div_euclid(self.y, rhs.y),
            div_euclid(self.z, rhs.z),
            div_euclid(self.w, rhs.w),
        )
    }

    /// Returns the component-wise Euclidean remainder.
    #[inline]
    pub fn rem_euclid(self, rhs: Self) -> Self {
        Self::new(
            rem_euclid(self.x, rhs.x),
            rem_euclid(self.y, rhs.y),
            rem_euclid(self.z, rhs.z),
            rem_euclid(self.w, rhs.w),
        )
    }

    /// Performs a linear interpolation between `self` and `rhs`.
    #[inline]
    pub fn lerp(self, rhs: Self, factor: Fixed) -> Self {
        self * (Fixed::ONE - factor) + rhs * factor
    }

    /// Moves the vector towards `target` by at most `max_distance`.
    #[inline]
    pub fn move_towards(self, target: Self, max_distance: Fixed) -> Self {
        let delta = target - self;
        let length = delta.length();
        if length <= max_distance || length.is_zero() {
            target
        } else {
            self + delta * (max_distance / length)
        }
    }

    /// Returns `true` if at least one component differs from zero.
    #[inline]
    pub fn any(self) -> bool {
        self.x != Fixed::ZERO
            || self.y != Fixed::ZERO
            || self.z != Fixed::ZERO
            || self.w != Fixed::ZERO
    }

    /// Returns `true` if all components differ from zero.
    #[inline]
    pub fn all(self) -> bool {
        self.x != Fixed::ZERO
            && self.y != Fixed::ZERO
            && self.z != Fixed::ZERO
            && self.w != Fixed::ZERO
    }

    /// Returns `true` if the components differ by at most `max_abs_diff`.
    #[inline]
    pub fn abs_diff_eq(self, rhs: Self, max_abs_diff: Fixed) -> bool {
        approx_eq(self.x, rhs.x, max_abs_diff)
            && approx_eq(self.y, rhs.y, max_abs_diff)
            && approx_eq(self.z, rhs.z, max_abs_diff)
            && approx_eq(self.w, rhs.w, max_abs_diff)
    }

    /// Returns the total ordering of the vectors.
    #[inline]
    pub fn total_cmp(&self, rhs: &Self) -> Ordering {
        self.x
            .cmp(&rhs.x)
            .then_with(|| self.y.cmp(&rhs.y))
            .then_with(|| self.z.cmp(&rhs.z))
            .then_with(|| self.w.cmp(&rhs.w))
    }
}

impl FixedVec4 {
    /// Returns the components of the vector as an array of `f64`.
    ///
    /// The conversion is exact for the values that fit into the mantissa of
    /// `f64`, the rest is rounded to the nearest representable value.
    #[inline]
    pub fn to_array_f64(self) -> [f64; 4] {
        [
            self.x.to_f64(),
            self.y.to_f64(),
            self.z.to_f64(),
            self.w.to_f64(),
        ]
    }

    /// Returns the `x` component of the vector as an `f64`.
    #[inline]
    pub fn x_f64(self) -> f64 {
        self.x.to_f64()
    }

    /// Returns the `y` component of the vector as an `f64`.
    #[inline]
    pub fn y_f64(self) -> f64 {
        self.y.to_f64()
    }

    /// Returns the `z` component of the vector as an `f64`.
    #[inline]
    pub fn z_f64(self) -> f64 {
        self.z.to_f64()
    }

    /// Returns the `w` component of the vector as an `f64`.
    #[inline]
    pub fn w_f64(self) -> f64 {
        self.w.to_f64()
    }

    /// Returns the dot product of the vector and `rhs` as an `f64`.
    ///
    /// The product is computed in the fixed-point arithmetic and then
    /// converted, so the result matches `dot(rhs).to_f64()`.
    #[inline]
    pub fn dot_f64(self, rhs: Self) -> f64 {
        self.dot(rhs).to_f64()
    }

    /// Returns the length of the vector as an `f64`.
    ///
    /// The length is computed in the fixed-point arithmetic and then
    /// converted, so the result matches `length().to_f64()`.
    #[inline]
    pub fn length_f64(self) -> f64 {
        self.length().to_f64()
    }

    /// Returns the squared length of the vector as an `f64`.
    ///
    /// The squared length is computed in the fixed-point arithmetic and then
    /// converted, so the result matches `length_squared().to_f64()`.
    #[inline]
    pub fn length_squared_f64(self) -> f64 {
        self.length_squared().to_f64()
    }

    /// Returns the distance between the vector and `rhs` as an `f64`.
    ///
    /// The distance is computed in the fixed-point arithmetic and then
    /// converted, so the result matches `distance(rhs).to_f64()`.
    #[inline]
    pub fn distance_f64(self, rhs: Self) -> f64 {
        self.distance(rhs).to_f64()
    }

    /// Returns the squared distance between the vector and `rhs` as an `f64`.
    ///
    /// The squared distance is computed in the fixed-point arithmetic and
    /// then converted, so the result matches `distance_squared(rhs).to_f64()`.
    #[inline]
    pub fn distance_squared_f64(self, rhs: Self) -> f64 {
        self.distance_squared(rhs).to_f64()
    }
}

/// Returns the Euclidean quotient of two numbers.
///
/// The result is such that the remainder is non-negative and smaller than the
/// absolute value of the divisor.
fn div_euclid(lhs: Fixed, rhs: Fixed) -> Fixed {
    if rhs.is_zero() {
        return Fixed::ZERO;
    }

    let quotient = div_or_zero(lhs, rhs);
    if rhs.is_positive() {
        quotient.floor()
    } else {
        quotient.ceil()
    }
}

/// Returns the Euclidean remainder of dividing two numbers.
fn rem_euclid(lhs: Fixed, rhs: Fixed) -> Fixed {
    if rhs.is_zero() {
        return Fixed::ZERO;
    }

    let remainder = lhs % rhs;
    if remainder.is_negative() {
        if rhs.is_positive() {
            remainder + rhs
        } else {
            remainder - rhs
        }
    } else {
        remainder
    }
}

impl core::fmt::Debug for FixedVec4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedVec4({}, {}, {}, {})",
            self.x, self.y, self.z, self.w
        )
    }
}

impl core::fmt::Display for FixedVec4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {}, {}, {})",
            self.x, self.y, self.z, self.w
        )
    }
}

impl Add for FixedVec4 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}

impl AddAssign for FixedVec4 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedVec4 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl SubAssign for FixedVec4 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedVec4 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.x * rhs.x,
            self.y * rhs.y,
            self.z * rhs.z,
            self.w * rhs.w,
        )
    }
}

impl MulAssign for FixedVec4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<Fixed> for FixedVec4 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs, self.w * rhs)
    }
}

impl MulAssign<Fixed> for FixedVec4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div for FixedVec4 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self {
        Self::new(
            self.x / rhs.x,
            self.y / rhs.y,
            self.z / rhs.z,
            self.w / rhs.w,
        )
    }
}

impl DivAssign for FixedVec4 {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Div<Fixed> for FixedVec4 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs, self.w / rhs)
    }
}

impl DivAssign<Fixed> for FixedVec4 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}

impl Rem for FixedVec4 {
    type Output = Self;

    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Self::new(
            self.x % rhs.x,
            self.y % rhs.y,
            self.z % rhs.z,
            self.w % rhs.w,
        )
    }
}

impl RemAssign for FixedVec4 {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

impl Rem<Fixed> for FixedVec4 {
    type Output = Self;

    #[inline]
    fn rem(self, rhs: Fixed) -> Self {
        Self::new(self.x % rhs, self.y % rhs, self.z % rhs, self.w % rhs)
    }
}

impl RemAssign<Fixed> for FixedVec4 {
    #[inline]
    fn rem_assign(&mut self, rhs: Fixed) {
        *self = *self % rhs;
    }
}

impl Neg for FixedVec4 {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl Index<usize> for FixedVec4 {
    type Output = Fixed;

    #[inline]
    fn index(&self, index: usize) -> &Fixed {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            _ => panic!("index out of bounds for a four component vector"),
        }
    }
}

impl IndexMut<usize> for FixedVec4 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Fixed {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            _ => panic!("index out of bounds for a four component vector"),
        }
    }
}

impl core::iter::Sum for FixedVec4 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |accumulator, value| accumulator + value)
    }
}

impl core::iter::Product for FixedVec4 {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ONE, |accumulator, value| accumulator * value)
    }
}

impl From<[Fixed; 4]> for FixedVec4 {
    #[inline]
    fn from(array: [Fixed; 4]) -> Self {
        Self::from_array(array)
    }
}

impl From<FixedVec4> for [Fixed; 4] {
    #[inline]
    fn from(vector: FixedVec4) -> Self {
        vector.to_array()
    }
}

impl From<(Fixed, Fixed, Fixed, Fixed)> for FixedVec4 {
    #[inline]
    fn from((x, y, z, w): (Fixed, Fixed, Fixed, Fixed)) -> Self {
        Self::new(x, y, z, w)
    }
}

impl From<FixedVec4> for (Fixed, Fixed, Fixed, Fixed) {
    #[inline]
    fn from(vector: FixedVec4) -> Self {
        (vector.x, vector.y, vector.z, vector.w)
    }
}

impl From<Fixed> for FixedVec4 {
    #[inline]
    fn from(value: Fixed) -> Self {
        Self::splat(value)
    }
}

impl From<FixedVec3> for FixedVec4 {
    #[inline]
    fn from(vector: FixedVec3) -> Self {
        Self::new(vector.x, vector.y, vector.z, Fixed::ZERO)
    }
}

impl IntoIterator for FixedVec4 {
    type Item = Fixed;
    type IntoIter = core::array::IntoIter<Fixed, 4>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.to_array().into_iter()
    }
}

impl<'a> IntoIterator for &'a FixedVec4 {
    type Item = &'a Fixed;
    type IntoIter = core::slice::Iter<'a, Fixed>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_array().iter()
    }
}
