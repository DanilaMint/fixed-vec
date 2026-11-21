//! Tests for the two-dimensional vector.

use fixed_vec::FixedVec2;
use fixed96q32::Fixed;

/// Creates a vector from two integers.
fn vector(x: i64, y: i64) -> FixedVec2 {
    FixedVec2::new(Fixed::from_int(x), Fixed::from_int(y))
}

/// Creates a vector from an integer and a fractional part.
fn fractional(integer: i64, fraction: u32) -> FixedVec2 {
    FixedVec2::new(
        Fixed::from_parts(integer, fraction),
        Fixed::from_parts(integer, fraction),
    )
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
    assert_eq!(FixedVec2::ZERO, vector(0, 0));
    assert_eq!(FixedVec2::ONE, vector(1, 1));
    assert_eq!(FixedVec2::X, vector(1, 0));
    assert_eq!(FixedVec2::Y, vector(0, 1));
    assert_eq!(FixedVec2::NEG_X, vector(-1, 0));
    assert_eq!(FixedVec2::NEG_Y, vector(0, -1));
    assert_eq!(FixedVec2::NEG_ONE, vector(-1, -1));
}

#[test]
fn the_constructor_and_the_conversions_agree() {
    let value = vector(1, 2);

    assert_eq!(FixedVec2::splat(Fixed::from_int(3)), vector(3, 3));
    assert_eq!(
        FixedVec2::from_array([Fixed::from_int(1), Fixed::from_int(2)]),
        value
    );
    assert_eq!(value.to_array(), [Fixed::from_int(1), Fixed::from_int(2)]);
    assert_eq!(value.as_array(), &[Fixed::from_int(1), Fixed::from_int(2)]);
    assert_eq!(
        FixedVec2::from((Fixed::from_int(1), Fixed::from_int(2))),
        value
    );
    assert_eq!(
        <(Fixed, Fixed)>::from(value),
        (Fixed::from_int(1), Fixed::from_int(2))
    );
    assert_eq!(FixedVec2::from(Fixed::from_int(5)), vector(5, 5));
}

#[test]
fn the_dot_product_is_computed() {
    assert_eq!(vector(1, 2).dot(vector(3, 4)), Fixed::from_int(11));
    assert_eq!(vector(0, 0).dot(vector(1, 1)), Fixed::ZERO);
}

#[test]
fn the_length_is_computed() {
    assert_eq!(vector(3, 4).length(), Fixed::from_int(5));
    assert_eq!(vector(3, 4).length_squared(), Fixed::from_int(25));
    assert_eq!(vector(0, 0).length(), Fixed::ZERO);
}

#[test]
fn the_distance_is_computed() {
    assert_eq!(vector(0, 0).distance(vector(3, 4)), Fixed::from_int(5));
    assert_eq!(
        vector(0, 0).distance_squared(vector(3, 4)),
        Fixed::from_int(25)
    );
}

#[test]
fn the_vector_is_normalized() {
    let normalized = vector(3, 4).normalize();

    assert!((normalized.length().to_f64() - 1.0).abs() < 1e-9);
    assert!(normalized.is_normalized());
    assert_eq!(FixedVec2::ZERO.normalize(), FixedVec2::ZERO);
    assert_eq!(FixedVec2::ZERO.try_normalize(), None);
    assert_eq!(vector(0, 4).normalize_or_zero(), FixedVec2::Y);
    assert_eq!(vector(0, 4).normalize_or(FixedVec2::X), FixedVec2::Y);
}

#[test]
fn the_components_are_compared() {
    let first = vector(1, 5);
    let second = vector(3, 2);

    assert_eq!(first.min(second), vector(1, 2));
    assert_eq!(first.max(second), vector(3, 5));
    assert_eq!(first.clamp(vector(2, 2), vector(4, 4)), vector(2, 4));
    assert_eq!(first.min_element(), Fixed::from_int(1));
    assert_eq!(first.max_element(), Fixed::from_int(5));
}

