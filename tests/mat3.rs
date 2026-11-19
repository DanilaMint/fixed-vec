//! Integration tests for the 3x3 matrix.

use fixed_vec::{Fixed, FixedEulerRot, FixedMat3, FixedQuat, FixedVec2, FixedVec3};

/// The tolerance used when comparing floating point values.
const TOLERANCE: f64 = 1e-6;

/// Returns `true` if the value differs from the expected one by no more than
/// the tolerance.
fn approx_eq(actual: Fixed, expected: f64) -> bool {
    (actual.to_f64() - expected).abs() <= TOLERANCE
}

/// Returns `true` if all components of the vector are close to the expected
/// ones.
fn approx_eq_vec(actual: FixedVec3, expected: (f64, f64, f64)) -> bool {
    approx_eq(actual.x, expected.0)
        && approx_eq(actual.y, expected.1)
        && approx_eq(actual.z, expected.2)
}

/// Returns `true` if all components of the two-dimensional vector are close to
/// the expected ones.
fn approx_eq_vec2(actual: FixedVec2, expected: (f64, f64)) -> bool {
    approx_eq(actual.x, expected.0) && approx_eq(actual.y, expected.1)
}

/// Returns `true` if the matrices match within the tolerance.
fn approx_eq_mat(actual: &FixedMat3, expected: &FixedMat3) -> bool {
    let actual = actual.to_cols_array();
    let expected = expected.to_cols_array();
    actual
        .iter()
        .zip(expected.iter())
        .all(|(left, right)| approx_eq(*left, right.to_f64()))
}

/// Returns `true` if the matrix is close to the identity matrix.
fn approx_eq_identity(matrix: &FixedMat3) -> bool {
    approx_eq_vec(matrix.x_axis, (1.0, 0.0, 0.0))
        && approx_eq_vec(matrix.y_axis, (0.0, 1.0, 0.0))
        && approx_eq_vec(matrix.z_axis, (0.0, 0.0, 1.0))
}

#[test]
fn identity_and_zero() {
    assert_eq!(FixedMat3::IDENTITY.x_axis, FixedVec3::X);
    assert_eq!(FixedMat3::IDENTITY.y_axis, FixedVec3::Y);
    assert_eq!(FixedMat3::IDENTITY.z_axis, FixedVec3::Z);
    assert_eq!(FixedMat3::IDENTITY.determinant(), Fixed::ONE);

    assert_eq!(FixedMat3::ZERO.x_axis, FixedVec3::ZERO);
    assert_eq!(FixedMat3::ZERO.y_axis, FixedVec3::ZERO);
    assert_eq!(FixedMat3::ZERO.z_axis, FixedVec3::ZERO);
    assert_eq!(FixedMat3::ZERO.determinant(), Fixed::ZERO);

    // As in glam, the default matrix is the identity matrix.
    assert_eq!(FixedMat3::default(), FixedMat3::IDENTITY);
}

#[test]
fn from_cols_and_to_cols_array() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec3::new(Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9)),
    );

    // The components are written in column-major order: `x_axis` first, then
    // `y_axis`, then `z_axis`.
    assert_eq!(
        matrix.to_cols_array(),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
            Fixed::from_int(5),
            Fixed::from_int(6),
            Fixed::from_int(7),
            Fixed::from_int(8),
            Fixed::from_int(9),
        ]
    );
    assert_eq!(FixedMat3::from_cols_array(&matrix.to_cols_array()), matrix);
    assert_eq!(
        matrix.to_cols(),
        (
            FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3),),
            FixedVec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6),),
            FixedVec3::new(Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9),),
        )
    );
}

#[test]
fn from_cols_array_2d_reads_columns() {
    let matrix = FixedMat3::from_cols_array_2d(&[
        [Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)],
        [Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6)],
        [Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9)],
    ]);

    // The first inner array is the first column, the second one is the second
    // column and the third one is the third column.
    assert_eq!(
        matrix.x_axis,
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3),)
    );
    assert_eq!(
        matrix.y_axis,
        FixedVec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6),)
    );
    assert_eq!(
        matrix.z_axis,
        FixedVec3::new(Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9),)
    );

    assert_eq!(
        matrix.to_cols_array_2d(),
        [
            [Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)],
            [Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6)],
            [Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9)],
        ]
    );
    assert_eq!(
        FixedMat3::from_cols_array_2d(&matrix.to_cols_array_2d()),
        matrix
    );
}

