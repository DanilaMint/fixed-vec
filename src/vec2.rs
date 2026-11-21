//! A two-dimensional vector with fixed-point components.

use core::cmp::Ordering;
use core::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Rem, RemAssign, Sub,
    SubAssign,
};

use fixed96q32::Fixed;

use crate::common::{EPSILON, approx_eq, div_or_zero, recip_or_zero, sqrt_or_zero};

/// A two-component vector.
///
/// The API mirrors [`glam::Vec2`](https://docs.rs/glam/latest/glam/struct.Vec2.html),
/// but the components are represented by the fixed-point number [`Fixed`].
///
/// # Examples
///
/// ```
/// use fixed_vec::FixedVec2;
///
/// let vector = FixedVec2::new(1.0.try_into().unwrap(), 2.0.try_into().unwrap());
/// assert_eq!(vector.length_squared().to_f64(), 5.0);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(C)]
pub struct FixedVec2 {
    /// The first component of the vector.
    pub x: Fixed,
    /// The second component of the vector.
    pub y: Fixed,
}

impl FixedVec2 {
    /// The zero vector.
    pub const ZERO: Self = Self::splat(Fixed::ZERO);
    /// The vector with both components equal to one.
    pub const ONE: Self = Self::splat(Fixed::ONE);
    /// The unit vector along the `x` axis.
    pub const X: Self = Self::new(Fixed::ONE, Fixed::ZERO);
    /// The unit vector along the `y` axis.
    pub const Y: Self = Self::new(Fixed::ZERO, Fixed::ONE);
    /// The vector `(-1, 0)`.
    pub const NEG_X: Self = Self::new(Fixed::NEG_ONE, Fixed::ZERO);
    /// The vector `(0, -1)`.
    pub const NEG_Y: Self = Self::new(Fixed::ZERO, Fixed::NEG_ONE);
    /// The vector `(-1, -1)`.
    pub const NEG_ONE: Self = Self::splat(Fixed::NEG_ONE);

    /// Creates a vector from two components.
    #[inline]
    pub const fn new(x: Fixed, y: Fixed) -> Self {
        Self { x, y }
    }

    /// Creates a vector with all components equal to `value`.
    #[inline]
    pub const fn splat(value: Fixed) -> Self {
        Self { x: value, y: value }
    }

    /// Creates a vector from an array of components.
    #[inline]
    pub const fn from_array(array: [Fixed; 2]) -> Self {
        Self::new(array[0], array[1])
    }

    /// Returns the array of components of the vector.
    #[inline]
    pub const fn to_array(self) -> [Fixed; 2] {
        [self.x, self.y]
    }

    /// Returns a reference to the array of components of the vector.
    #[inline]
    pub fn as_array(&self) -> &[Fixed] {
        // SAFETY: `FixedVec2` has a `repr(C)` representation and consists of two
        // consecutive fields of type `Fixed`, so its layout matches the layout
        // of the `[Fixed; 2]` array.
        unsafe { &*(self as *const FixedVec2 as *const [Fixed; 2]) }
    }

    /// Returns a mutable reference to the array of components of the vector.
    #[inline]
    pub fn as_mut_array(&mut self) -> &mut [Fixed] {
        // SAFETY: `FixedVec2` has a `repr(C)` representation and consists of two
        // consecutive fields of type `Fixed`, so its layout matches the layout
        // of the `[Fixed; 2]` array.
        unsafe { &mut *(self as *mut FixedVec2 as *mut [Fixed; 2]) }
    }

