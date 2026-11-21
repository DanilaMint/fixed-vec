//! Integration tests for [`FixedVec4`].

use fixed_vec::{Fixed, FixedVec3, FixedVec4};

/// Half: the fractional part of `1/2` in units of `2**-32`.
const HALF: u32 = 1 << 31;
/// Quarter: the fractional part of `1/4` in units of `2**-32`.
const QUARTER: u32 = 1 << 30;

/// Returns `0.5`.
fn half() -> Fixed {
    Fixed::from_parts(0, HALF)
}

/// Returns `1.5`.
fn one_and_half() -> Fixed {
    Fixed::from_parts(1, HALF)
}

/// Returns `2.25`.
fn two_and_quarters() -> Fixed {
    Fixed::from_parts(2, QUARTER)
}

/// Returns the vector `(x, y, z, w)`.
fn vector(x: i64, y: i64, z: i64, w: i64) -> FixedVec4 {
    FixedVec4::new(
        Fixed::from_int(x),
        Fixed::from_int(y),
        Fixed::from_int(z),
        Fixed::from_int(w),
    )
}

/// Compares two four-dimensional vectors.
///
/// The components are compared as arrays because the [`FixedVec4`] type has no
/// `Debug` implementation.
#[track_caller]
fn assert_vec_eq(lhs: FixedVec4, rhs: FixedVec4) {
    assert_eq!(lhs.to_array(), rhs.to_array());
}

/// Compares two three-dimensional vectors.
#[track_caller]
fn assert_vec3_eq(lhs: FixedVec3, rhs: FixedVec3) {
    assert_eq!(lhs.to_array(), rhs.to_array());
}

/// Checks that two values are equal within a tolerance of `1e-6`.
#[track_caller]
fn assert_close(lhs: f64, rhs: f64) {
    let difference = (lhs - rhs).abs();
    assert!(
        difference < 1e-6,
        "expected {rhs}, got {lhs} (difference {difference})"
    );
}

#[test]
fn constants_have_expected_values() {
    assert_vec_eq(FixedVec4::ZERO, vector(0, 0, 0, 0));
    assert_vec_eq(FixedVec4::ONE, vector(1, 1, 1, 1));
    assert_vec_eq(FixedVec4::X, vector(1, 0, 0, 0));
    assert_vec_eq(FixedVec4::Y, vector(0, 1, 0, 0));
    assert_vec_eq(FixedVec4::Z, vector(0, 0, 1, 0));
    assert_vec_eq(FixedVec4::W, vector(0, 0, 0, 1));
    assert_vec_eq(FixedVec4::NEG_X, vector(-1, 0, 0, 0));
    assert_vec_eq(FixedVec4::NEG_Y, vector(0, -1, 0, 0));
    assert_vec_eq(FixedVec4::NEG_Z, vector(0, 0, -1, 0));
    assert_vec_eq(FixedVec4::NEG_W, vector(0, 0, 0, -1));
    assert_vec_eq(FixedVec4::NEG_ONE, vector(-1, -1, -1, -1));
}

#[test]
fn constructors_build_expected_vectors() {
    let value = vector(1, 2, 3, 4);

    assert_eq!(value.x, Fixed::from_int(1));
    assert_eq!(value.y, Fixed::from_int(2));
    assert_eq!(value.z, Fixed::from_int(3));
    assert_eq!(value.w, Fixed::from_int(4));

    assert_eq!(
        value.to_array(),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ]
    );
    assert_vec_eq(FixedVec4::from_array(value.to_array()), value);

    assert_eq!(
        FixedVec4::splat(Fixed::from_int(3)).to_array(),
        [Fixed::from_int(3); 4]
    );
}

#[test]
fn as_array_and_as_mut_array_access_components() {
    let mut value = vector(1, 2, 3, 4);

    assert_eq!(value.as_array().len(), 4);
    assert_eq!(value.as_array()[2], Fixed::from_int(3));

    value.as_mut_array()[3] = Fixed::from_int(40);
    assert_eq!(value.w, Fixed::from_int(40));
}

#[test]
fn dot_multiplies_components() {
    assert_eq!(
        vector(1, 2, 3, 4).dot(vector(5, 6, 7, 8)),
        Fixed::from_int(70)
    );
    assert_eq!(FixedVec4::ZERO.dot(FixedVec4::ONE), Fixed::ZERO);
}