#[test]
fn from_diagonal() {
    let matrix = FixedMat3::from_diagonal(FixedVec3::new(
        Fixed::from_int(2),
        Fixed::from_int(3),
        Fixed::from_int(4),
    ));

    assert_eq!(
        matrix.x_axis,
        FixedVec3::new(Fixed::from_int(2), Fixed::ZERO, Fixed::ZERO)
    );
    assert_eq!(
        matrix.y_axis,
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(3), Fixed::ZERO)
    );
    assert_eq!(
        matrix.z_axis,
        FixedVec3::new(Fixed::ZERO, Fixed::ZERO, Fixed::from_int(4))
    );
    assert!(approx_eq(matrix.determinant(), 24.0));
}

#[test]
fn from_rotation_x_rotates_by_ninety_degrees() {
    let matrix = FixedMat3::from_rotation_x(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec(matrix * FixedVec3::X, (1.0, 0.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Y, (0.0, 0.0, 1.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Z, (0.0, -1.0, 0.0)));
    assert!(approx_eq(matrix.determinant(), 1.0));

    let zero = FixedMat3::from_rotation_x(Fixed::ZERO);
    assert!(approx_eq_identity(&zero));
}

#[test]
fn from_rotation_y_rotates_by_ninety_degrees() {
    let matrix = FixedMat3::from_rotation_y(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec(matrix * FixedVec3::X, (0.0, 0.0, -1.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Y, (0.0, 1.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Z, (1.0, 0.0, 0.0)));
    assert!(approx_eq(matrix.determinant(), 1.0));
}

#[test]
fn from_rotation_z_rotates_by_ninety_degrees() {
    let matrix = FixedMat3::from_rotation_z(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec(matrix * FixedVec3::X, (0.0, 1.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Y, (-1.0, 0.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Z, (0.0, 0.0, 1.0)));
    assert!(approx_eq(matrix.determinant(), 1.0));

    // Two rotations by 90° give a rotation by 180°.
    let twice = matrix.mul_mat(&matrix);
    assert!(approx_eq_vec(twice * FixedVec3::X, (-1.0, 0.0, 0.0)));
    assert!(approx_eq_vec(twice * FixedVec3::Y, (0.0, -1.0, 0.0)));
}

#[test]
fn from_scale_angle() {
    let matrix = FixedMat3::from_scale_angle(
        FixedVec2::new(Fixed::from_int(2), Fixed::from_int(3)),
        fixed96q32::consts::FRAC_PI_2,
    );

    assert!(approx_eq_vec(matrix * FixedVec3::X, (0.0, 2.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Y, (-3.0, 0.0, 0.0)));
    assert!(approx_eq(matrix.determinant(), 6.0));
}

#[test]
fn from_quat_matches_axis_rotation() {
    let axis = FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::from_int(3));
    let angle = fixed96q32::consts::FRAC_PI_3;

    let from_axis = FixedMat3::from_axis_angle(axis, angle);
    let quaternion = FixedQuat::from_axis_angle(axis, angle);
    let from_quaternion = FixedMat3::from_quat(quaternion);

    // The matrices built from an axis and from a quaternion match.
    assert!(approx_eq_mat(&from_axis, &from_quaternion));

    // The matrix built from a quaternion rotates a vector just like the
    // quaternion itself.
    let vector = FixedVec3::new(Fixed::from_int(2), Fixed::from_int(-1), Fixed::from_int(4));
    let rotated_by_matrix = from_quaternion.mul_vec(vector);
    let rotated_by_quaternion = quaternion.mul_vec3(vector);

    assert!(approx_eq(
        rotated_by_matrix.x,
        rotated_by_quaternion.x.to_f64()
    ));
    assert!(approx_eq(
        rotated_by_matrix.y,
        rotated_by_quaternion.y.to_f64()
    ));
    assert!(approx_eq(
        rotated_by_matrix.z,
        rotated_by_quaternion.z.to_f64()
    ));

    // A rotation matrix preserves the volume.
    assert!(approx_eq(from_axis.determinant(), 1.0));
}

#[test]
fn from_euler_matches_single_axis_rotations() {
    let euler = FixedVec3::new(Fixed::ZERO, Fixed::ZERO, fixed96q32::consts::FRAC_PI_2);
    let matrix = FixedMat3::from_euler(euler, FixedEulerRot::XYZ);

    assert!(approx_eq_vec(matrix * FixedVec3::X, (0.0, 1.0, 0.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Y, (-1.0, 0.0, 0.0)));

    let euler = FixedVec3::new(fixed96q32::consts::FRAC_PI_2, Fixed::ZERO, Fixed::ZERO);
    let matrix = FixedMat3::from_euler(euler, FixedEulerRot::XYZ);

    assert!(approx_eq_vec(matrix * FixedVec3::Y, (0.0, 0.0, 1.0)));
    assert!(approx_eq_vec(matrix * FixedVec3::Z, (0.0, -1.0, 0.0)));
}

#[test]
fn from_scale_rotation_translation_round_trip() {
    let scale = FixedVec2::new(Fixed::from_int(2), Fixed::from_int(3));
    let rotation = FixedQuat::from_rotation_z(fixed96q32::consts::FRAC_PI_4);
    let translation = FixedVec2::new(Fixed::from_int(5), Fixed::from_int(-7));

    let matrix = FixedMat3::from_scale_rotation_translation(scale, rotation, translation);

    // The third column holds the translation.
    assert!(approx_eq(matrix.z_axis.x, 5.0));
    assert!(approx_eq(matrix.z_axis.y, -7.0));
    assert!(approx_eq(matrix.z_axis.z, 1.0));

    let (restored_scale, restored_rotation, restored_translation) =
        matrix.to_scale_rotation_translation();

    assert!(approx_eq(restored_scale.x, 2.0));
    assert!(approx_eq(restored_scale.y, 3.0));
    assert!(approx_eq(restored_translation.x, 5.0));
    assert!(approx_eq(restored_translation.y, -7.0));

    assert!(approx_eq(restored_rotation.x, rotation.x.to_f64()));
    assert!(approx_eq(restored_rotation.y, rotation.y.to_f64()));
    assert!(approx_eq(restored_rotation.z, rotation.z.to_f64()));
    assert!(approx_eq(restored_rotation.w, rotation.w.to_f64()));
}

#[test]
fn determinant_of_singular_matrix_is_zero() {
    // Two linearly dependent columns.
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(2), Fixed::from_int(4), Fixed::from_int(6)),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
    );

    assert_eq!(matrix.determinant(), Fixed::ZERO);
    assert!(matrix.inverse().is_none());
}

#[test]
fn inverse_of_regular_matrix() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(2), Fixed::ZERO, Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(3), Fixed::ONE),
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
    );

    let inverse = matrix.inverse().expect("the matrix is not singular");

    assert!(approx_eq_identity(&matrix.mul_mat(&inverse)));
    assert!(approx_eq_identity(&inverse.mul_mat(&matrix)));
}

#[test]
fn transpose() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec3::new(Fixed::from_int(7), Fixed::from_int(8), Fixed::from_int(9)),
    );

    let transposed = matrix.transpose();

    assert_eq!(
        transposed.x_axis,
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(4), Fixed::from_int(7),)
    );
    assert_eq!(
        transposed.y_axis,
        FixedVec3::new(Fixed::from_int(2), Fixed::from_int(5), Fixed::from_int(8),)
    );
    assert_eq!(
        transposed.z_axis,
        FixedVec3::new(Fixed::from_int(3), Fixed::from_int(6), Fixed::from_int(9),)
    );
    assert_eq!(transposed.transpose(), matrix);
    assert_eq!(transposed.determinant(), matrix.determinant());
}

