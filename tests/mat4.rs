//! Integration tests for the 4x4 matrix.

use fixed_vec::{Fixed, FixedEulerRot, FixedMat4, FixedQuat, FixedVec3, FixedVec4};

/// Tolerance used when comparing floating-point values.
const TOLERANCE: f64 = 1e-6;

/// Returns `true` if the value differs from the expected one by no more
/// than the tolerance.
fn approx_eq(actual: Fixed, expected: f64) -> bool {
    (actual.to_f64() - expected).abs() <= TOLERANCE
}

/// Returns `true` if all components of the vector are close to the expected
/// ones.
fn approx_eq_vec3(actual: FixedVec3, expected: (f64, f64, f64)) -> bool {
    approx_eq(actual.x, expected.0)
        && approx_eq(actual.y, expected.1)
        && approx_eq(actual.z, expected.2)
}

/// Returns `true` if all components of the vector are close to the expected
/// ones.
fn approx_eq_vec4(actual: FixedVec4, expected: (f64, f64, f64, f64)) -> bool {
    approx_eq(actual.x, expected.0)
        && approx_eq(actual.y, expected.1)
        && approx_eq(actual.z, expected.2)
        && approx_eq(actual.w, expected.3)
}

/// Returns `true` if the matrices match within the tolerance.
fn approx_eq_mat(lhs: &FixedMat4, rhs: &FixedMat4) -> bool {
    let lhs = lhs.to_cols_array();
    let rhs = rhs.to_cols_array();
    lhs.iter()
        .zip(rhs.iter())
        .all(|(left, right)| approx_eq(*left, right.to_f64()))
}

/// Returns `true` if the matrix is close to the identity matrix.
fn approx_eq_identity(matrix: &FixedMat4) -> bool {
    approx_eq_mat(matrix, &FixedMat4::IDENTITY)
}

/// Creates a vector of three integer components.
fn vec3(x: i64, y: i64, z: i64) -> FixedVec3 {
    FixedVec3::new(Fixed::from_int(x), Fixed::from_int(y), Fixed::from_int(z))
}

/// Creates a vector of four integer components.
fn vec4(x: i64, y: i64, z: i64, w: i64) -> FixedVec4 {
    FixedVec4::new(
        Fixed::from_int(x),
        Fixed::from_int(y),
        Fixed::from_int(z),
        Fixed::from_int(w),
    )
}

#[test]
fn identity_and_zero() {
    assert_eq!(FixedMat4::IDENTITY.x_axis, vec4(1, 0, 0, 0));
    assert_eq!(FixedMat4::IDENTITY.y_axis, vec4(0, 1, 0, 0));
    assert_eq!(FixedMat4::IDENTITY.z_axis, vec4(0, 0, 1, 0));
    assert_eq!(FixedMat4::IDENTITY.w_axis, vec4(0, 0, 0, 1));
    assert_eq!(FixedMat4::IDENTITY.determinant(), Fixed::ONE);

    assert_eq!(FixedMat4::ZERO.x_axis, FixedVec4::ZERO);
    assert_eq!(FixedMat4::ZERO.y_axis, FixedVec4::ZERO);
    assert_eq!(FixedMat4::ZERO.z_axis, FixedVec4::ZERO);
    assert_eq!(FixedMat4::ZERO.w_axis, FixedVec4::ZERO);
    assert_eq!(FixedMat4::ZERO.determinant(), Fixed::ZERO);

    // As in glam, the default matrix is the identity matrix.
    assert_eq!(FixedMat4::default(), FixedMat4::IDENTITY);
}

#[test]
fn from_cols_and_to_cols() {
    let matrix = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );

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
            Fixed::from_int(10),
            Fixed::from_int(11),
            Fixed::from_int(12),
            Fixed::from_int(13),
            Fixed::from_int(14),
            Fixed::from_int(15),
            Fixed::from_int(16),
        ]
    );

    assert_eq!(
        matrix.to_cols(),
        (
            vec4(1, 2, 3, 4),
            vec4(5, 6, 7, 8),
            vec4(9, 10, 11, 12),
            vec4(13, 14, 15, 16)
        )
    );

    // Round-trip through the flat array.
    assert_eq!(FixedMat4::from_cols_array(&matrix.to_cols_array()), matrix);
}

