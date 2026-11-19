//! Integration tests for the `FixedAffine3A` type.

use fixed_vec::{Fixed, FixedAffine3A, FixedMat3, FixedQuat, FixedVec3};

/// The tolerance used to compare the values.
const TOLERANCE: f64 = 1e-6;

/// Creates a fixed-point number out of a floating point value.
fn fixed(value: f64) -> Fixed {
    Fixed::from_f64(value)
}

/// Creates a vector out of three floating point values.
fn vector(x: f64, y: f64, z: f64) -> FixedVec3 {
    FixedVec3::new(fixed(x), fixed(y), fixed(z))
}

/// Checks that the value differs from the expected one by no more than the tolerance.
fn assert_close(actual: Fixed, expected: f64) {
    let difference = (actual.to_f64() - expected).abs();
    assert!(
        difference < TOLERANCE,
        "expected {expected}, got {}",
        actual.to_f64()
    );
}

/// Checks that the vector matches the expected one within the tolerance.
fn assert_vec_close(actual: FixedVec3, expected: (f64, f64, f64)) {
    assert_close(actual.x, expected.0);
    assert_close(actual.y, expected.1);
    assert_close(actual.z, expected.2);
}

/// Checks that the rotations match: the results of the vector rotations are compared.
fn assert_rotation_close(actual: FixedQuat, expected: FixedQuat) {
    for vector in [
        vector(1.0, 0.0, 0.0),
        vector(0.0, 1.0, 0.0),
        vector(0.0, 0.0, 1.0),
        vector(1.0, -2.0, 3.0),
    ] {
        assert_vec_close(actual.mul_vec3(vector), {
            let rotated = expected.mul_vec3(vector);
            (rotated.x.to_f64(), rotated.y.to_f64(), rotated.z.to_f64())
        });
    }
}

#[test]
fn the_identity_constant_has_the_expected_values() {
    let identity = FixedAffine3A::IDENTITY;

    assert_eq!(identity.matrix3, FixedMat3::IDENTITY);
    assert_eq!(identity.translation, FixedVec3::ZERO);
    assert_vec_close(
        identity.transform_point3(vector(1.0, 2.0, 3.0)),
        (1.0, 2.0, 3.0),
    );
}

#[test]
fn the_zero_constant_has_the_expected_values() {
    let zero = FixedAffine3A::ZERO;

    assert_eq!(zero.matrix3.x_axis, FixedVec3::ZERO);
    assert_eq!(zero.matrix3.y_axis, FixedVec3::ZERO);
    assert_eq!(zero.matrix3.z_axis, FixedVec3::ZERO);
    assert_eq!(zero.translation, FixedVec3::ZERO);
    assert_vec_close(
        zero.transform_point3(vector(1.0, 2.0, 3.0)),
        (0.0, 0.0, 0.0),
    );
}

#[test]
fn the_default_value_is_the_identity() {
    assert_eq!(FixedAffine3A::default(), FixedAffine3A::IDENTITY);
}

#[test]
fn the_constructor_from_scale_rotation_and_translation_applies_all_parts() {
    let transform = FixedAffine3A::from_scale_rotation_translation(
        vector(2.0, 3.0, 4.0),
        FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2)),
        vector(1.0, 2.0, 3.0),
    );

    // The scale is applied first, then the rotation and only after that the
    // translation.
    assert_vec_close(
        transform.transform_point3(vector(1.0, 0.0, 0.0)),
        (1.0, 4.0, 3.0),
    );
    assert_vec_close(
        transform.transform_point3(vector(0.0, 0.0, 1.0)),
        (1.0, 2.0, 7.0),
    );
}

#[test]
fn the_constructor_from_matrix_and_translation_keeps_both_parts() {
    let matrix = FixedMat3::from_quat(FixedQuat::from_rotation_x(fixed(0.5)));
    let transform = FixedAffine3A::from_matrix_translation(matrix, vector(4.0, 5.0, 6.0));

    assert_eq!(transform.matrix3, matrix);
    assert_eq!(transform.translation, vector(4.0, 5.0, 6.0));
    assert_vec_close(
        transform.transform_point3(FixedVec3::X),
        (
            4.0 + matrix.x_axis.x.to_f64(),
            5.0 + matrix.x_axis.y.to_f64(),
            6.0 + matrix.x_axis.z.to_f64(),
        ),
    );
}

#[test]
fn transform_point3_includes_the_translation() {
    let transform =
        FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 2.0, 3.0));

    assert_vec_close(
        transform.transform_point3(vector(4.0, 5.0, 6.0)),
        (5.0, 7.0, 9.0),
    );
}

#[test]
fn transform_vector3_ignores_the_translation() {
    let transform =
        FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 2.0, 3.0));

    assert_vec_close(
        transform.transform_vector3(vector(4.0, 5.0, 6.0)),
        (4.0, 5.0, 6.0),
    );
}

