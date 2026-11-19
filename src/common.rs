//! Helper functions shared by all the types of the library.
//!
//! The module is private: its contents are used inside the crate only.

use fixed96q32::Fixed;

/// The tolerance used by the normalization checks and by the value comparisons.
///
/// It corresponds to roughly `1e-4`.
pub(crate) const EPSILON: Fixed = Fixed::from_raw(429_497);

/// Returns the square root of the value.
///
/// A negative value gives zero, because the `Fixed` type has no representation
/// of the infinity or of `NaN`.
pub(crate) fn sqrt_or_zero(value: Fixed) -> Fixed {
    value.sqrt().unwrap_or(Fixed::ZERO)
}

/// Returns the reciprocal of the value.
///
/// Zero gives zero.
pub(crate) fn recip_or_zero(value: Fixed) -> Fixed {
    value.recip().unwrap_or(Fixed::ZERO)
}

/// Returns the quotient of the two values.
///
/// A division by zero gives zero.
pub(crate) fn div_or_zero(lhs: Fixed, rhs: Fixed) -> Fixed {
    match lhs.checked_div(rhs) {
        Some(value) => value,
        None => Fixed::ZERO,
    }
}

/// Returns the sine and the cosine of the angle.
///
/// If the computation is impossible, the pair `(0, 1)` is returned.
pub(crate) fn sin_cos_or_zero(angle: Fixed) -> (Fixed, Fixed) {
    angle.sin_cos().unwrap_or((Fixed::ZERO, Fixed::ONE))
}

/// Returns `true` if the values differ by no more than `epsilon`.
pub(crate) fn approx_eq(lhs: Fixed, rhs: Fixed, epsilon: Fixed) -> bool {
    (lhs - rhs).abs() <= epsilon
}
