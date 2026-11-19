//! Integration tests for the `FixedQuat` type.

use fixed_vec::{Fixed, FixedEulerRot, FixedMat3, FixedQuat, FixedVec3, FixedVec4};

/// Tolerance used when comparing values obtained via trigonometry.
const TOLERANCE: f64 = 1e-6;

/// Creates a fixed-point number from a floating-point value.
fn fixed(value: f64) -> Fixed {
    Fixed::from_f64(value)
}

/// Checks that a value differs from the expected one by at most the tolerance.
fn assert_close(actual: Fixed, expected: f64) {
    let difference = (actual.to_f64() - expected).abs();
    assert!(
        difference < TOLERANCE,
        "expected {expected}, got {}",
        actual.to_f64()
    );
}

/// Checks that a vector matches the expected one within the tolerance.
fn assert_vec_close(actual: FixedVec3, expected: (f64, f64, f64)) {
    assert_close(actual.x, expected.0);
    assert_close(actual.y, expected.1);
    assert_close(actual.z, expected.2);
}

/// Checks that two quaternions match within the tolerance.
fn assert_quat_close(actual: FixedQuat, expected: FixedQuat) {
    assert_close(actual.x, expected.x.to_f64());
    assert_close(actual.y, expected.y.to_f64());
    assert_close(actual.z, expected.z.to_f64());
    assert_close(actual.w, expected.w.to_f64());
}

#[test]
fn identity_keeps_vector_unchanged() {
    let vector = FixedVec3::new(fixed(1.0), fixed(2.0), fixed(3.0));

    let rotated = FixedQuat::IDENTITY.mul_vec3(vector);

    assert!(rotated.x == vector.x);
    assert!(rotated.y == vector.y);
    assert!(rotated.z == vector.z);
    assert!(FixedQuat::IDENTITY * vector == rotated);
}

#[test]
fn rotation_z_by_ninety_degrees() {
    let rotation = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));

    let rotated = rotation.mul_vec3(FixedVec3::X);

    assert_vec_close(rotated, (0.0, 1.0, 0.0));
}

#[test]
fn rotation_by_quarter_turn_around_each_axis() {
    let angle = fixed(std::f64::consts::FRAC_PI_2);

    assert_vec_close(
        FixedQuat::from_rotation_x(angle).mul_vec3(FixedVec3::Y),
        (0.0, 0.0, 1.0),
    );
    assert_vec_close(
        FixedQuat::from_rotation_y(angle).mul_vec3(FixedVec3::Z),
        (1.0, 0.0, 0.0),
    );
    assert_vec_close(
        FixedQuat::from_rotation_z(angle).mul_vec3(FixedVec3::X),
        (0.0, 1.0, 0.0),
    );
}

#[test]
fn normalization_and_near_identity() {
    let rotation = FixedQuat::from_rotation_z(fixed(0.7));

    let normalized = rotation.normalize();

    assert_close(normalized.length(), 1.0);
    assert_quat_close(normalized, rotation);
    assert!(FixedQuat::IDENTITY.is_near_identity());
    assert!(!rotation.is_near_identity());
    assert!(FixedQuat::IDENTITY.try_normalize().is_some());
    assert!(FixedQuat::default().try_normalize().is_none());
    assert!(FixedQuat::default().normalize_or_zero().w.is_zero());
    assert!(FixedQuat::default().normalize_or(FixedQuat::IDENTITY).w == Fixed::ONE);
    assert!(FixedQuat::IDENTITY.normalize().w == Fixed::ONE);
    assert!(rotation.is_finite());
    assert!(!rotation.is_nan());
}

#[test]
fn conjugate_and_inverse_restore_vector() {
    let axis = FixedVec3::new(fixed(0.3), fixed(0.5), fixed(0.8));
    let rotation = FixedQuat::from_axis_angle(axis, fixed(1.1));
    let vector = FixedVec3::new(fixed(1.0), fixed(-2.0), fixed(0.5));

    let rotated = rotation.mul_vec3(vector);
    let restored = rotation.inverse().mul_vec3(rotated);

    assert_vec_close(restored, (1.0, -2.0, 0.5));

    let conjugate = rotation.conjugate();
    assert_close(conjugate.x, -rotation.x.to_f64());
    assert_close(conjugate.y, -rotation.y.to_f64());
    assert_close(conjugate.z, -rotation.z.to_f64());
    assert_close(conjugate.w, rotation.w.to_f64());
    assert_quat_close(rotation.inverse(), conjugate);
}