    /// Returns the dot product of the vector and `rhs`.
    #[inline]
    pub fn dot(self, rhs: Self) -> Fixed {
        self.x * rhs.x + self.y * rhs.y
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

    /// Returns the reciprocal of the length of the vector.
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

    /// Returns a vector with the same direction as the original one but with
    /// unit length.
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
    /// The [`Fixed`] type has no infinity or `NaN` representation, so the
    /// result is always `true`.
    #[inline]
    pub fn is_finite(self) -> bool {
        true
    }

    /// Returns `true` if at least one component is `NaN`.
    ///
    /// The [`Fixed`] type has no `NaN` representation, so the result is always
    /// `false`.
    #[inline]
    pub fn is_nan(self) -> bool {
        false
    }

    /// Returns the component-wise minimum of two vectors.
    #[inline]
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y))
    }

    /// Returns the component-wise maximum of two vectors.
    #[inline]
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y))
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
        self.x.min(self.y)
    }

    /// Returns the largest of the vector components.
    #[inline]
    pub fn max_element(self) -> Fixed {
        self.x.max(self.y)
    }

    /// Returns a vector whose components are `self` if the condition holds and
    /// `other` otherwise.
    #[inline]
    pub fn select(self, other: Self, condition: bool) -> Self {
        if condition { self } else { other }
    }

    /// Returns the component-wise comparison `self == rhs`.
    ///
    /// A result component equals the corresponding `self` component if the
    /// comparison succeeds, and zero otherwise.
    #[inline]
    pub fn cmpeq(self, rhs: Self) -> Self {
        Self::new(
            if self.x == rhs.x { self.x } else { Fixed::ZERO },
            if self.y == rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self != rhs`.
    #[inline]
    pub fn cmpne(self, rhs: Self) -> Self {
        Self::new(
            if self.x != rhs.x { self.x } else { Fixed::ZERO },
            if self.y != rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self >= rhs`.
    #[inline]
    pub fn cmpge(self, rhs: Self) -> Self {
        Self::new(
            if self.x >= rhs.x { self.x } else { Fixed::ZERO },
            if self.y >= rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self > rhs`.
    #[inline]
    pub fn cmpgt(self, rhs: Self) -> Self {
        Self::new(
            if self.x > rhs.x { self.x } else { Fixed::ZERO },
            if self.y > rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self <= rhs`.
    #[inline]
    pub fn cmple(self, rhs: Self) -> Self {
        Self::new(
            if self.x <= rhs.x { self.x } else { Fixed::ZERO },
            if self.y <= rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise comparison `self < rhs`.
    #[inline]
    pub fn cmplt(self, rhs: Self) -> Self {
        Self::new(
            if self.x < rhs.x { self.x } else { Fixed::ZERO },
            if self.y < rhs.y { self.y } else { Fixed::ZERO },
        )
    }

    /// Returns the component-wise absolute values.
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    /// Returns the component-wise signs of the values.
    #[inline]
    pub fn signum(self) -> Self {
        Self::new(self.x.signum(), self.y.signum())
    }

    /// Returns the component-wise values rounded down.
    #[inline]
    pub fn floor(self) -> Self {
        Self::new(self.x.floor(), self.y.floor())
    }

    /// Returns the component-wise values rounded up.
    #[inline]
    pub fn ceil(self) -> Self {
        Self::new(self.x.ceil(), self.y.ceil())
    }

    /// Returns the component-wise values rounded to the nearest integer.
    #[inline]
    pub fn round(self) -> Self {
        Self::new(self.x.round(), self.y.round())
    }

    /// Returns the component-wise values truncated towards zero.
    #[inline]
    pub fn trunc(self) -> Self {
        Self::new(self.x.trunc(), self.y.trunc())
    }

    /// Returns the component-wise fractional parts of the values.
    #[inline]
    pub fn fract(self) -> Self {
        Self::new(self.x.fract(), self.y.fract())
    }

    /// Returns the component-wise reciprocal values.
    #[inline]
    pub fn recip(self) -> Self {
        Self::new(recip_or_zero(self.x), recip_or_zero(self.y))
    }

    /// Returns the component-wise exponentiation.
    #[inline]
    pub fn powf(self, rhs: Self) -> Self {
        Self::new(
            self.x.powf(rhs.x).unwrap_or(Fixed::ZERO),
            self.y.powf(rhs.y).unwrap_or(Fixed::ZERO),
        )
    }

    /// Returns the component-wise exponential.
    #[inline]
    pub fn exp(self) -> Self {
        Self::new(
            self.x.exp().unwrap_or(Fixed::ZERO),
            self.y.exp().unwrap_or(Fixed::ZERO),
        )
    }

    /// Returns the component-wise exponentiation to an integer power.
    #[inline]
    pub fn powi(self, rhs: i32) -> Self {
        Self::new(
            self.x.powi(rhs).unwrap_or(Fixed::ZERO),
            self.y.powi(rhs).unwrap_or(Fixed::ZERO),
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
        Self::new(div_euclid(self.x, rhs.x), div_euclid(self.y, rhs.y))
    }

    /// Returns the component-wise Euclidean remainder.
    #[inline]
    pub fn rem_euclid(self, rhs: Self) -> Self {
        Self::new(rem_euclid(self.x, rhs.x), rem_euclid(self.y, rhs.y))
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

    /// Returns `true` if at least one component is non-zero.
    #[inline]
    pub fn any(self) -> bool {
        self.x != Fixed::ZERO || self.y != Fixed::ZERO
    }

    /// Returns `true` if all components are non-zero.
    #[inline]
    pub fn all(self) -> bool {
        self.x != Fixed::ZERO && self.y != Fixed::ZERO
    }

    /// Returns `true` if the components differ by no more than `max_abs_diff`.
    #[inline]
    pub fn abs_diff_eq(self, rhs: Self, max_abs_diff: Fixed) -> bool {
        approx_eq(self.x, rhs.x, max_abs_diff) && approx_eq(self.y, rhs.y, max_abs_diff)
    }

    /// Returns the total ordering of the vectors.
    #[inline]
    pub fn total_cmp(&self, rhs: &Self) -> Ordering {
        self.x.cmp(&rhs.x).then_with(|| self.y.cmp(&rhs.y))
    }
}

impl FixedVec2 {
    /// Returns the components of the vector as an array of `f64`.
    ///
    /// The conversion is exact for the values that fit into the mantissa of
    /// `f64`, the rest is rounded to the nearest representable value.
    #[inline]
    pub fn to_array_f64(self) -> [f64; 2] {
        [self.x.to_f64(), self.y.to_f64()]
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
/// The result is such that the remainder of the division is non-negative and
/// less than the magnitude of the divisor.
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

/// Returns the Euclidean remainder of the division of two numbers.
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

impl core::fmt::Debug for FixedVec2 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "FixedVec2({}, {})", self.x, self.y)
    }
}

impl core::fmt::Display for FixedVec2 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

impl Add for FixedVec2 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for FixedVec2 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedVec2 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for FixedVec2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedVec2 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::new(self.x * rhs.x, self.y * rhs.y)
    }
}

impl MulAssign for FixedVec2 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<Fixed> for FixedVec2 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl MulAssign<Fixed> for FixedVec2 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div for FixedVec2 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self {
        Self::new(self.x / rhs.x, self.y / rhs.y)
    }
}

impl DivAssign for FixedVec2 {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl Div<Fixed> for FixedVec2 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl DivAssign<Fixed> for FixedVec2 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}

impl Rem for FixedVec2 {
    type Output = Self;

    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Self::new(self.x % rhs.x, self.y % rhs.y)
    }
}

impl RemAssign for FixedVec2 {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

impl Rem<Fixed> for FixedVec2 {
    type Output = Self;

    #[inline]
    fn rem(self, rhs: Fixed) -> Self {
        Self::new(self.x % rhs, self.y % rhs)
    }
}

impl RemAssign<Fixed> for FixedVec2 {
    #[inline]
    fn rem_assign(&mut self, rhs: Fixed) {
        *self = *self % rhs;
    }
}

impl Neg for FixedVec2 {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Index<usize> for FixedVec2 {
    type Output = Fixed;

    #[inline]
    fn index(&self, index: usize) -> &Fixed {
        match index {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("index out of bounds for a two component vector"),
        }
    }
}

impl IndexMut<usize> for FixedVec2 {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Fixed {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => panic!("index out of bounds for a two component vector"),
        }
    }
}

impl core::iter::Sum for FixedVec2 {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |accumulator, value| accumulator + value)
    }
}

impl core::iter::Product for FixedVec2 {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ONE, |accumulator, value| accumulator * value)
    }
}

impl From<[Fixed; 2]> for FixedVec2 {
    #[inline]
    fn from(array: [Fixed; 2]) -> Self {
        Self::from_array(array)
    }
}

impl From<FixedVec2> for [Fixed; 2] {
    #[inline]
    fn from(vector: FixedVec2) -> Self {
        vector.to_array()
    }
}

impl From<(Fixed, Fixed)> for FixedVec2 {
    #[inline]
    fn from((x, y): (Fixed, Fixed)) -> Self {
        Self::new(x, y)
    }
}

impl From<FixedVec2> for (Fixed, Fixed) {
    #[inline]
    fn from(vector: FixedVec2) -> Self {
        (vector.x, vector.y)
    }
}

impl From<Fixed> for FixedVec2 {
    #[inline]
    fn from(value: Fixed) -> Self {
        Self::splat(value)
    }
}

impl IntoIterator for FixedVec2 {
    type Item = Fixed;
    type IntoIter = core::array::IntoIter<Fixed, 2>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.to_array().into_iter()
    }
}

impl<'a> IntoIterator for &'a FixedVec2 {
    type Item = &'a Fixed;
    type IntoIter = core::slice::Iter<'a, Fixed>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_array().iter()
    }
}