#[test]
fn the_length_is_clamped() {
    let value = vector(30, 40);

    assert_close(
        value
            .clamp_length(Fixed::from_int(45), Fixed::from_int(55))
            .length(),
        50.0,
        1e-6,
    );
    assert_close(
        value
            .clamp_length(Fixed::from_int(60), Fixed::from_int(70))
            .length(),
        60.0,
        1e-6,
    );
}

#[test]
fn the_components_are_rounded() {
    let value = fractional(-2, 1_073_741_824);

    assert_eq!(value.floor(), vector(-3, -3));
    assert_eq!(value.ceil(), vector(-2, -2));
    assert_eq!(value.round(), vector(-2, -2));
    assert_eq!(value.trunc(), vector(-2, -2));
    assert_eq!(
        value.fract(),
        FixedVec2::new(
            Fixed::from_raw(-1_073_741_824),
            Fixed::from_raw(-1_073_741_824)
        )
    );
    assert_eq!(vector(-3, 4).abs(), vector(3, 4));
    assert_eq!(vector(-3, 4).signum(), vector(-1, 1));
}

#[test]
fn the_arithmetic_functions_are_applied() {
    let value = vector(2, 4);

    assert_eq!(
        value.recip(),
        FixedVec2::new(Fixed::from_raw(1 << 31), Fixed::from_raw(1 << 30))
    );
    assert_close(value.powf(vector(2, 2)).x, 4.0, 1e-6);
    assert_close(value.powf(vector(2, 2)).y, 16.0, 1e-6);
    assert!((vector(1, 1).exp().x.to_f64() - std::f64::consts::E).abs() < 1e-6);
    assert_eq!(vector(2, 3).powi(2), vector(4, 9));
    assert_eq!(value.mul_add(vector(2, 2), vector(1, 1)), vector(5, 9));
}

#[test]
fn the_euclidean_division_is_computed() {
    assert_eq!(vector(7, -7).div_euclid(vector(3, 3)), vector(2, -3));
    assert_eq!(vector(7, -7).rem_euclid(vector(3, 3)), vector(1, 2));
    assert_eq!(vector(7, -7).div_euclid(vector(-3, -3)), vector(-2, 3));
    assert_eq!(vector(7, -7).rem_euclid(vector(-3, -3)), vector(1, 2));
}

#[test]
fn the_interpolation_is_performed() {
    let start = vector(0, 0);
    let end = vector(10, 20);

    assert_eq!(
        start.lerp(end, Fixed::from_parts(0, 2_147_483_648)),
        vector(5, 10)
    );
    assert_eq!(start.move_towards(end, Fixed::from_int(100)), end);
    assert_close(
        start.move_towards(end, Fixed::from_int(5)).length(),
        5.0,
        1e-6,
    );
}

#[test]
fn the_predicates_work() {
    assert!(!FixedVec2::ZERO.any());
    assert!(vector(1, 0).any());
    assert!(!vector(1, 0).all());
    assert!(vector(1, 2).all());
    assert!(FixedVec2::ZERO.is_finite());
    assert!(!FixedVec2::ZERO.is_nan());
    assert!(vector(1, 1).abs_diff_eq(vector(1, 1), Fixed::ZERO));
    assert!(!vector(1, 1).abs_diff_eq(vector(1, 2), Fixed::ZERO));
}

#[test]
fn the_select_and_the_ordering_work() {
    assert_eq!(vector(1, 1).select(vector(2, 2), true), vector(1, 1));
    assert_eq!(vector(1, 1).select(vector(2, 2), false), vector(2, 2));
    assert_eq!(
        vector(1, 1).total_cmp(&vector(2, 2)),
        core::cmp::Ordering::Less
    );
    assert_eq!(
        vector(1, 1).total_cmp(&vector(1, 1)),
        core::cmp::Ordering::Equal
    );
}