#[test]
fn from_cols_array_2d_reads_columns() {
    let matrix = FixedMat4::from_cols_array_2d(&[
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ],
        [
            Fixed::from_int(5),
            Fixed::from_int(6),
            Fixed::from_int(7),
            Fixed::from_int(8),
        ],
        [
            Fixed::from_int(9),
            Fixed::from_int(10),
            Fixed::from_int(11),
            Fixed::from_int(12),
        ],
        [
            Fixed::from_int(13),
            Fixed::from_int(14),
            Fixed::from_int(15),
            Fixed::from_int(16),
        ],
    ]);

    // The first inner array is the first column, the second one is the second.
    assert_eq!(matrix.x_axis, vec4(1, 2, 3, 4));
    assert_eq!(matrix.y_axis, vec4(5, 6, 7, 8));
    assert_eq!(matrix.z_axis, vec4(9, 10, 11, 12));
    assert_eq!(matrix.w_axis, vec4(13, 14, 15, 16));

    // The two-dimensional array is stored in column-major order, so
    // `to_cols_array_2d` returns the columns of the matrix.
    assert_eq!(
        matrix.to_cols_array_2d(),
        [
            [
                Fixed::from_int(1),
                Fixed::from_int(2),
                Fixed::from_int(3),
                Fixed::from_int(4)
            ],
            [
                Fixed::from_int(5),
                Fixed::from_int(6),
                Fixed::from_int(7),
                Fixed::from_int(8)
            ],
            [
                Fixed::from_int(9),
                Fixed::from_int(10),
                Fixed::from_int(11),
                Fixed::from_int(12)
            ],
            [
                Fixed::from_int(13),
                Fixed::from_int(14),
                Fixed::from_int(15),
                Fixed::from_int(16),
            ],
        ]
    );

    assert_eq!(
        FixedMat4::from_cols_array_2d(&matrix.to_cols_array_2d()),
        matrix
    );
}

#[test]
fn from_diagonal() {
    let matrix = FixedMat4::from_diagonal(vec4(2, 3, 4, 5));

    assert_eq!(matrix.x_axis, vec4(2, 0, 0, 0));
    assert_eq!(matrix.y_axis, vec4(0, 3, 0, 0));
    assert_eq!(matrix.z_axis, vec4(0, 0, 4, 0));
    assert_eq!(matrix.w_axis, vec4(0, 0, 0, 5));
    assert!(approx_eq(matrix.determinant(), 120.0));
}

#[test]
fn from_translation() {
    let matrix = FixedMat4::from_translation(vec3(1, 2, 3));

    assert_eq!(matrix.x_axis, vec4(1, 0, 0, 0));
    assert_eq!(matrix.y_axis, vec4(0, 1, 0, 0));
    assert_eq!(matrix.z_axis, vec4(0, 0, 1, 0));
    assert_eq!(matrix.w_axis, vec4(1, 2, 3, 1));

    // The translation does not change the directions.
    assert!(approx_eq_vec3(
        matrix.transform_point3(vec3(0, 0, 0)),
        (1.0, 2.0, 3.0)
    ));
    assert!(approx_eq_vec3(
        matrix.transform_vector3(vec3(1, 0, 0)),
        (1.0, 0.0, 0.0)
    ));
    assert!(approx_eq(matrix.determinant(), 1.0));
}

#[test]
fn from_scale() {
    let matrix = FixedMat4::from_scale(vec3(2, 3, 4));

    assert_eq!(matrix.x_axis, vec4(2, 0, 0, 0));
    assert_eq!(matrix.y_axis, vec4(0, 3, 0, 0));
    assert_eq!(matrix.z_axis, vec4(0, 0, 4, 0));
    assert_eq!(matrix.w_axis, vec4(0, 0, 0, 1));
    assert!(approx_eq(matrix.determinant(), 24.0));
    assert!(approx_eq_vec3(
        matrix.transform_point3(vec3(1, 1, 1)),
        (2.0, 3.0, 4.0)
    ));
}