#[test]
fn length_and_length_squared_are_exact_for_simple_values() {
    assert_eq!(vector(1, 2, 3, 4).length_squared(), Fixed::from_int(30));
    assert_eq!(vector(3, 4, 0, 0).length_squared(), Fixed::from_int(25));
    assert_eq!(vector(3, 4, 0, 0).length(), Fixed::from_int(5));
    assert_eq!(FixedVec4::ZERO.length(), Fixed::ZERO);
    assert_eq!(
        vector(0, 0, 0, 4).length_recip(),
        Fixed::from_parts(0, QUARTER)
    );
}

#[test]
fn distance_is_exact_for_simple_values() {
    let a = vector(1, 0, 0, 0);
    let b = vector(0, 0, 0, 0);

    assert_eq!(a.distance_squared(b), Fixed::from_int(1));
    assert_eq!(a.distance(b), Fixed::from_int(1));
    assert_eq!(a.distance(a), Fixed::ZERO);
}

#[test]
fn normalize_returns_unit_vector() {
    let normalized = FixedVec4::new(
        Fixed::from_int(3),
        Fixed::from_int(4),
        Fixed::ZERO,
        Fixed::ZERO,
    )
    .normalize();

    assert_close(normalized.x.to_f64(), 0.6);
    assert_close(normalized.y.to_f64(), 0.8);
    assert_eq!(normalized.z, Fixed::ZERO);
    assert_eq!(normalized.w, Fixed::ZERO);
    assert_close(normalized.length().to_f64(), 1.0);
    assert!(normalized.is_normalized());
}

#[test]
fn normalize_of_exact_vector_is_exact() {
    let normalized = vector(0, 0, 0, 4).normalize();

    assert_vec_eq(normalized, FixedVec4::W);
    assert!(normalized.is_normalized());
}

#[test]
fn normalize_of_zero_vector_stays_zero() {
    assert_vec_eq(FixedVec4::ZERO.normalize(), FixedVec4::ZERO);
    assert_vec_eq(FixedVec4::ZERO.normalize_or_zero(), FixedVec4::ZERO);
    assert_vec_eq(FixedVec4::ZERO.normalize_or(FixedVec4::ONE), FixedVec4::ONE);
    assert!(FixedVec4::ZERO.try_normalize().is_none());
}

#[test]
fn min_and_max_are_component_wise() {
    let a = vector(1, 5, 3, 7);
    let b = vector(4, 2, 6, 0);

    assert_vec_eq(a.min(b), vector(1, 2, 3, 0));
    assert_vec_eq(a.max(b), vector(4, 5, 6, 7));
    assert_eq!(a.min_element(), Fixed::from_int(1));
    assert_eq!(a.max_element(), Fixed::from_int(7));
    assert_eq!(b.min_element(), Fixed::ZERO);
    assert_eq!(b.max_element(), Fixed::from_int(6));
}

#[test]
fn clamp_limits_components_and_length() {
    let value = vector(1, 5, 3, 7);

    assert_vec_eq(
        value.clamp(vector(2, 2, 2, 2), vector(6, 6, 6, 6)),
        vector(2, 5, 3, 6),
    );

    let long = FixedVec4::new(
        Fixed::from_int(3),
        Fixed::from_int(4),
        Fixed::ZERO,
        Fixed::ZERO,
    );
    assert_vec_eq(
        long.clamp_length(Fixed::ZERO, Fixed::from_parts(2, HALF)),
        FixedVec4::new(one_and_half(), Fixed::from_int(2), Fixed::ZERO, Fixed::ZERO),
    );
    assert_vec_eq(
        long.clamp_length(Fixed::from_int(10), Fixed::from_int(20)),
        vector(6, 8, 0, 0),
    );
}

#[test]
fn select_picks_whole_vector() {
    let a = vector(1, 2, 3, 4);
    let b = vector(5, 6, 7, 8);

    assert_vec_eq(a.select(b, true), a);
    assert_vec_eq(a.select(b, false), b);
}

#[test]
fn comparison_methods_are_component_wise() {
    let a = vector(1, 2, 3, 4);
    let b = vector(4, 3, 2, 1);

    assert_vec_eq(a.cmpeq(a), a);
    assert_vec_eq(a.cmpeq(b), FixedVec4::ZERO);
    assert_vec_eq(a.cmpne(b), a);
    assert_vec_eq(a.cmpne(a), FixedVec4::ZERO);
    assert_vec_eq(a.cmpge(b), vector(0, 0, 3, 4));
    assert_vec_eq(a.cmpgt(b), vector(0, 0, 3, 4));
    assert_vec_eq(b.cmpge(a), vector(4, 3, 0, 0));
    assert_vec_eq(b.cmpgt(a), vector(4, 3, 0, 0));
    assert_vec_eq(a.cmple(b), vector(1, 2, 0, 0));
    assert_vec_eq(a.cmplt(b), vector(1, 2, 0, 0));
    assert_vec_eq(b.cmple(a), vector(0, 0, 2, 1));
    assert_vec_eq(b.cmplt(a), vector(0, 0, 2, 1));
}

