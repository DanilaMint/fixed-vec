//! Integration tests for the 2x2 matrix.

use fixed_vec::{Fixed, FixedMat2, FixedVec2};

/// The tolerance used to compare the floating point values.
const TOLERANCE: f64 = 1e-6;

/// Returns `true` if the value differs from the expected one by no more than
/// the tolerance.
fn approx_eq(actual: Fixed, expected: f64) -> bool {
    (actual.to_f64() - expected).abs() <= TOLERANCE
}

/// Returns `true` if both components of the vector are close to the expected ones.
fn approx_eq_vec(actual: FixedVec2, expected: (f64, f64)) -> bool {
    approx_eq(actual.x, expected.0) && approx_eq(actual.y, expected.1)
}

#[test]
fn identity_and_zero() {
    assert_eq!(
        FixedMat2::IDENTITY.x_axis,
        FixedVec2::new(Fixed::ONE, Fixed::ZERO)
    );
    assert_eq!(
        FixedMat2::IDENTITY.y_axis,
        FixedVec2::new(Fixed::ZERO, Fixed::ONE)
    );
    assert_eq!(FixedMat2::IDENTITY.determinant(), Fixed::ONE);

    assert_eq!(FixedMat2::ZERO.x_axis, FixedVec2::ZERO);
    assert_eq!(FixedMat2::ZERO.y_axis, FixedVec2::ZERO);
    assert_eq!(FixedMat2::ZERO.determinant(), Fixed::ZERO);

    // Like in glam, the default matrix is the identity one.
    assert_eq!(FixedMat2::default(), FixedMat2::IDENTITY);
}

#[test]
fn from_cols_and_to_cols_array() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );

    assert_eq!(
        matrix.to_cols_array(),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ]
    );
    assert_eq!(FixedMat2::from_cols_array(&matrix.to_cols_array()), matrix);
    assert_eq!(
        matrix.to_cols(),
        (
            FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
            FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
        )
    );
}

#[test]
fn from_cols_array_2d_reads_columns() {
    let matrix = FixedMat2::from_cols_array_2d(&[
        [Fixed::from_int(1), Fixed::from_int(2)],
        [Fixed::from_int(3), Fixed::from_int(4)],
    ]);

    // The first inner array is the first column and the second one is the second
    // column.
    assert_eq!(
        matrix.x_axis,
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2))
    );
    assert_eq!(
        matrix.y_axis,
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4))
    );

    // The two dimensional array is stored in column-major order, so
    // `to_cols_array_2d` returns the columns of the matrix.
    assert_eq!(
        matrix.to_cols_array_2d(),
        [
            [Fixed::from_int(1), Fixed::from_int(2)],
            [Fixed::from_int(3), Fixed::from_int(4)],
        ]
    );
    assert_eq!(
        FixedMat2::from_cols_array_2d(&matrix.to_cols_array_2d()),
        matrix
    );
}

#[test]
fn from_diagonal() {
    let matrix = FixedMat2::from_diagonal(FixedVec2::new(Fixed::from_int(2), Fixed::from_int(3)));

    assert_eq!(
        matrix.x_axis,
        FixedVec2::new(Fixed::from_int(2), Fixed::ZERO)
    );
    assert_eq!(
        matrix.y_axis,
        FixedVec2::new(Fixed::ZERO, Fixed::from_int(3))
    );
    assert!(approx_eq(matrix.determinant(), 6.0));
}

#[test]
fn from_angle_rotates_by_ninety_degrees() {
    let matrix = FixedMat2::from_angle(fixed96q32::consts::FRAC_PI_2);

    assert!(approx_eq_vec(matrix * FixedVec2::X, (0.0, 1.0)));
    assert!(approx_eq_vec(matrix * FixedVec2::Y, (-1.0, 0.0)));
    assert!(approx_eq(matrix.determinant(), 1.0));

    let zero = FixedMat2::from_angle(Fixed::ZERO);
    assert!(approx_eq_vec(zero * FixedVec2::X, (1.0, 0.0)));
    assert!(approx_eq_vec(zero * FixedVec2::Y, (0.0, 1.0)));
}

#[test]
fn from_scale_angle() {
    let matrix = FixedMat2::from_scale_angle(
        FixedVec2::new(Fixed::from_int(2), Fixed::from_int(3)),
        fixed96q32::consts::FRAC_PI_2,
    );

    assert!(approx_eq_vec(matrix * FixedVec2::X, (0.0, 2.0)));
    assert!(approx_eq_vec(matrix * FixedVec2::Y, (-3.0, 0.0)));
    assert!(approx_eq(matrix.determinant(), 6.0));
}

#[test]
fn determinant_of_singular_matrix_is_zero() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(2), Fixed::from_int(4)),
    );

    assert_eq!(matrix.determinant(), Fixed::ZERO);
    assert!(matrix.inverse().is_none());
}

#[test]
fn inverse_of_regular_matrix() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(2), Fixed::from_int(1)),
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(3)),
    );

    let inverse = matrix.inverse().expect("the matrix is not singular");

    let product = matrix.mul_mat(&inverse);
    assert!(approx_eq(product.x_axis.x, 1.0));
    assert!(approx_eq(product.x_axis.y, 0.0));
    assert!(approx_eq(product.y_axis.x, 0.0));
    assert!(approx_eq(product.y_axis.y, 1.0));

    let product = inverse.mul_mat(&matrix);
    assert!(approx_eq(product.x_axis.x, 1.0));
    assert!(approx_eq(product.x_axis.y, 0.0));
    assert!(approx_eq(product.y_axis.x, 0.0));
    assert!(approx_eq(product.y_axis.y, 1.0));
}