#[test]
fn mul_mat_and_mul_vec() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::ZERO, Fixed::ONE),
    );

    // The matrix `[[1, 0, 4], [2, 1, 0], [0, 3, 1]]` multiplied by the vector
    // `(1, 1, 1)`.
    assert!(approx_eq_vec(
        matrix.mul_vec(FixedVec3::new(Fixed::ONE, Fixed::ONE, Fixed::ONE)),
        (5.0, 3.0, 4.0)
    ));

    assert_eq!(matrix.mul_mat(&FixedMat3::IDENTITY), matrix);
    assert_eq!(FixedMat3::IDENTITY.mul_mat(&matrix), matrix);

    let other = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(2), Fixed::ZERO, Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ZERO, Fixed::from_int(2)),
    );
    let product = matrix.mul_mat(&other);

    // The columns of the result are `matrix` applied to the columns of
    // `other`.
    assert!(approx_eq_vec(product.x_axis, (2.0, 4.0, 0.0)));
    assert!(approx_eq_vec(product.y_axis, (0.0, 2.0, 6.0)));
    assert!(approx_eq_vec(product.z_axis, (8.0, 0.0, 2.0)));
}

#[test]
fn component_wise_operations() {
    let left = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::ZERO, Fixed::ONE),
    );
    let right = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(5), Fixed::from_int(6), Fixed::from_int(7)),
        FixedVec3::new(Fixed::from_int(8), Fixed::from_int(9), Fixed::from_int(10)),
        FixedVec3::new(
            Fixed::from_int(11),
            Fixed::from_int(12),
            Fixed::from_int(13),
        ),
    );

    let sum = left.add(&right);
    assert_eq!(
        sum.to_cols_array(),
        [
            Fixed::from_int(6),
            Fixed::from_int(8),
            Fixed::from_int(7),
            Fixed::from_int(8),
            Fixed::from_int(10),
            Fixed::from_int(13),
            Fixed::from_int(15),
            Fixed::from_int(12),
            Fixed::from_int(14),
        ]
    );

    let difference = right.sub(&left);
    assert_eq!(
        difference.to_cols_array(),
        [
            Fixed::from_int(4),
            Fixed::from_int(4),
            Fixed::from_int(7),
            Fixed::from_int(8),
            Fixed::from_int(8),
            Fixed::from_int(7),
            Fixed::from_int(7),
            Fixed::from_int(12),
            Fixed::from_int(12),
        ]
    );

    let product = left.mul(&right);
    assert_eq!(
        product.to_cols_array(),
        [
            Fixed::from_int(5),
            Fixed::from_int(12),
            Fixed::ZERO,
            Fixed::ZERO,
            Fixed::from_int(9),
            Fixed::from_int(30),
            Fixed::from_int(44),
            Fixed::ZERO,
            Fixed::from_int(13),
        ]
    );

    let dividend = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(5), Fixed::from_int(6), Fixed::from_int(7)),
        FixedVec3::new(Fixed::from_int(8), Fixed::from_int(9), Fixed::from_int(10)),
        FixedVec3::new(
            Fixed::from_int(11),
            Fixed::from_int(12),
            Fixed::from_int(13),
        ),
    );
    let divisor = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(5), Fixed::from_int(3), Fixed::ONE),
        FixedVec3::new(Fixed::from_int(4), Fixed::from_int(9), Fixed::from_int(2)),
        FixedVec3::new(Fixed::from_int(1), Fixed::from_int(2), Fixed::from_int(13)),
    );

    let quotient = dividend.div(&divisor);
    assert_eq!(
        quotient.to_cols_array(),
        [
            Fixed::ONE,
            Fixed::from_int(2),
            Fixed::from_int(7),
            Fixed::from_int(2),
            Fixed::ONE,
            Fixed::from_int(5),
            Fixed::from_int(11),
            Fixed::from_int(6),
            Fixed::ONE,
        ]
    );

    // Division by zero yields zero instead of an error.
    assert_eq!(right.div(&FixedMat3::ZERO), FixedMat3::ZERO);
}