#[test]
fn abs_and_signum_are_component_wise() {
    let value = FixedVec4::new(Fixed::NEG_ONE, one_and_half(), Fixed::NEG_ONE, Fixed::ZERO);

    assert_vec_eq(
        value.abs(),
        FixedVec4::new(Fixed::ONE, one_and_half(), Fixed::ONE, Fixed::ZERO),
    );
    assert_vec_eq(
        value.signum(),
        FixedVec4::new(Fixed::NEG_ONE, Fixed::ONE, Fixed::NEG_ONE, Fixed::ZERO),
    );
}

#[test]
fn rounding_methods_are_component_wise() {
    let value = FixedVec4::new(
        Fixed::from_parts(-1, HALF),
        two_and_quarters(),
        -half(),
        Fixed::ZERO,
    );

    assert_vec_eq(
        value.floor(),
        FixedVec4::new(
            Fixed::from_int(-2),
            Fixed::from_int(2),
            Fixed::from_int(-1),
            Fixed::ZERO,
        ),
    );
    assert_vec_eq(
        value.ceil(),
        FixedVec4::new(
            Fixed::from_int(-1),
            Fixed::from_int(3),
            Fixed::ZERO,
            Fixed::ZERO,
        ),
    );
    assert_vec_eq(
        value.round(),
        FixedVec4::new(
            Fixed::from_int(-2),
            Fixed::from_int(2),
            Fixed::from_int(-1),
            Fixed::ZERO,
        ),
    );
    assert_vec_eq(
        value.trunc(),
        FixedVec4::new(
            Fixed::from_int(-1),
            Fixed::from_int(2),
            Fixed::ZERO,
            Fixed::ZERO,
        ),
    );
    assert_vec_eq(
        value.fract(),
        FixedVec4::new(-half(), Fixed::from_parts(0, QUARTER), -half(), Fixed::ZERO),
    );
}

#[test]
fn recip_is_exact_for_simple_values() {
    let value = vector(2, 4, 0, -2);

    assert_vec_eq(
        value.recip(),
        FixedVec4::new(half(), Fixed::from_parts(0, QUARTER), Fixed::ZERO, -half()),
    );
    assert_vec_eq(FixedVec4::ZERO.recip(), FixedVec4::ZERO);
}

#[test]
fn powf_raises_components_to_power() {
    let base = vector(2, 4, 0, 1);
    let exponent = vector(10, 2, 0, 0);

    let result = base.powf(exponent);
    assert_close(result.x.to_f64(), 1024.0);
    assert_close(result.y.to_f64(), 16.0);
    // A zero base raised to the zero power equals one.
    assert_eq!(result.z, Fixed::ONE);
    assert_eq!(result.w, Fixed::ONE);
}

#[test]
fn powf_of_undefined_power_returns_zero() {
    let base = FixedVec4::new(Fixed::NEG_ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
    let exponent = FixedVec4::new(half(), Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);

    // A negative base raised to a fractional power is undefined.
    assert_vec_eq(
        base.powf(exponent),
        FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ONE, Fixed::ONE),
    );
}

#[test]
fn powi_raises_components_to_integer_power() {
    let value = vector(2, 3, 0, -2);

    assert_vec_eq(value.powi(2), vector(4, 9, 0, 4));
    assert_vec_eq(value.powi(0), FixedVec4::ONE);
}

#[test]
fn mul_add_combines_multiplication_and_addition() {
    let result = vector(2, 3, 4, 5).mul_add(vector(2, 2, 2, 2), vector(1, 1, 1, 1));

    assert_vec_eq(result, vector(5, 7, 9, 11));
}

#[test]
fn euclidean_division_matches_rust_semantics() {
    let value = vector(7, -7, 7, -7);
    let divisor = vector(2, 2, -2, -2);

    assert_vec_eq(value.div_euclid(divisor), vector(3, -4, -3, 4));
    assert_vec_eq(value.rem_euclid(divisor), vector(1, 1, 1, 1));
    assert_vec_eq(FixedVec4::ZERO.div_euclid(FixedVec4::ONE), FixedVec4::ZERO);
    assert_vec_eq(FixedVec4::ZERO.rem_euclid(FixedVec4::ONE), FixedVec4::ZERO);
}

