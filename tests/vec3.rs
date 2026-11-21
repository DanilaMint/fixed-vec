//! Tests for the three-dimensional vector.

use fixed_vec::{FixedVec2, FixedVec3};
use fixed96q32::Fixed;

/// Creates a vector from three integers.
fn vector(x: i64, y: i64, z: i64) -> FixedVec3 {
    FixedVec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::from_int(z))
}

/// Checks that the value differs from the reference by no more than `epsilon`.
fn assert_close(value: Fixed, expected: f64, epsilon: f64) {
    assert!(
        (value.to_f64() - expected).abs() < epsilon,
        "expected {expected}, got {}",
        value.to_f64()
    );
}

#[test]
fn the_constants_have_the_expected_values() {
    assert_eq!(FixedVec3::ZERO, vector(0, 0, 0));
    assert_eq!(FixedVec3::ONE, vector(1, 1, 1));
    assert_eq!(FixedVec3::X, vector(1, 0, 0));
    assert_eq!(FixedVec3::Y, vector(0, 1, 0));
    assert_eq!(FixedVec3::Z, vector(0, 0, 1));
    assert_eq!(FixedVec3::NEG_X, vector(-1, 0, 0));
    assert_eq!(FixedVec3::NEG_Y, vector(0, -1, 0));
    assert_eq!(FixedVec3::NEG_Z, vector(0, 0, -1));
    assert_eq!(FixedVec3::NEG_ONE, vector(-1, -1, -1));
}

#[test]
fn the_constructor_and_the_conversions_agree() {
    let value = vector(1, 2, 3);

    assert_eq!(FixedVec3::splat(Fixed::from_int(3)), vector(3, 3, 3));
    assert_eq!(
        FixedVec3::from_array([Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)]),
        value
    );
    assert_eq!(
        value.to_array(),
        [Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)]
    );
    assert_eq!(value.as_array().len(), 3);
    assert_eq!(
        FixedVec3::from((Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3))),
        value
    );
    assert_eq!(FixedVec3::from(Fixed::from_int(5)), vector(5, 5, 5));
    assert_eq!(
        FixedVec3::from(FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2))),
        vector(1, 2, 0)
    );
    assert_eq!(
        FixedVec3::from_vec2(
            FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
            Fixed::from_int(3)
        ),
        value
    );
}

#[test]
fn the_dot_and_the_cross_products_are_computed() {
    assert_eq!(vector(1, 2, 3).dot(vector(4, 5, 6)), Fixed::from_int(32));
    assert_eq!(FixedVec3::X.cross(FixedVec3::Y), FixedVec3::Z);
    assert_eq!(FixedVec3::Y.cross(FixedVec3::X), FixedVec3::NEG_Z);
    assert_eq!(vector(1, 2, 3).cross(vector(1, 2, 3)), FixedVec3::ZERO);
}

#[test]
fn the_length_is_computed() {
    assert_eq!(vector(2, 3, 6).length(), Fixed::from_int(7));
    assert_eq!(vector(2, 3, 6).length_squared(), Fixed::from_int(49));
    assert_eq!(FixedVec3::ZERO.length(), Fixed::ZERO);
    assert_eq!(
        vector(0, 0, 4).distance(FixedVec3::ZERO),
        Fixed::from_int(4)
    );
    assert_eq!(
        vector(0, 0, 4).distance_squared(FixedVec3::ZERO),
        Fixed::from_int(16)
    );
}

#[test]
fn the_vector_is_normalized() {
    let normalized = vector(0, 3, 4).normalize();

    assert!((normalized.length().to_f64() - 1.0).abs() < 1e-9);
    assert!(normalized.is_normalized());
    assert_eq!(FixedVec3::ZERO.normalize(), FixedVec3::ZERO);
    assert_eq!(FixedVec3::ZERO.try_normalize(), None);
    assert_eq!(vector(0, 0, 4).normalize_or_zero(), FixedVec3::Z);
}

#[test]
fn the_components_are_compared() {
    let first = vector(1, 5, 3);
    let second = vector(3, 2, 3);

    assert_eq!(first.min(second), vector(1, 2, 3));
    assert_eq!(first.max(second), vector(3, 5, 3));
    assert_eq!(first.min_element(), Fixed::from_int(1));
    assert_eq!(first.max_element(), Fixed::from_int(5));
    assert_eq!(
        first.clamp(vector(2, 2, 2), vector(4, 4, 4)),
        vector(2, 4, 3)
    );
}

#[test]
fn the_components_are_rounded() {
    let value = FixedVec3::new(
        Fixed::from_parts(-2, 1_073_741_824),
        Fixed::from_parts(2, 1_073_741_824),
        Fixed::from_parts(0, 1),
    );

    assert_eq!(value.floor(), vector(-3, 2, 0));
    assert_eq!(value.ceil(), vector(-2, 3, 1));
    assert_eq!(value.trunc(), vector(-2, 2, 0));
    assert_eq!(vector(-3, 4, -5).abs(), vector(3, 4, 5));
    assert_eq!(vector(-3, 4, -5).signum(), vector(-1, 1, -1));
    assert_eq!(value.fract().x, Fixed::from_raw(-1_073_741_824));
}