#[test]
fn scalar_operations() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(-2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(3), Fixed::from_int(-4)),
        FixedVec3::new(Fixed::from_int(-5), Fixed::ZERO, Fixed::from_int(6)),
    );

    let scaled = matrix.mul_scalar(Fixed::from_int(3));
    assert_eq!(
        scaled.to_cols_array(),
        [
            Fixed::from_int(3),
            Fixed::from_int(-6),
            Fixed::ZERO,
            Fixed::ZERO,
            Fixed::from_int(9),
            Fixed::from_int(-12),
            Fixed::from_int(-15),
            Fixed::ZERO,
            Fixed::from_int(18),
        ]
    );

    let divided = scaled.div_scalar(Fixed::from_int(3));
    assert_eq!(divided, matrix);

    // Division by zero yields the zero matrix instead of an error.
    assert_eq!(matrix.div_scalar(Fixed::ZERO), FixedMat3::ZERO);
}

#[test]
fn abs_of_matrix() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::NEG_ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(-3), Fixed::from_int(4)),
        FixedVec3::new(Fixed::from_int(-5), Fixed::ZERO, Fixed::from_int(-6)),
    );

    assert_eq!(
        matrix.abs().to_cols_array(),
        [
            Fixed::ONE,
            Fixed::from_int(2),
            Fixed::ZERO,
            Fixed::ZERO,
            Fixed::from_int(3),
            Fixed::from_int(4),
            Fixed::from_int(5),
            Fixed::ZERO,
            Fixed::from_int(6),
        ]
    );
}