#[test]
fn lerp_interpolates_between_vectors() {
    assert_vec_eq(
        FixedVec4::ZERO.lerp(vector(2, 4, 6, 8), half()),
        vector(1, 2, 3, 4),
    );
    assert_vec_eq(
        FixedVec4::ZERO.lerp(vector(2, 4, 6, 8), Fixed::ZERO),
        FixedVec4::ZERO,
    );
    assert_vec_eq(
        FixedVec4::ZERO.lerp(vector(2, 4, 6, 8), Fixed::ONE),
        vector(2, 4, 6, 8),
    );
}

#[test]
fn move_towards_limits_the_step() {
    let start = FixedVec4::ZERO;
    let target = vector(2, 0, 0, 0);

    assert_vec_eq(
        start.move_towards(target, Fixed::from_int(1)),
        vector(1, 0, 0, 0),
    );
    assert_vec_eq(start.move_towards(target, Fixed::from_int(5)), target);
    assert_vec_eq(start.move_towards(start, Fixed::from_int(1)), start);
}

#[test]
fn any_and_all_check_components() {
    assert!(!FixedVec4::ZERO.any());
    assert!(vector(1, 0, 0, 0).any());
    assert!(FixedVec4::ONE.all());
    assert!(!vector(1, 0, 1, 0).all());
}

#[test]
fn abs_diff_eq_compares_with_tolerance() {
    let a = vector(1, 2, 3, 4);
    let b = vector(1, 2, 3, 4);

    assert!(a.abs_diff_eq(b, Fixed::ZERO));

    let c = FixedVec4::new(
        Fixed::from_parts(1, QUARTER),
        Fixed::from_int(2),
        Fixed::from_int(3),
        Fixed::from_int(4),
    );
    assert!(a.abs_diff_eq(c, Fixed::from_parts(0, QUARTER)));
    assert!(!a.abs_diff_eq(c, Fixed::ZERO));
}

#[test]
fn total_cmp_orders_vectors_lexicographically() {
    let a = vector(1, 2, 3, 4);
    let b = vector(1, 2, 3, 5);

    assert_eq!(a.total_cmp(&b), core::cmp::Ordering::Less);
    assert_eq!(b.total_cmp(&a), core::cmp::Ordering::Greater);
    assert_eq!(a.total_cmp(&a), core::cmp::Ordering::Equal);
}

#[test]
fn is_finite_and_is_nan_are_constant() {
    assert!(FixedVec4::ONE.is_finite());
    assert!(!FixedVec4::ONE.is_nan());
}

#[test]
fn truncate_drops_the_fourth_component() {
    assert_vec3_eq(
        vector(1, 2, 3, 4).truncate(),
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)),
    );
}

#[test]
fn from_vec3_adds_the_fourth_component() {
    let base = FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3));

    assert_vec_eq(
        FixedVec4::from_vec3(base, Fixed::from_int(4)),
        vector(1, 2, 3, 4),
    );
    assert_vec_eq(FixedVec4::from(base), vector(1, 2, 3, 0));
}

#[test]
fn arithmetic_operators_are_component_wise() {
    let a = vector(6, 8, 10, 12);
    let b = vector(2, 4, 5, 6);

    assert_vec_eq(a + b, vector(8, 12, 15, 18));
    assert_vec_eq(a - b, vector(4, 4, 5, 6));
    assert_vec_eq(a * b, vector(12, 32, 50, 72));
    assert_vec_eq(a / b, vector(3, 2, 2, 2));
    assert_vec_eq(a % b, vector(0, 0, 0, 0));
    assert_vec_eq(-a, vector(-6, -8, -10, -12));
}

#[test]
fn arithmetic_operators_with_scalar_are_component_wise() {
    let a = vector(1, 2, 3, 4);

    assert_vec_eq(a * Fixed::from_int(2), vector(2, 4, 6, 8));
    assert_vec_eq(
        a / Fixed::from_int(2),
        FixedVec4::new(
            half(),
            Fixed::from_int(1),
            one_and_half(),
            Fixed::from_int(2),
        ),
    );
    assert_vec_eq(a % Fixed::from_int(2), vector(1, 0, 1, 0));
}