#[test]
fn from_rotation_x_by_ninety_degrees() {
    let matrix = FixedMat4::from_rotation_x(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::X),
        (1.0, 0.0, 0.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Y),
        (0.0, 0.0, 1.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Z),
        (0.0, -1.0, 0.0, 0.0)
    ));
    assert!(approx_eq(matrix.determinant(), 1.0));
}

#[test]
fn from_rotation_y_by_ninety_degrees() {
    let matrix = FixedMat4::from_rotation_y(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::X),
        (0.0, 0.0, -1.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Y),
        (0.0, 1.0, 0.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Z),
        (1.0, 0.0, 0.0, 0.0)
    ));
    assert!(approx_eq(matrix.determinant(), 1.0));
}

#[test]
fn from_rotation_z_by_ninety_degrees() {
    let matrix = FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::X),
        (0.0, 1.0, 0.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Y),
        (-1.0, 0.0, 0.0, 0.0)
    ));
    assert!(approx_eq_vec4(
        matrix.mul_vec(FixedVec4::Z),
        (0.0, 0.0, 1.0, 0.0)
    ));
    assert!(approx_eq(matrix.determinant(), 1.0));

    // Two rotations by 90 degrees give a rotation by 180 degrees.
    let twice = matrix.mul_mat(&matrix);
    assert!(approx_eq_vec4(
        twice.mul_vec(FixedVec4::X),
        (-1.0, 0.0, 0.0, 0.0)
    ));
}

#[test]
fn from_quat_matches_axis_rotations() {
    let from_quat = FixedMat4::from_quat(FixedQuat::from_rotation_z(fixed96q32::consts::FRAC_PI_2));
    let from_rotation = FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_mat(&from_quat, &from_rotation));

    // A quaternion without rotation gives the identity matrix.
    assert!(approx_eq_mat(
        &FixedMat4::from_quat(FixedQuat::IDENTITY),
        &FixedMat4::IDENTITY
    ));
}

#[test]
fn from_axis_angle_matches_rotation() {
    let matrix = FixedMat4::from_axis_angle(FixedVec3::Z, fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_mat(
        &matrix,
        &FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2)
    ));
}

#[test]
fn from_euler_matches_quat() {
    let euler = FixedVec3::new(
        Fixed::from_f64(0.3),
        Fixed::from_f64(-0.2),
        Fixed::from_f64(0.7),
    );

    for order in [
        FixedEulerRot::XYZ,
        FixedEulerRot::XZY,
        FixedEulerRot::YXZ,
        FixedEulerRot::YZX,
        FixedEulerRot::ZXY,
        FixedEulerRot::ZYX,
    ] {
        let from_euler = FixedMat4::from_euler(euler, order);
        let from_quat =
            FixedMat4::from_quat(FixedQuat::from_euler(euler.x, euler.y, euler.z, order));
        assert!(approx_eq_mat(&from_euler, &from_quat));
    }

    // A rotation around the `z` axis only matches `from_rotation_z`.
    let euler = FixedVec3::new(Fixed::ZERO, Fixed::ZERO, fixed96q32::consts::FRAC_PI_2);
    assert!(approx_eq_mat(
        &FixedMat4::from_euler(euler, FixedEulerRot::XYZ),
        &FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2)
    ));
}

#[test]
fn from_rotation_translation() {
    let rotation = FixedQuat::from_rotation_z(fixed96q32::consts::FRAC_PI_2);
    let matrix = FixedMat4::from_rotation_translation(rotation, vec3(1, 2, 3));

    assert_eq!(matrix.w_axis, vec4(1, 2, 3, 1));
    assert!(approx_eq_mat(
        &matrix,
        &(FixedMat4::from_translation(vec3(1, 2, 3)) * FixedMat4::from_quat(rotation))
    ));
}