#[test]
fn transform_point_and_vector() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(2), Fixed::ZERO, Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::from_int(3), Fixed::ZERO),
        FixedVec3::new(Fixed::from_int(4), Fixed::from_int(5), Fixed::ONE),
    );

    // The point `(1, 1)` becomes `(2 * 1 + 4, 3 * 1 + 5)`.
    assert!(approx_eq_vec2(
        matrix.transform_point2(FixedVec2::new(Fixed::ONE, Fixed::ONE)),
        (6.0, 8.0)
    ));

    // The vector `(1, 1)` becomes `(2 * 1, 3 * 1)`: the translation does not
    // affect vectors.
    assert!(approx_eq_vec2(
        matrix.transform_vector2(FixedVec2::new(Fixed::ONE, Fixed::ONE)),
        (2.0, 3.0)
    ));

    assert!(approx_eq_vec2(
        FixedMat3::IDENTITY.transform_point2(FixedVec2::new(Fixed::ONE, Fixed::from_int(2))),
        (1.0, 2.0)
    ));
}

#[test]
fn finite_and_nan_checks() {
    let matrix = FixedMat3::IDENTITY;
    assert!(matrix.is_finite());
    assert!(!matrix.is_nan());
}

#[test]
fn debug_and_display_formats() {
    let matrix = FixedMat3::IDENTITY;
    assert_eq!(
        format!("{matrix:?}"),
        "FixedMat3(FixedVec3(1, 0, 0), FixedVec3(0, 1, 0), FixedVec3(0, 0, 1))"
    );
    assert_eq!(format!("{matrix}"), "(1, 0, 0)\n(0, 1, 0)\n(0, 0, 1)");
}

#[test]
fn operator_multiplies_matrices() {
    let left = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::ZERO, Fixed::ONE),
    );
    let right = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(5), Fixed::from_int(6), Fixed::from_int(7)),
        FixedVec3::new(Fixed::from_int(8), Fixed::from_int(9), Fixed::from_int(10)),
        FixedVec3::new(
            Fixed::from_int(11),
            Fixed::from_int(12),
            Fixed::from_int(13),
        ),
    );

    // The `*` operator performs a matrix product, not a component-wise
    // multiplication.
    let product = left * right;
    assert_eq!(product, left.mul_mat(&right));
    assert_ne!(product, left.mul(&right));

    assert!(approx_eq_vec(product.x_axis, (33.0, 16.0, 25.0)));
    assert!(approx_eq_vec(product.y_axis, (48.0, 25.0, 37.0)));
    assert!(approx_eq_vec(product.z_axis, (63.0, 34.0, 49.0)));

    let mut accumulator = left;
    accumulator *= right;
    assert_eq!(accumulator, left * right);
}

#[test]
fn operator_multiplies_by_vector_and_scalar() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::ZERO, Fixed::ONE),
    );

    let vector: FixedVec3 = matrix * FixedVec3::new(Fixed::ONE, Fixed::ONE, Fixed::ONE);
    assert!(approx_eq_vec(vector, (5.0, 3.0, 4.0)));

    let scaled = matrix * Fixed::from_int(2);
    assert_eq!(scaled, matrix.mul_scalar(Fixed::from_int(2)));

    let divided = scaled / Fixed::from_int(2);
    assert_eq!(divided, matrix);

    let mut accumulated = matrix;
    accumulated *= Fixed::from_int(2);
    assert_eq!(accumulated, matrix * Fixed::from_int(2));

    accumulated /= Fixed::from_int(2);
    assert_eq!(accumulated, matrix);
}

#[test]
fn add_and_sub_operators() {
    let left = FixedMat3::from_cols(
        FixedVec3::new(Fixed::ONE, Fixed::from_int(2), Fixed::ZERO),
        FixedVec3::new(Fixed::ZERO, Fixed::ONE, Fixed::from_int(3)),
        FixedVec3::new(Fixed::from_int(4), Fixed::ZERO, Fixed::ONE),
    );
    let right = FixedMat3::from_cols(
        FixedVec3::new(Fixed::from_int(5), Fixed::from_int(6), Fixed::from_int(7)),
        FixedVec3::new(Fixed::from_int(8), Fixed::from_int(9), Fixed::from_int(10)),
        FixedVec3::new(
            Fixed::from_int(11),
            Fixed::from_int(12),
            Fixed::from_int(13),
        ),
    );

    assert_eq!(left + right, left.add(&right));
    assert_eq!(right - left, right.sub(&left));

    let mut accumulator = left;
    accumulator += right;
    assert_eq!(accumulator, left + right);

    accumulator -= right;
    assert_eq!(accumulator, left);
}