#[test]
fn the_component_wise_comparisons_work() {
    let first = vector(1, 5);
    let second = vector(3, 2);

    assert_eq!(
        first.cmpeq(second),
        FixedVec2::new(Fixed::ZERO, Fixed::ZERO)
    );
    assert_eq!(first.cmpne(second), first);
    assert_eq!(
        first.cmpge(second),
        FixedVec2::new(Fixed::ZERO, Fixed::from_int(5))
    );
    assert_eq!(
        first.cmpgt(second),
        FixedVec2::new(Fixed::ZERO, Fixed::from_int(5))
    );
    assert_eq!(
        first.cmple(second),
        FixedVec2::new(Fixed::from_int(1), Fixed::ZERO)
    );
    assert_eq!(
        first.cmplt(second),
        FixedVec2::new(Fixed::from_int(1), Fixed::ZERO)
    );
}

#[test]
fn the_operators_work() {
    let first = vector(2, 4);
    let second = vector(1, 2);

    assert_eq!(first + second, vector(3, 6));
    assert_eq!(first - second, vector(1, 2));
    assert_eq!(first * second, vector(2, 8));
    assert_eq!(first / second, vector(2, 2));
    assert_eq!(first % second, vector(0, 0));
    assert_eq!(-first, vector(-2, -4));
    assert_eq!(first * Fixed::from_int(3), vector(6, 12));
    assert_eq!(first / Fixed::from_int(2), vector(1, 2));
    assert_eq!(first % Fixed::from_int(3), vector(2, 1));

    let mut value = first;
    value += second;
    assert_eq!(value, vector(3, 6));
    value -= second;
    assert_eq!(value, first);
    value *= second;
    assert_eq!(value, vector(2, 8));
    value /= second;
    assert_eq!(value, first);
    value %= second;
    assert_eq!(value, vector(0, 0));
    value *= Fixed::from_int(2);
    assert_eq!(value, vector(0, 0));
    value /= Fixed::from_int(2);
    assert_eq!(value, vector(0, 0));
    value %= Fixed::from_int(2);
    assert_eq!(value, vector(0, 0));
}

#[test]
fn the_indexing_works() {
    let mut value = vector(1, 2);

    assert_eq!(value[0], Fixed::from_int(1));
    assert_eq!(value[1], Fixed::from_int(2));
    value[0] = Fixed::from_int(5);
    assert_eq!(value.x, Fixed::from_int(5));
}

#[test]
fn the_iteration_works() {
    let value = vector(1, 2);
    let collected: Vec<Fixed> = value.into_iter().collect();

    assert_eq!(collected, vec![Fixed::from_int(1), Fixed::from_int(2)]);

    let borrowed: Vec<&Fixed> = (&value).into_iter().collect();
    assert_eq!(borrowed.len(), 2);
}

#[test]
fn the_folds_work() {
    let values = [vector(1, 1), vector(2, 2)];

    assert_eq!(values.iter().copied().sum::<FixedVec2>(), vector(3, 3));
    assert_eq!(values.iter().copied().product::<FixedVec2>(), vector(2, 2));
}

#[test]
fn the_f64_accessors_return_the_scalar_values() {
    let value = vector(3, 4);

    assert_eq!(value.x_f64(), 3.0);
    assert_eq!(value.y_f64(), 4.0);
    assert_eq!(value.to_array_f64(), [3.0, 4.0]);
    assert_eq!(value.length_f64(), 5.0);
    assert_eq!(value.length_squared_f64(), 25.0);
    assert_eq!(value.dot_f64(vector(1, 2)), 11.0);
    assert_eq!(value.distance_f64(FixedVec2::ZERO), 5.0);
    assert_eq!(value.distance_squared_f64(FixedVec2::ZERO), 25.0);
}

#[test]
fn the_f64_accessors_match_the_fixed_point_ones() {
    let value = fractional(1, 1_073_741_824);
    let other = fractional(2, 2_147_483_648);

    assert_eq!(value.length_f64(), value.length().to_f64());
    assert_eq!(value.length_squared_f64(), value.length_squared().to_f64());
    assert_eq!(value.dot_f64(other), value.dot(other).to_f64());
    assert_eq!(value.distance_f64(other), value.distance(other).to_f64());
    assert_eq!(
        value.distance_squared_f64(other),
        value.distance_squared(other).to_f64()
    );
}