#[test]
fn axis_angle_and_scaled_axis() {
    let angle = fixed(1.0);
    let rotation = FixedQuat::from_axis_angle(FixedVec3::Z, angle);

    let (axis, recovered_angle) = rotation.to_axis_angle();

    assert_vec_close(axis, (0.0, 0.0, 1.0));
    assert_close(recovered_angle, 1.0);

    let scaled = rotation.to_scaled_axis();
    assert_vec_close(scaled, (0.0, 0.0, 1.0));

    let restored = FixedQuat::from_scaled_axis(scaled);
    assert_quat_close(restored, rotation);

    let (identity_axis, identity_angle) = FixedQuat::IDENTITY.to_axis_angle();
    assert_vec_close(identity_axis, (1.0, 0.0, 0.0));
    assert_close(identity_angle, 0.0);
}

#[test]
fn mul_quat_composes_rotations() {
    let rotation_z = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));
    let rotation_x = FixedQuat::from_rotation_x(fixed(std::f64::consts::FRAC_PI_2));

    let composed = rotation_z.mul_quat(rotation_x);
    let stepwise = rotation_z.mul_vec3(rotation_x.mul_vec3(FixedVec3::Y));

    assert_vec_close(
        composed.mul_vec3(FixedVec3::Y),
        (
            stepwise.x.to_f64(),
            stepwise.y.to_f64(),
            stepwise.z.to_f64(),
        ),
    );

    let product = rotation_z * rotation_x;
    assert_quat_close(product, composed);
}

#[test]
fn slerp_moves_along_the_arc() {
    let start = FixedQuat::from_rotation_z(fixed(0.0));
    let end = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));

    let middle = start.slerp(end, fixed(0.5));

    assert_close(start.angle_between(middle), std::f64::consts::FRAC_PI_4);
    assert_close(middle.angle_between(end), std::f64::consts::FRAC_PI_4);
    assert_close(middle.to_rotation_z(), std::f64::consts::FRAC_PI_4);
    assert_close(middle.length(), 1.0);

    let start = start.slerp(end, fixed(0.0));
    assert_quat_close(start, FixedQuat::from_rotation_z(fixed(0.0)));

    let end = start.slerp(end, fixed(1.0));
    assert_close(end.to_rotation_z(), std::f64::consts::FRAC_PI_2);
}

#[test]
fn angle_between_returns_rotation_angle() {
    let identity = FixedQuat::IDENTITY;
    let quarter = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));

    assert_close(identity.angle_between(quarter), std::f64::consts::FRAC_PI_2);
    assert_close(quarter.angle_between(identity), std::f64::consts::FRAC_PI_2);
    assert_close(identity.angle_between(identity), 0.0);
}

#[test]
fn lerp_interpolates_linearly() {
    let start = FixedQuat::from_rotation_z(fixed(0.0));
    let end = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));

    let middle = start.lerp(end, fixed(0.5));

    assert_close(middle.to_rotation_z(), std::f64::consts::FRAC_PI_4);
    assert_close(middle.length(), 1.0);

    let start = start.lerp(end, fixed(0.0));
    assert_close(start.to_rotation_z(), 0.0);
}

#[test]
fn euler_angles_round_trip() {
    let angles = (fixed(0.3), fixed(0.5), fixed(-0.7));
    let orders = [
        FixedEulerRot::XYZ,
        FixedEulerRot::XZY,
        FixedEulerRot::YXZ,
        FixedEulerRot::YZX,
        FixedEulerRot::ZXY,
        FixedEulerRot::ZYX,
    ];

    for order in orders {
        let rotation = FixedQuat::from_euler(angles.0, angles.1, angles.2, order);
        let euler = rotation.to_euler(order);

        assert_close(euler.x, angles.0.to_f64());
        assert_close(euler.y, angles.1.to_f64());
        assert_close(euler.z, angles.2.to_f64());
    }
}