#[test]
fn scale_rotation_translation_round_trip() {
    let scale = vec3(2, 3, 4);
    let rotation = FixedQuat::from_euler(
        Fixed::from_f64(0.3),
        Fixed::from_f64(-0.2),
        Fixed::from_f64(0.7),
        FixedEulerRot::XYZ,
    );
    let translation = vec3(1, -2, 3);

    let matrix = FixedMat4::from_scale_rotation_translation(scale, rotation, translation);
    let (restored_scale, restored_rotation, restored_translation) =
        matrix.to_scale_rotation_translation();

    assert!(approx_eq_vec3(restored_scale, (2.0, 3.0, 4.0)));
    assert!(approx_eq_vec3(restored_translation, (1.0, -2.0, 3.0)));

    // The rotation is recovered up to the sign of the quaternion, so the
    // corresponding matrices are compared.
    assert!(approx_eq_mat(
        &FixedMat4::from_quat(restored_rotation),
        &FixedMat4::from_quat(rotation)
    ));
}

#[test]
fn determinant_of_singular_matrix_is_zero() {
    let matrix = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(1, 2, 3, 4),
        vec4(13, 14, 15, 16),
    );

    assert_eq!(matrix.determinant(), Fixed::ZERO);
    assert!(matrix.inverse().is_none());
    assert!(FixedMat4::ZERO.inverse().is_none());
}

#[test]
fn determinant_of_regular_matrix() {
    assert_eq!(FixedMat4::IDENTITY.determinant(), Fixed::ONE);
    assert!(approx_eq(
        FixedMat4::from_scale(vec3(2, 3, 4)).determinant(),
        24.0
    ));
    assert!(approx_eq(
        FixedMat4::from_translation(vec3(1, 2, 3)).determinant(),
        1.0
    ));
}

#[test]
fn inverse_of_regular_matrix() {
    // An upper triangular matrix with the diagonal `2, 3, 4, 8`, the
    // determinant equals `192`.
    let matrix = FixedMat4::from_cols(
        vec4(2, 0, 0, 0),
        vec4(1, 3, 0, 0),
        vec4(1, 2, 4, 0),
        vec4(5, 6, 7, 8),
    );

    assert!(approx_eq(matrix.determinant(), 192.0));

    let inverse = matrix.inverse().expect("the matrix is not singular");

    assert!(approx_eq_identity(&matrix.mul_mat(&inverse)));
    assert!(approx_eq_identity(&inverse.mul_mat(&matrix)));
}

#[test]
fn inverse_of_scaled_matrix() {
    let matrix = FixedMat4::from_scale(vec3(2, 3, 4));
    let inverse = matrix.inverse().expect("the matrix is not singular");

    assert!(approx_eq_identity(&matrix.mul_mat(&inverse)));

    assert!(approx_eq_vec3(
        inverse.transform_point3(vec3(2, 3, 4)),
        (1.0, 1.0, 1.0)
    ));
}

#[test]
fn transpose() {
    let matrix = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );

    let transposed = matrix.transpose();

    assert_eq!(transposed.x_axis, vec4(1, 5, 9, 13));
    assert_eq!(transposed.y_axis, vec4(2, 6, 10, 14));
    assert_eq!(transposed.z_axis, vec4(3, 7, 11, 15));
    assert_eq!(transposed.w_axis, vec4(4, 8, 12, 16));

    assert_eq!(transposed.transpose(), matrix);
    assert_eq!(transposed.determinant(), matrix.determinant());
}

#[test]
fn mul_mat_and_mul_vec() {
    let matrix = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );

    // Multiplication by a column vector: a combination of the columns.
    assert!(approx_eq_vec4(
        matrix.mul_vec(vec4(1, 1, 1, 1)),
        (28.0, 32.0, 36.0, 40.0)
    ));

    assert_eq!(matrix.mul_mat(&FixedMat4::IDENTITY), matrix);
    assert_eq!(FixedMat4::IDENTITY.mul_mat(&matrix), matrix);
}