#[test]
fn assignment_operators_update_the_vector() {
    let mut a = vector(1, 2, 3, 4);
    a += vector(1, 1, 1, 1);
    assert_vec_eq(a, vector(2, 3, 4, 5));

    a -= vector(1, 1, 1, 1);
    assert_vec_eq(a, vector(1, 2, 3, 4));

    a *= Fixed::from_int(2);
    assert_vec_eq(a, vector(2, 4, 6, 8));

    a /= Fixed::from_int(2);
    assert_vec_eq(a, vector(1, 2, 3, 4));

    a %= Fixed::from_int(2);
    assert_vec_eq(a, vector(1, 0, 1, 0));

    let mut b = vector(1, 2, 3, 4);
    b *= vector(2, 2, 2, 2);
    assert_vec_eq(b, vector(2, 4, 6, 8));

    b /= vector(2, 2, 2, 2);
    assert_vec_eq(b, vector(1, 2, 3, 4));

    b %= vector(2, 2, 2, 2);
    assert_vec_eq(b, vector(1, 0, 1, 0));
}

#[test]
fn from_conversions_work() {
    assert_vec_eq(
        FixedVec4::from([
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ]),
        vector(1, 2, 3, 4),
    );
    assert_eq!(
        <[Fixed; 4]>::from(vector(1, 2, 3, 4)),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ]
    );
    assert_vec_eq(
        FixedVec4::from((
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        )),
        vector(1, 2, 3, 4),
    );
    assert_eq!(
        <(Fixed, Fixed, Fixed, Fixed)>::from(vector(1, 2, 3, 4)),
        (
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        )
    );
    assert_vec_eq(FixedVec4::from(Fixed::from_int(3)), vector(3, 3, 3, 3));
}

#[test]
fn index_returns_components() {
    let mut value = vector(1, 2, 3, 4);

    assert_eq!(value[0], Fixed::from_int(1));
    assert_eq!(value[1], Fixed::from_int(2));
    assert_eq!(value[2], Fixed::from_int(3));
    assert_eq!(value[3], Fixed::from_int(4));

    value[2] = Fixed::from_int(30);
    assert_eq!(value.z, Fixed::from_int(30));
}

#[test]
#[should_panic]
fn index_out_of_bounds_panics() {
    let value = vector(1, 2, 3, 4);
    let _ = value[4];
}

#[test]
#[should_panic]
fn mutable_index_out_of_bounds_panics() {
    let mut value = vector(1, 2, 3, 4);
    value[4] = Fixed::ZERO;
}

#[test]
fn sum_and_product_work() {
    let values = [vector(1, 2, 3, 4), vector(5, 6, 7, 8)];

    assert_vec_eq(values.into_iter().sum::<FixedVec4>(), vector(6, 8, 10, 12));
    assert_vec_eq(
        values.into_iter().product::<FixedVec4>(),
        vector(5, 12, 21, 32),
    );
}

#[test]
fn into_iterator_yields_components() {
    let value = vector(1, 2, 3, 4);
    let mut collected = [Fixed::ZERO; 4];

    for (index, component) in value.into_iter().enumerate() {
        collected[index] = component;
    }

    assert_eq!(collected, value.to_array());

    let borrowed: Vec<&Fixed> = (&value).into_iter().collect();
    assert_eq!(borrowed.len(), 4);
    assert_eq!(*borrowed[3], Fixed::from_int(4));
}

#[test]
fn the_f64_accessors_return_the_scalar_values() {
    let value = vector(1, 2, 3, 4);

    assert_eq!(value.x_f64(), 1.0);
    assert_eq!(value.y_f64(), 2.0);
    assert_eq!(value.z_f64(), 3.0);
    assert_eq!(value.w_f64(), 4.0);
    assert_eq!(value.to_array_f64(), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(value.length_squared_f64(), 30.0);
    assert_close(value.length_f64(), 30.0_f64.sqrt());
    assert_eq!(value.dot_f64(vector(1, 1, 1, 1)), 10.0);
    assert_close(value.distance_f64(FixedVec4::ZERO), 30.0_f64.sqrt());
    assert_eq!(value.distance_squared_f64(FixedVec4::ZERO), 30.0);
}

#[test]
fn the_f64_accessors_match_the_fixed_point_ones() {
    let value = vector(1, 2, 3, 4);
    let other = vector(-1, 2, -3, 4);

    assert_eq!(value.length_f64(), value.length().to_f64());
    assert_eq!(value.length_squared_f64(), value.length_squared().to_f64());
    assert_eq!(value.dot_f64(other), value.dot(other).to_f64());
    assert_eq!(value.distance_f64(other), value.distance(other).to_f64());
    assert_eq!(
        value.distance_squared_f64(other),
        value.distance_squared(other).to_f64()
    );
}
