//! Интеграционные тесты обратных преобразований: из типов текущего крейта
//! в типы библиотеки `bevy_math` (реэкспорты `glam`).
//!
//! Значения типа [`Fixed`] всегда помещаются в `f32` и `f64`, но теряют часть
//! точности: у `Fixed` 32 дробных бита, а у `f32` — 24-битная мантисса.
//! Поэтому для значений, точно представимых в `f32` (например `1.5` или
//! `-2.25`), ожидается точное равенство, а для произвольных значений —
//! сравнение с допуском.

#![cfg(feature = "bevymath")]

use fixed_vec::{
    Fixed, FixedAffine3A, FixedMat2, FixedMat3, FixedMat4, FixedQuat, FixedVec2, FixedVec3,
    FixedVec4,
};

/// Допуск, используемый при сравнении значений с плавающей точкой.
const TOLERANCE: f64 = 1e-6;

/// Создаёт значение типа [`Fixed`] из числа с плавающей точкой.
fn fixed(value: f64) -> Fixed {
    Fixed::try_from(value).unwrap()
}

/// Проверяет, что значение типа `f32` отличается от ожидаемого не больше чем
/// на допуск.
fn assert_f32_close(actual: f32, expected: f32) {
    let difference = (f64::from(actual) - f64::from(expected)).abs();
    assert!(difference < TOLERANCE, "expected {expected}, got {actual}");
}

/// Проверяет, что значение типа `f64` отличается от ожидаемого не больше чем
/// на допуск.
fn assert_f64_close(actual: f64, expected: f64) {
    let difference = (actual - expected).abs();
    assert!(difference < TOLERANCE, "expected {expected}, got {actual}");
}

/// Проверяет, что все компоненты массива типа `f32` совпадают с ожидаемыми в
/// пределах допуска.
fn assert_f32_array_close(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len());
    for (value, reference) in actual.iter().zip(expected.iter()) {
        assert_f32_close(*value, *reference);
    }
}

/// Проверяет, что все компоненты массива типа `f64` совпадают с ожидаемыми в
/// пределах допуска.
fn assert_f64_array_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (value, reference) in actual.iter().zip(expected.iter()) {
        assert_f64_close(*value, *reference);
    }
}

#[test]
fn the_float_vectors_are_converted_back_into_the_bevymath_ones() {
    let vector = FixedVec2::new(fixed(-2.25), fixed(8.0));
    let converted = bevymath::Vec2::from(vector);
    assert_eq!(converted.x, -2.25);
    assert_eq!(converted.y, 8.0);

    let vector = FixedVec3::new(fixed(1.5), fixed(-2.25), fixed(3.75));
    let converted = bevymath::Vec3::from(vector);
    assert_eq!(converted.x, 1.5);
    assert_eq!(converted.y, -2.25);
    assert_eq!(converted.z, 3.75);

    let converted = bevymath::Vec3A::from(vector);
    assert_eq!(converted.x, 1.5);
    assert_eq!(converted.y, -2.25);
    assert_eq!(converted.z, 3.75);

    let vector = FixedVec4::new(fixed(1.0), fixed(2.0), fixed(3.0), fixed(4.0));
    let converted = bevymath::Vec4::from(vector);
    assert_eq!(converted.x, 1.0);
    assert_eq!(converted.y, 2.0);
    assert_eq!(converted.z, 3.0);
    assert_eq!(converted.w, 4.0);
}

#[test]
fn the_double_precision_vectors_are_converted_back_into_the_bevymath_ones() {
    let vector = FixedVec2::new(fixed(-0.25), fixed(8.0));
    let converted = bevymath::DVec2::from(vector);
    assert_eq!(converted.x, -0.25);
    assert_eq!(converted.y, 8.0);

    let vector = FixedVec3::new(fixed(1.5), fixed(-2.25), fixed(3.75));
    let converted = bevymath::DVec3::from(vector);
    assert_eq!(converted.x, 1.5);
    assert_eq!(converted.y, -2.25);
    assert_eq!(converted.z, 3.75);

    let vector = FixedVec4::new(fixed(1.0), fixed(2.0), fixed(3.0), fixed(4.0));
    let converted = bevymath::DVec4::from(vector);
    assert_eq!(converted.x, 1.0);
    assert_eq!(converted.y, 2.0);
    assert_eq!(converted.z, 3.0);
    assert_eq!(converted.w, 4.0);
}

#[test]
fn the_arbitrary_vectors_are_converted_back_within_the_tolerance() {
    let vector = FixedVec3::new(fixed(0.1), fixed(-0.2), fixed(0.3));
    let converted = bevymath::Vec3::from(vector);
    assert_f32_close(converted.x, 0.1);
    assert_f32_close(converted.y, -0.2);
    assert_f32_close(converted.z, 0.3);

    let converted = bevymath::DVec3::from(vector);
    assert_f64_close(converted.x, 0.1);
    assert_f64_close(converted.y, -0.2);
    assert_f64_close(converted.z, 0.3);
}

#[test]
fn the_two_by_two_matrix_is_converted_back_into_the_bevymath_one() {
    let matrix = FixedMat2::from_cols(
        FixedVec2::new(fixed(1.5), fixed(-2.25)),
        FixedVec2::new(fixed(3.75), fixed(0.5)),
    );

    let converted = bevymath::Mat2::from(matrix);
    assert_f32_array_close(&converted.to_cols_array(), &[1.5, -2.25, 3.75, 0.5]);

    let converted = bevymath::DMat2::from(matrix);
    assert_f64_array_close(&converted.to_cols_array(), &[1.5, -2.25, 3.75, 0.5]);
}