#[test]
fn the_arithmetic_functions_are_applied() {
    let value = vector(2, 4, 8);

    assert_eq!(value.recip().x, Fixed::from_raw(1 << 31));
    assert_close(value.powf(vector(2, 2, 2)).x, 4.0, 1e-6);
    assert_close(value.powf(vector(2, 2, 2)).y, 16.0, 1e-6);
    assert_close(value.powf(vector(2, 2, 2)).z, 64.0, 1e-6);
    assert_eq!(value.powi(2), vector(4, 16, 64));
    assert_eq!(
        value.mul_add(vector(2, 2, 2), vector(1, 1, 1)),
        vector(5, 9, 17)
    );
}

#[test]
fn the_euclidean_division_is_computed() {
    assert_eq!(
        vector(7, -7, 7).div_euclid(vector(3, 3, 3)),
        vector(2, -3, 2)
    );
    assert_eq!(
        vector(7, -7, 7).rem_euclid(vector(3, 3, 3)),
        vector(1, 2, 1)
    );
}

#[test]
fn the_interpolation_is_performed() {
    let start = FixedVec3::ZERO;
    let end = vector(10, 20, 30);

    assert_eq!(
        start.lerp(end, Fixed::from_parts(0, 2_147_483_648)),
        vector(5, 10, 15)
    );
    assert_eq!(start.move_towards(end, Fixed::from_int(100)), end);
}

#[test]
fn the_predicates_work() {
    assert!(!FixedVec3::ZERO.any());
    assert!(vector(0, 0, 1).any());
    assert!(!vector(0, 0, 1).all());
    assert!(vector(1, 2, 3).all());
    assert!(FixedVec3::ZERO.is_finite());
    assert!(!FixedVec3::ZERO.is_nan());
    assert!(vector(1, 2, 3).abs_diff_eq(vector(1, 2, 3), Fixed::ZERO));
    assert_eq!(
        vector(1, 2, 3).total_cmp(&vector(1, 2, 4)),
        core::cmp::Ordering::Less
    );
}

#[test]
fn the_operators_work() {
    let first = vector(2, 4, 6);
    let second = vector(1, 2, 3);

    assert_eq!(first + second, vector(3, 6, 9));
    assert_eq!(first - second, vector(1, 2, 3));
    assert_eq!(first * second, vector(2, 8, 18));
    assert_eq!(first / second, vector(2, 2, 2));
    assert_eq!(first % second, vector(0, 0, 0));
    assert_eq!(-first, vector(-2, -4, -6));
    assert_eq!(first * Fixed::from_int(2), vector(4, 8, 12));
    assert_eq!(first / Fixed::from_int(2), vector(1, 2, 3));
    assert_eq!(first % Fixed::from_int(4), vector(2, 0, 2));

    let mut value = first;
    value += second;
    assert_eq!(value, vector(3, 6, 9));
    value -= second;
    assert_eq!(value, first);
    value *= second;
    assert_eq!(value, vector(2, 8, 18));
    value /= second;
    assert_eq!(value, first);
    value %= second;
    assert_eq!(value, vector(0, 0, 0));
}

#[test]
fn the_indexing_and_the_iteration_work() {
    let mut value = vector(1, 2, 3);

    assert_eq!(value[2], Fixed::from_int(3));
    value[2] = Fixed::from_int(5);
    assert_eq!(value.z, Fixed::from_int(5));

    let collected: Vec<Fixed> = value.into_iter().collect();
    assert_eq!(collected.len(), 3);
    assert_eq!((&value).into_iter().count(), 3);
}

#[test]
fn the_folds_work() {
    let values = [vector(1, 1, 1), vector(2, 2, 2)];

    assert_eq!(values.iter().copied().sum::<FixedVec3>(), vector(3, 3, 3));
    assert_eq!(
        values.iter().copied().product::<FixedVec3>(),
        vector(2, 2, 2)
    );
}

#[test]
fn the_f64_accessors_return_the_scalar_values() {
    let value = vector(2, 3, 6);

    assert_eq!(value.x_f64(), 2.0);
    assert_eq!(value.y_f64(), 3.0);
    assert_eq!(value.z_f64(), 6.0);
    assert_eq!(value.to_array_f64(), [2.0, 3.0, 6.0]);
    assert_eq!(value.length_f64(), 7.0);
    assert_eq!(value.length_squared_f64(), 49.0);
    assert_eq!(value.dot_f64(vector(1, 1, 1)), 11.0);
    assert_eq!(value.distance_f64(FixedVec3::ZERO), 7.0);
    assert_eq!(value.distance_squared_f64(FixedVec3::ZERO), 49.0);
}

#[test]
fn the_f64_accessors_match_the_fixed_point_ones() {
    let value = FixedVec3::new(
        Fixed::from_parts(1, 1_073_741_824),
        Fixed::from_parts(2, 2_147_483_648),
        Fixed::from_parts(3, 0),
    );
    let other = FixedVec3::new(Fixed::from_int(-1), Fixed::from_int(2), Fixed::from_int(-3));

    assert_eq!(value.length_f64(), value.length().to_f64());
    assert_eq!(value.length_squared_f64(), value.length_squared().to_f64());
    assert_eq!(value.dot_f64(other), value.dot(other).to_f64());
    assert_eq!(value.distance_f64(other), value.distance(other).to_f64());
    assert_eq!(
        value.distance_squared_f64(other),
        value.distance_squared(other).to_f64()
    );
}