#[test]
fn transpose() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );

    let transposed = matrix.transpose();

    // The matrix `[[1, 3], [2, 4]]` is transposed into `[[1, 2], [3, 4]]`.
    assert_eq!(
        transposed.x_axis,
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(3))
    );
    assert_eq!(
        transposed.y_axis,
        FixedVec2::new(Fixed::from_int(2), Fixed::from_int(4))
    );
    assert_eq!(transposed.transpose(), matrix);
    assert_eq!(transposed.determinant(), matrix.determinant());
}

#[test]
fn mul_mat_and_mul_vec() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );

    // The matrix `[[1, 3], [2, 4]]` multiplied by the vector `(1, 1)`.
    assert!(approx_eq_vec(
        matrix.mul_vec(FixedVec2::new(Fixed::ONE, Fixed::ONE)),
        (4.0, 6.0)
    ));

    assert_eq!(matrix.mul_mat(&FixedMat2::IDENTITY), matrix);
    assert_eq!(FixedMat2::IDENTITY.mul_mat(&matrix), matrix);

    // Two rotations by 90 degrees give a rotation by 180 degrees.
    let rotation = FixedMat2::from_angle(fixed96q32::consts::FRAC_PI_2);
    let twice = rotation.mul_mat(&rotation);
    assert!(approx_eq_vec(twice * FixedVec2::X, (-1.0, 0.0)));
    assert!(approx_eq_vec(twice * FixedVec2::Y, (0.0, -1.0)));
}

#[test]
fn component_wise_operations() {
    let left = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );
    let right = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec2::new(Fixed::from_int(7), Fixed::from_int(8)),
    );

    let sum = left.add(&right);
    assert_eq!(
        sum.to_cols_array(),
        [
            Fixed::from_int(6),
            Fixed::from_int(8),
            Fixed::from_int(10),
            Fixed::from_int(12),
        ]
    );

    let difference = right.sub(&left);
    assert_eq!(
        difference.to_cols_array(),
        [
            Fixed::from_int(4),
            Fixed::from_int(4),
            Fixed::from_int(4),
            Fixed::from_int(4),
        ]
    );

    let product = left.mul(&right);
    assert_eq!(
        product.to_cols_array(),
        [
            Fixed::from_int(5),
            Fixed::from_int(12),
            Fixed::from_int(21),
            Fixed::from_int(32),
        ]
    );

    let dividend = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec2::new(Fixed::from_int(7), Fixed::from_int(8)),
    );
    let divisor = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(5), Fixed::from_int(3)),
        FixedVec2::new(Fixed::from_int(7), Fixed::from_int(2)),
    );

    let quotient = dividend.div(&divisor);
    assert_eq!(
        quotient.to_cols_array(),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(1),
            Fixed::from_int(4),
        ]
    );

    // A division by zero gives zero instead of an error.
    let zero = FixedMat2::ZERO;
    assert_eq!(right.div(&zero), zero);
}

#[test]
fn scalar_operations() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(-2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(-4)),
    );

    let scaled = matrix.mul_scalar(Fixed::from_int(3));
    assert_eq!(
        scaled.to_cols_array(),
        [
            Fixed::from_int(3),
            Fixed::from_int(-6),
            Fixed::from_int(9),
            Fixed::from_int(-12),
        ]
    );

    let divided = scaled.div_scalar(Fixed::from_int(3));
    assert_eq!(divided, matrix);

    // A division by zero gives the zero matrix instead of an error.
    assert_eq!(matrix.div_scalar(Fixed::ZERO), FixedMat2::ZERO);
}

#[test]
fn abs_of_matrix() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(-1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(-3), Fixed::from_int(4)),
    );

    assert_eq!(
        matrix.abs().to_cols_array(),
        [
            Fixed::from_int(1),
            Fixed::from_int(2),
            Fixed::from_int(3),
            Fixed::from_int(4),
        ]
    );
}

#[test]
fn finite_and_nan_checks() {
    let matrix = FixedMat2::IDENTITY;
    assert!(matrix.is_finite());
    assert!(!matrix.is_nan());
}

#[test]
fn debug_and_display_formats() {
    let matrix = FixedMat2::IDENTITY;
    assert_eq!(
        format!("{matrix:?}"),
        "FixedMat2(FixedVec2(1, 0), FixedVec2(0, 1))"
    );
    assert_eq!(format!("{matrix}"), "(1, 0)\n(0, 1)");
}

#[test]
fn operator_multiplies_matrices() {
    let left = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );
    let right = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec2::new(Fixed::from_int(7), Fixed::from_int(8)),
    );

    // The matrix `[[1, 3], [2, 4]]` multiplied by `[[5, 7], [6, 8]]`.
    let product = left * right;
    assert_eq!(
        product.to_cols_array(),
        [
            Fixed::from_int(23),
            Fixed::from_int(34),
            Fixed::from_int(31),
            Fixed::from_int(46),
        ]
    );
    assert_eq!(product, left.mul_mat(&right));
}

#[test]
fn operator_multiplies_by_vector_and_scalar() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );

    let vector: FixedVec2 = matrix * FixedVec2::new(Fixed::ONE, Fixed::ONE);
    assert!(approx_eq_vec(vector, (4.0, 6.0)));

    let scaled = matrix * Fixed::from_int(2);
    assert_eq!(scaled, matrix.mul_scalar(Fixed::from_int(2)));

    let divided = scaled / Fixed::from_int(2);
    assert_eq!(divided, matrix);
}

#[test]
fn add_and_sub_operators() {
    let left = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(1), Fixed::from_int(2)),
        FixedVec2::new(Fixed::from_int(3), Fixed::from_int(4)),
    );
    let right = FixedMat2::from_cols(
        FixedVec2::new(Fixed::from_int(5), Fixed::from_int(6)),
        FixedVec2::new(Fixed::from_int(7), Fixed::from_int(8)),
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