#[test]
fn euler_single_axis_matches_axis_rotations() {
    let angle = fixed(0.4);

    let rotation = FixedQuat::from_euler(angle, Fixed::ZERO, Fixed::ZERO, FixedEulerRot::XYZ);
    assert_quat_close(rotation, FixedQuat::from_rotation_x(angle));

    let rotation = FixedQuat::from_euler(angle, Fixed::ZERO, Fixed::ZERO, FixedEulerRot::ZXY);
    assert_quat_close(rotation, FixedQuat::from_rotation_z(angle));
}

#[test]
fn from_rotation_arc_builds_shortest_arc() {
    let rotation = FixedQuat::from_rotation_arc(FixedVec3::X, FixedVec3::Y);

    assert_vec_close(rotation.mul_vec3(FixedVec3::X), (0.0, 1.0, 0.0));

    let opposite = FixedQuat::from_rotation_arc(FixedVec3::X, FixedVec3::NEG_X);

    assert_vec_close(opposite.mul_vec3(FixedVec3::X), (-1.0, 0.0, 0.0));
}

#[test]
fn traits_are_implemented() {
    let rotation = FixedQuat::from_rotation_z(fixed(0.5));
    let other = FixedQuat::from_rotation_x(fixed(0.25));

    let mut product = rotation;
    product *= other;
    assert_quat_close(product, rotation.mul_quat(other));

    let scaled = rotation * fixed(2.0);
    assert_close(scaled.w, rotation.w.to_f64() * 2.0);

    let sum = rotation + other;
    assert_close(sum.x, rotation.x.to_f64() + other.x.to_f64());
    assert_close(sum.w, rotation.w.to_f64() + other.w.to_f64());

    let difference = rotation - other;
    assert_close(difference.y, rotation.y.to_f64() - other.y.to_f64());

    let negated = -rotation;
    assert_close(negated.w, -rotation.w.to_f64());

    let total: FixedQuat = [rotation, other].into_iter().sum();
    assert_quat_close(total, rotation + other);

    let composed: FixedQuat = [rotation, other].into_iter().product();
    assert_quat_close(composed, rotation.mul_quat(other));

    let from_array: FixedQuat = [rotation.x, rotation.y, rotation.z, rotation.w].into();
    assert_quat_close(from_array, rotation);

    let array: [Fixed; 4] = rotation.into();
    assert!(array[0] == rotation.x && array[3] == rotation.w);

    let from_tuple: FixedQuat = (rotation.x, rotation.y, rotation.z, rotation.w).into();
    assert_quat_close(from_tuple, rotation);

    let collected: Vec<Fixed> = rotation.into_iter().collect();
    assert!(collected.len() == 4);
    assert!(collected[0] == rotation.x);
    assert!(collected[3] == rotation.w);

    let borrowed: Vec<&Fixed> = (&rotation).into_iter().collect();
    assert!(borrowed.len() == 4);
    assert!(*borrowed[2] == rotation.z);
}

#[test]
fn from_mat3_restores_axis_rotation() {
    let angle = fixed(std::f64::consts::FRAC_PI_2);
    let matrix = FixedMat3::from_rotation_z(angle);
    let quat = FixedQuat::from_mat3(&matrix);

    assert_close(quat.to_rotation_z(), std::f64::consts::FRAC_PI_2);
    assert_close(quat.length(), 1.0);
    assert_vec_close(quat.mul_vec3(FixedVec3::X), (0.0, 1.0, 0.0));

    let matrix = FixedMat3::from_rotation_z(Fixed::from_parts(0, 2_147_483_648));
    let quat = FixedQuat::from_mat3(&matrix);

    assert_close(quat.to_rotation_z(), 0.5);
}

#[test]
fn quaternion_multiplies_vectors() {
    let rotation = FixedQuat::from_rotation_z(fixed(std::f64::consts::FRAC_PI_2));
    let vector = FixedVec3::new(fixed(1.0), fixed(0.0), fixed(0.0));

    assert_vec_close(rotation * vector, (0.0, 1.0, 0.0));

    let vector4 = FixedVec4::new(fixed(1.0), fixed(0.0), fixed(0.0), fixed(7.0));
    let rotated4 = rotation * vector4;

    assert_vec_close(
        FixedVec3::new(rotated4.x, rotated4.y, rotated4.z),
        (0.0, 1.0, 0.0),
    );
    assert!(rotated4.w == fixed(7.0));
}