#[test]
fn component_wise_operations() {
    let left = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );
    let right = FixedMat4::from_cols(
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
        vec4(17, 18, 19, 20),
    );

    let sum = left.add(&right);
    assert_eq!(sum.x_axis, vec4(6, 8, 10, 12));
    assert_eq!(sum.w_axis, vec4(30, 32, 34, 36));

    let difference = right.sub(&left);
    assert_eq!(difference.x_axis, vec4(4, 4, 4, 4));
    assert_eq!(difference.y_axis, vec4(4, 4, 4, 4));

    let product = left.mul(&right);
    assert_eq!(product.x_axis, vec4(5, 12, 21, 32));
    assert_eq!(product.y_axis, vec4(45, 60, 77, 96));

    let dividend = FixedMat4::from_cols(
        vec4(10, 12, 14, 16),
        vec4(18, 21, 24, 27),
        vec4(25, 30, 35, 40),
        vec4(35, 42, 49, 56),
    );
    let divisor = FixedMat4::from_cols(
        vec4(2, 2, 2, 2),
        vec4(3, 3, 3, 3),
        vec4(5, 5, 5, 5),
        vec4(7, 7, 7, 7),
    );

    let quotient = dividend.div(&divisor);
    assert_eq!(quotient.x_axis, vec4(5, 6, 7, 8));
    assert_eq!(quotient.y_axis, vec4(6, 7, 8, 9));
    assert_eq!(quotient.z_axis, vec4(5, 6, 7, 8));
    assert_eq!(quotient.w_axis, vec4(5, 6, 7, 8));

    // Division by zero yields zero instead of an error.
    assert_eq!(right.div(&FixedMat4::ZERO), FixedMat4::ZERO);
}

#[test]
fn scalar_operations() {
    let matrix = FixedMat4::from_cols(
        vec4(1, -2, 3, -4),
        vec4(5, -6, 7, -8),
        vec4(9, -10, 11, -12),
        vec4(13, -14, 15, -16),
    );

    let scaled = matrix.mul_scalar(Fixed::from_int(3));
    assert_eq!(scaled.x_axis, vec4(3, -6, 9, -12));
    assert_eq!(scaled.w_axis, vec4(39, -42, 45, -48));

    let divided = scaled.div_scalar(Fixed::from_int(3));
    assert_eq!(divided, matrix);

    // Division by zero yields the zero matrix instead of an error.
    assert_eq!(matrix.div_scalar(Fixed::ZERO), FixedMat4::ZERO);
}

#[test]
fn abs_of_matrix() {
    let matrix = FixedMat4::from_cols(
        vec4(-1, 2, -3, 4),
        vec4(-5, 6, -7, 8),
        vec4(-9, 10, -11, 12),
        vec4(-13, 14, -15, 16),
    );

    assert_eq!(matrix.abs().x_axis, vec4(1, 2, 3, 4));
    assert_eq!(matrix.abs().y_axis, vec4(5, 6, 7, 8));
    assert_eq!(matrix.abs().z_axis, vec4(9, 10, 11, 12));
    assert_eq!(matrix.abs().w_axis, vec4(13, 14, 15, 16));
}

#[test]
fn transform_point_and_vector() {
    let matrix = FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2);

    // A point is transformed taking the translation into account, a direction
    // is not.
    let translation = FixedMat4::from_translation(vec3(1, 2, 3));
    assert!(approx_eq_vec3(
        translation.transform_point3(vec3(1, 1, 1)),
        (2.0, 3.0, 4.0)
    ));
    assert!(approx_eq_vec3(
        translation.transform_vector3(vec3(1, 1, 1)),
        (1.0, 1.0, 1.0)
    ));

    // A rotation by 90 degrees around the `z` axis.
    assert!(approx_eq_vec3(
        matrix.transform_point3(vec3(1, 0, 0)),
        (0.0, 1.0, 0.0)
    ));
    assert!(approx_eq_vec3(
        matrix.transform_vector3(vec3(1, 0, 0)),
        (0.0, 1.0, 0.0)
    ));
}