#[test]
fn transform_vector3_applies_only_the_linear_part() {
    let transform = FixedAffine3A::from_scale_rotation_translation(
        vector(2.0, 2.0, 2.0),
        FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2)),
        vector(10.0, 20.0, 30.0),
    );

    assert_vec_close(
        transform.transform_vector3(vector(1.0, 0.0, 0.0)),
        (0.0, 2.0, 0.0),
    );
}

#[test]
fn the_scale_rotation_translation_round_trip_restores_the_transform() {
    let scale = vector(2.0, 3.0, 4.0);
    let rotation = FixedQuat::from_axis_angle(vector(1.0, 2.0, 3.0), fixed(0.7));
    let translation = vector(1.0, -2.0, 3.0);

    let transform = FixedAffine3A::from_scale_rotation_translation(scale, rotation, translation);

    let (restored_scale, restored_rotation, restored_translation) =
        transform.to_scale_rotation_translation();

    assert_vec_close(restored_scale, (2.0, 3.0, 4.0));
    assert_rotation_close(restored_rotation, rotation);
    assert_vec_close(restored_translation, (1.0, -2.0, 3.0));
}

#[test]
fn the_scale_rotation_translation_round_trip_restores_the_transformed_point() {
    let transform = FixedAffine3A::from_scale_rotation_translation(
        vector(1.5, 2.5, 0.5),
        FixedQuat::from_axis_angle(vector(-1.0, 1.0, 0.5), fixed(1.1)),
        vector(-3.0, 4.0, 5.0),
    );

    let (scale, rotation, translation) = transform.to_scale_rotation_translation();
    let restored = FixedAffine3A::from_scale_rotation_translation(scale, rotation, translation);

    let point = vector(0.25, -0.5, 2.0);
    assert_vec_close(restored.transform_point3(point), {
        let transformed = transform.transform_point3(point);
        (
            transformed.x.to_f64(),
            transformed.y.to_f64(),
            transformed.z.to_f64(),
        )
    });
}

#[test]
fn the_inverse_transform_returns_the_original_point() {
    let transform = FixedAffine3A::from_scale_rotation_translation(
        vector(2.0, 3.0, 4.0),
        FixedQuat::from_axis_angle(vector(0.0, 1.0, 1.0), fixed(0.9)),
        vector(5.0, -6.0, 7.0),
    );

    let inverse = transform.inverse().expect("the transform is invertible");

    let point = vector(1.0, -2.0, 3.0);
    let restored = inverse.transform_point3(transform.transform_point3(point));

    assert_vec_close(restored, (1.0, -2.0, 3.0));
}

#[test]
fn the_inverse_of_the_identity_is_the_identity() {
    let inverse = FixedAffine3A::IDENTITY
        .inverse()
        .expect("the identity transform is invertible");

    assert_vec_close(
        inverse.transform_point3(vector(1.0, 2.0, 3.0)),
        (1.0, 2.0, 3.0),
    );
}

#[test]
fn the_inverse_of_a_singular_transform_is_absent() {
    assert!(FixedAffine3A::ZERO.inverse().is_none());
}

#[test]
fn the_multiplication_composes_transformations() {
    let first = FixedAffine3A::from_scale_rotation_translation(
        vector(2.0, 2.0, 2.0),
        FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2)),
        vector(1.0, 0.0, 0.0),
    );
    let second = FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(0.0, 0.0, 5.0));

    let composed = first.mul(&second);
    let point = vector(1.0, 0.0, 0.0);

    // `second` is applied first and `first` afterwards.
    assert_vec_close(composed.transform_point3(point), {
        let expected = first.transform_point3(second.transform_point3(point));
        (
            expected.x.to_f64(),
            expected.y.to_f64(),
            expected.z.to_f64(),
        )
    });
}

#[test]
fn the_multiplication_operator_composes_transformations() {
    let first = FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 0.0, 0.0));
    let second = FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(0.0, 2.0, 0.0));

    let composed = first * second;

    assert_vec_close(composed.transform_point3(FixedVec3::ZERO), (1.0, 2.0, 0.0));
}

#[test]
fn the_multiplication_assignment_composes_transformations() {
    let mut transform =
        FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 0.0, 0.0));
    let other = FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(0.0, 2.0, 0.0));

    transform *= other;

    assert_vec_close(transform.transform_point3(FixedVec3::ZERO), (1.0, 2.0, 0.0));
}

#[test]
fn the_finite_and_nan_flags_have_the_expected_values() {
    let transform =
        FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 2.0, 3.0));

    assert!(transform.is_finite());
    assert!(!transform.is_nan());
}

#[test]
fn the_debug_format_lists_both_parts() {
    let transform =
        FixedAffine3A::from_matrix_translation(FixedMat3::IDENTITY, vector(1.0, 2.0, 3.0));

    let text = format!("{transform:?}");

    assert!(text.starts_with("FixedAffine3A("), "got: {text}");
    assert!(text.contains("FixedVec3"), "got: {text}");
}

#[test]
fn the_display_format_prints_the_matrix_and_the_translation() {
    let text = format!("{}", FixedAffine3A::IDENTITY);

    assert_eq!(text, "(1, 0, 0, 0)\n(0, 1, 0, 0)\n(0, 0, 1, 0)");
}