#[test]
fn the_three_by_three_matrix_is_converted_back_into_the_bevymath_one() {
    let matrix = FixedMat3::from_cols(
        FixedVec3::new(fixed(1.5), fixed(-2.25), fixed(3.75)),
        FixedVec3::new(fixed(0.5), fixed(1.0), fixed(-1.0)),
        FixedVec3::new(fixed(2.0), fixed(-3.0), fixed(4.0)),
    );

    let expected = [
        1.5f32, -2.25, 3.75, //
        0.5, 1.0, -1.0, //
        2.0, -3.0, 4.0,
    ];

    let converted = bevymath::Mat3::from(matrix);
    assert_f32_array_close(&converted.to_cols_array(), &expected);

    let converted = bevymath::Mat3A::from(matrix);
    assert_f32_array_close(&converted.to_cols_array(), &expected);

    let converted = bevymath::DMat3::from(matrix);
    assert_f64_array_close(&converted.to_cols_array(), &expected.map(f64::from));
}

#[test]
fn the_four_by_four_matrix_is_converted_back_into_the_bevymath_one() {
    let matrix = FixedMat4::from_cols(
        FixedVec4::new(fixed(1.5), fixed(-2.25), fixed(3.75), fixed(0.5)),
        FixedVec4::new(fixed(1.0), fixed(0.0), fixed(0.0), fixed(0.0)),
        FixedVec4::new(fixed(0.0), fixed(1.0), fixed(0.0), fixed(0.0)),
        FixedVec4::new(fixed(0.0), fixed(0.0), fixed(1.0), fixed(0.0)),
    );

    let expected = [
        1.5f32, -2.25, 3.75, 0.5, //
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0,
    ];

    let converted = bevymath::Mat4::from(matrix);
    assert_f32_array_close(&converted.to_cols_array(), &expected);

    let converted = bevymath::DMat4::from(matrix);
    assert_f64_array_close(&converted.to_cols_array(), &expected.map(f64::from));
}

#[test]
fn the_quaternion_is_converted_back_into_the_bevymath_one() {
    let quaternion = FixedQuat::from_xyzw(fixed(0.5), fixed(-0.5), fixed(0.5), fixed(0.5));

    let converted = bevymath::Quat::from(quaternion);
    assert_eq!(converted.x, 0.5);
    assert_eq!(converted.y, -0.5);
    assert_eq!(converted.z, 0.5);
    assert_eq!(converted.w, 0.5);

    let converted = bevymath::DQuat::from(quaternion);
    assert_eq!(converted.x, 0.5);
    assert_eq!(converted.y, -0.5);
    assert_eq!(converted.z, 0.5);
    assert_eq!(converted.w, 0.5);
}

#[test]
fn the_affine_transform_is_converted_back_into_the_bevymath_one() {
    let transform = FixedAffine3A {
        matrix3: FixedMat3::IDENTITY,
        translation: FixedVec3::new(fixed(1.5), fixed(-2.25), fixed(3.75)),
    };

    let converted = bevymath::Affine3::from(transform);
    assert_eq!(converted.translation.x, 1.5);
    assert_eq!(converted.translation.y, -2.25);
    assert_eq!(converted.translation.z, 3.75);
    assert_f32_array_close(
        &converted.matrix3.to_cols_array(),
        &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    );

    let converted = bevymath::Affine3A::from(transform);
    assert_eq!(converted.translation.x, 1.5);
    assert_eq!(converted.translation.y, -2.25);
    assert_eq!(converted.translation.z, 3.75);

    let converted = bevymath::DAffine3::from(transform);
    assert_eq!(converted.translation.x, 1.5);
    assert_eq!(converted.translation.y, -2.25);
    assert_eq!(converted.translation.z, 3.75);
}

#[test]
fn the_vector_survives_the_round_trip_within_the_tolerance() {
    let original = bevymath::Vec3::new(0.1, -0.25, 0.3);

    let fixed = FixedVec3::try_from(original).unwrap();
    let converted = bevymath::Vec3::from(fixed);

    assert_f32_close(converted.x, original.x);
    assert_f32_close(converted.y, original.y);
    assert_f32_close(converted.z, original.z);
}

#[test]
fn the_double_precision_vector_survives_the_round_trip_within_the_tolerance() {
    let original = bevymath::DVec3::new(0.1, -0.25, 0.3);

    let fixed = FixedVec3::try_from(original).unwrap();
    let converted = bevymath::DVec3::from(fixed);

    assert_f64_close(converted.x, original.x);
    assert_f64_close(converted.y, original.y);
    assert_f64_close(converted.z, original.z);
}

#[test]
fn the_matrix_survives_the_round_trip_within_the_tolerance() {
    let original = bevymath::Mat3::from_cols(
        bevymath::Vec3::new(0.1, -0.2, 0.3),
        bevymath::Vec3::new(0.4, 0.5, -0.6),
        bevymath::Vec3::new(0.7, -0.8, 0.9),
    );

    let fixed = FixedMat3::try_from(original).unwrap();
    let converted = bevymath::Mat3::from(fixed);

    assert_f32_array_close(&converted.to_cols_array(), &original.to_cols_array());
}