#[test]
fn project_point3() {
    let matrix = FixedMat4::perspective_rh_gl(
        fixed96q32::consts::FRAC_PI_2,
        Fixed::ONE,
        Fixed::ONE,
        Fixed::from_int(100),
    );

    // A point two units in front of the camera: the `z` of the normalized
    // coordinates equals `1 / 99`.
    let projected = matrix.project_point3(vec3(0, 0, -2));
    assert!(approx_eq(projected.x, 0.0));
    assert!(approx_eq(projected.y, 0.0));
    assert!(approx_eq(projected.z, 1.0 / 99.0));

    // A point shifted along `x` lands at half the screen width.
    let projected = matrix.project_point3(vec3(1, 0, -2));
    assert!(approx_eq(projected.x, 0.5));
    assert!(approx_eq(projected.y, 0.0));
}

#[test]
fn look_at_rh_looks_at_center() {
    let eye = vec3(1, 0, 0);
    let center = vec3(0, 0, 0);
    let up = vec3(0, 1, 0);

    let matrix = FixedMat4::look_at_rh(eye, center, up);

    // In a right-handed coordinate system the camera looks along the negative
    // `z` axis.
    assert!(approx_eq_vec3(
        matrix.transform_point3(center),
        (0.0, 0.0, -1.0)
    ));
    assert!(approx_eq_vec3(
        matrix.transform_point3(eye),
        (0.0, 0.0, 0.0)
    ));

    // Looking from the origin along `-z` gives the identity matrix.
    let matrix = FixedMat4::look_at_rh(vec3(0, 0, 0), vec3(0, 0, -10), up);
    assert!(approx_eq_mat(&matrix, &FixedMat4::IDENTITY));
}

#[test]
fn look_at_lh_looks_at_center() {
    let eye = vec3(1, 0, 0);
    let center = vec3(0, 0, 0);
    let up = vec3(0, 1, 0);

    let matrix = FixedMat4::look_at_lh(eye, center, up);

    // In a left-handed coordinate system the camera looks along the positive
    // `z` axis.
    assert!(approx_eq_vec3(
        matrix.transform_point3(center),
        (0.0, 0.0, 1.0)
    ));
    assert!(approx_eq_vec3(
        matrix.transform_point3(eye),
        (0.0, 0.0, 0.0)
    ));
}

#[test]
fn look_to_with_zero_direction_returns_identity() {
    assert_eq!(
        FixedMat4::look_to_rh(vec3(1, 2, 3), FixedVec3::ZERO, FixedVec3::Y),
        FixedMat4::IDENTITY
    );
    assert_eq!(
        FixedMat4::look_to_lh(vec3(1, 2, 3), FixedVec3::ZERO, FixedVec3::Y),
        FixedMat4::IDENTITY
    );
}

#[test]
fn perspective_rh_gl_basics() {
    let matrix = FixedMat4::perspective_rh_gl(
        fixed96q32::consts::FRAC_PI_2,
        Fixed::ONE,
        Fixed::ONE,
        Fixed::from_int(100),
    );

    // With a field of view of 90 degrees and an aspect ratio of 1:1 the focal
    // length is one.
    assert!(approx_eq(matrix.x_axis.x, 1.0));
    assert!(approx_eq(matrix.y_axis.y, 1.0));
    assert_eq!(matrix.z_axis.w, Fixed::NEG_ONE);
    assert!(approx_eq(matrix.z_axis.z, -101.0 / 99.0));
    assert!(approx_eq(matrix.w_axis.z, -200.0 / 99.0));

    // A point on the near clipping plane gives `z = -1`.
    let projected = matrix.project_point3(vec3(0, 0, -1));
    assert!(approx_eq(projected.z, -1.0));

    // A point on the far clipping plane gives `z = 1`.
    let projected = matrix.project_point3(vec3(0, 0, -100));
    assert!(approx_eq(projected.z, 1.0));
}

#[test]
fn orthographic_rh_gl_basics() {
    let matrix = FixedMat4::orthographic_rh_gl(
        Fixed::NEG_ONE,
        Fixed::ONE,
        Fixed::NEG_ONE,
        Fixed::ONE,
        Fixed::ONE,
        Fixed::from_int(10),
    );

    // The bounds of the visible area are mapped onto the range `[-1, 1]`.
    assert!(approx_eq_vec3(
        matrix.transform_point3(vec3(1, 1, 0)),
        (1.0, 1.0, -11.0 / 9.0)
    ));
    assert!(approx_eq_vec3(
        matrix.transform_point3(vec3(-1, -1, 0)),
        (-1.0, -1.0, -11.0 / 9.0)
    ));

    // The near and far clipping planes give `z = -1` and `z = 1`.
    assert!(approx_eq(matrix.transform_point3(vec3(0, 0, -1)).z, -1.0));
    assert!(approx_eq(matrix.transform_point3(vec3(0, 0, -10)).z, 1.0));

    // The near and far clipping planes give `w = 1`, so the projection
    // matches the transformation.
    let projected = matrix.project_point3(vec3(0, 0, 0));
    assert!(approx_eq(projected.z, -11.0 / 9.0));
}

#[test]
fn finite_and_nan_checks() {
    let matrix = FixedMat4::IDENTITY;
    assert!(matrix.is_finite());
    assert!(!matrix.is_nan());
}

#[test]
fn debug_and_display_formats() {
    let matrix = FixedMat4::IDENTITY;
    assert_eq!(
        format!("{matrix:?}"),
        "FixedMat4(FixedVec4(1, 0, 0, 0), FixedVec4(0, 1, 0, 0), \
         FixedVec4(0, 0, 1, 0), FixedVec4(0, 0, 0, 1))"
    );
    assert_eq!(
        format!("{matrix}"),
        "(1, 0, 0, 0)\n(0, 1, 0, 0)\n(0, 0, 1, 0)\n(0, 0, 0, 1)"
    );
}

#[test]
fn operator_multiplies_matrices() {
    let left = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );
    let right = FixedMat4::from_cols(
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
        vec4(17, 18, 19, 20),
    );

    let product = left * right;
    assert_eq!(product, left.mul_mat(&right));

    // The first column of the product is the result of applying the left
    // matrix to the first column of the right one.
    assert_eq!(product.x_axis, left.mul_vec(right.x_axis));

    // The product of a rotation by 90 degrees with itself gives a rotation by
    // 180 degrees.

    let rotation = FixedMat4::from_rotation_z(fixed96q32::consts::FRAC_PI_2);
    let twice = rotation * rotation;
    assert!(approx_eq_vec4(
        twice.mul_vec(FixedVec4::X),
        (-1.0, 0.0, 0.0, 0.0)
    ));
}

#[test]
fn operator_multiplies_by_vector_and_scalar() {
    let matrix = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );

    let vector: FixedVec4 = matrix * vec4(1, 1, 1, 1);
    assert!(approx_eq_vec4(vector, (28.0, 32.0, 36.0, 40.0)));

    let scaled = matrix * Fixed::from_int(2);
    assert_eq!(scaled, matrix.mul_scalar(Fixed::from_int(2)));

    let divided = scaled / Fixed::from_int(2);
    assert_eq!(divided, matrix);
}

#[test]
fn add_and_sub_operators() {
    let left = FixedMat4::from_cols(
        vec4(1, 2, 3, 4),
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
    );
    let right = FixedMat4::from_cols(
        vec4(5, 6, 7, 8),
        vec4(9, 10, 11, 12),
        vec4(13, 14, 15, 16),
        vec4(17, 18, 19, 20),
    );

    assert_eq!(left + right, left.add(&right));
    assert_eq!(right - left, right.sub(&left));

    let mut accumulator = left;
    accumulator += right;
    assert_eq!(accumulator, left + right);

    accumulator -= right;
    assert_eq!(accumulator, left);

    let mut scaled = left;
    scaled *= Fixed::from_int(2);
    assert_eq!(scaled, left * Fixed::from_int(2));

    scaled /= Fixed::from_int(2);
    assert_eq!(scaled, left);
}
