//! Интеграционные тесты преобразований из типов библиотеки `bevy_math`
//! (реэкспортов `glam`) в типы текущего крейта.

#![cfg(feature = "bevymath")]

use fixed_vec::{
    ConversionError, Fixed, FixedAffine3A, FixedMat2, FixedMat3, FixedMat4, FixedQuat, FixedVec2,
    FixedVec3, FixedVec4,
};

/// Допуск, используемый при сравнении значений с плавающей точкой.
const TOLERANCE: f64 = 1e-6;

/// Проверяет, что значение отличается от ожидаемого не больше чем на допуск.
fn assert_close(actual: Fixed, expected: f64) {
    let difference = (actual.to_f64() - expected).abs();
    assert!(
        difference < TOLERANCE,
        "expected {expected}, got {}",
        actual.to_f64()
    );
}

/// Проверяет, что вектор совпадает с ожидаемым в пределах допуска.
fn assert_vec2_close(actual: FixedVec2, expected: (f64, f64)) {
    assert_close(actual.x, expected.0);
    assert_close(actual.y, expected.1);
}

/// Проверяет, что вектор совпадает с ожидаемым в пределах допуска.
fn assert_vec3_close(actual: FixedVec3, expected: (f64, f64, f64)) {
    assert_close(actual.x, expected.0);
    assert_close(actual.y, expected.1);
    assert_close(actual.z, expected.2);
}

/// Проверяет, что вектор совпадает с ожидаемым в пределах допуска.
fn assert_vec4_close(actual: FixedVec4, expected: (f64, f64, f64, f64)) {
    assert_close(actual.x, expected.0);
    assert_close(actual.y, expected.1);
    assert_close(actual.z, expected.2);
    assert_close(actual.w, expected.3);
}

/// Проверяет, что все компоненты массива совпадают с ожидаемыми в пределах
/// допуска.
fn assert_array_close(actual: &[Fixed], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (value, reference) in actual.iter().zip(expected.iter()) {
        assert_close(*value, *reference);
    }
}

#[test]
fn the_float_vectors_are_converted_into_the_fixed_point_ones() {
    let vector = FixedVec3::try_from(bevymath::Vec3::new(1.0, -2.0, 3.5)).unwrap();
    assert_vec3_close(vector, (1.0, -2.0, 3.5));

    let vector = FixedVec2::try_from(bevymath::Vec2::new(-0.25, 8.0)).unwrap();
    assert_vec2_close(vector, (-0.25, 8.0));

    let vector = FixedVec4::try_from(bevymath::Vec4::new(1.0, 2.0, 3.0, 4.0)).unwrap();
    assert_vec4_close(vector, (1.0, 2.0, 3.0, 4.0));

    let vector = FixedVec3::try_from(bevymath::Vec3A::new(1.5, -2.5, 3.5)).unwrap();
    assert_vec3_close(vector, (1.5, -2.5, 3.5));
}

#[test]
fn the_double_precision_vectors_are_converted_into_the_fixed_point_ones() {
    let vector = FixedVec3::try_from(bevymath::DVec3::new(1.0, -2.0, 3.5)).unwrap();
    assert_vec3_close(vector, (1.0, -2.0, 3.5));

    let vector = FixedVec2::try_from(bevymath::DVec2::new(-0.25, 8.0)).unwrap();
    assert_vec2_close(vector, (-0.25, 8.0));

    let vector = FixedVec4::try_from(bevymath::DVec4::new(1.0, 2.0, 3.0, 4.0)).unwrap();
    assert_vec4_close(vector, (1.0, 2.0, 3.0, 4.0));
}

#[test]
fn the_signed_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::IVec3::new(-7, 0, 42));
    assert_eq!(vector.x.to_f64(), -7.0);
    assert_eq!(vector.y.to_f64(), 0.0);
    assert_eq!(vector.z.to_f64(), 42.0);

    let vector = FixedVec2::from(bevymath::IVec2::new(-1, 2));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::IVec4::new(-1, -2, -3, -4));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), -2.0);
    assert_eq!(vector.z.to_f64(), -3.0);
    assert_eq!(vector.w.to_f64(), -4.0);
}

#[test]
fn the_unsigned_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::UVec3::new(0, 7, 42));
    assert_eq!(vector.x.to_f64(), 0.0);
    assert_eq!(vector.y.to_f64(), 7.0);
    assert_eq!(vector.z.to_f64(), 42.0);

    let vector = FixedVec2::from(bevymath::UVec2::new(1, 2));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::UVec4::new(1, 2, 3, 4));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);
    assert_eq!(vector.z.to_f64(), 3.0);
    assert_eq!(vector.w.to_f64(), 4.0);
}

#[test]
fn the_eight_bit_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::I8Vec3::new(-128, 0, 127));
    assert_eq!(vector.x.to_f64(), -128.0);
    assert_eq!(vector.y.to_f64(), 0.0);
    assert_eq!(vector.z.to_f64(), 127.0);

    let vector = FixedVec2::from(bevymath::I8Vec2::new(-1, 2));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::I8Vec4::new(-1, -2, -3, -4));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), -2.0);
    assert_eq!(vector.z.to_f64(), -3.0);
    assert_eq!(vector.w.to_f64(), -4.0);

    let vector = FixedVec3::from(bevymath::U8Vec3::new(0, 7, 255));
    assert_eq!(vector.x.to_f64(), 0.0);
    assert_eq!(vector.y.to_f64(), 7.0);
    assert_eq!(vector.z.to_f64(), 255.0);

    let vector = FixedVec2::from(bevymath::U8Vec2::new(1, 2));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::U8Vec4::new(1, 2, 3, 4));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);
    assert_eq!(vector.z.to_f64(), 3.0);
    assert_eq!(vector.w.to_f64(), 4.0);
}

#[test]
fn the_sixteen_bit_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::I16Vec3::new(-32768, 0, 32767));
    assert_eq!(vector.x.to_f64(), -32768.0);
    assert_eq!(vector.y.to_f64(), 0.0);
    assert_eq!(vector.z.to_f64(), 32767.0);

    let vector = FixedVec2::from(bevymath::I16Vec2::new(-1, 2));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::I16Vec4::new(-1, -2, -3, -4));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), -2.0);
    assert_eq!(vector.z.to_f64(), -3.0);
    assert_eq!(vector.w.to_f64(), -4.0);

    let vector = FixedVec3::from(bevymath::U16Vec3::new(0, 1234, 65535));
    assert_eq!(vector.x.to_f64(), 0.0);
    assert_eq!(vector.y.to_f64(), 1234.0);
    assert_eq!(vector.z.to_f64(), 65535.0);

    let vector = FixedVec2::from(bevymath::U16Vec2::new(1, 2));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::U16Vec4::new(1, 2, 3, 4));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);
    assert_eq!(vector.z.to_f64(), 3.0);
    assert_eq!(vector.w.to_f64(), 4.0);
}

#[test]
fn the_sixty_four_bit_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::I64Vec3::new(-1_000_000_007, 0, 1_000_000_007));
    assert_eq!(vector.x.to_f64(), -1_000_000_007.0);
    assert_eq!(vector.y.to_f64(), 0.0);
    assert_eq!(vector.z.to_f64(), 1_000_000_007.0);

    let vector = FixedVec2::from(bevymath::I64Vec2::new(-1, 2));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::I64Vec4::new(-1, -2, -3, -4));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), -2.0);
    assert_eq!(vector.z.to_f64(), -3.0);
    assert_eq!(vector.w.to_f64(), -4.0);

    let vector = FixedVec3::from(bevymath::U64Vec3::new(0, 4_294_967_296, 1_000_000_007));
    assert_eq!(vector.x.to_f64(), 0.0);
    assert_eq!(vector.y.to_f64(), 4_294_967_296.0);
    assert_eq!(vector.z.to_f64(), 1_000_000_007.0);

    let vector = FixedVec2::from(bevymath::U64Vec2::new(1, 2));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::U64Vec4::new(1, 2, 3, 4));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);
    assert_eq!(vector.z.to_f64(), 3.0);
    assert_eq!(vector.w.to_f64(), 4.0);
}

#[test]
fn the_size_integer_vectors_are_converted_exactly() {
    let vector = FixedVec3::from(bevymath::ISizeVec3::new(-1_000_000_007, 0, 1_000_000_007));
    assert_eq!(vector.x.to_f64(), -1_000_000_007.0);
    assert_eq!(vector.y.to_f64(), 0.0);
    assert_eq!(vector.z.to_f64(), 1_000_000_007.0);

    let vector = FixedVec2::from(bevymath::ISizeVec2::new(-1, 2));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::ISizeVec4::new(-1, -2, -3, -4));
    assert_eq!(vector.x.to_f64(), -1.0);
    assert_eq!(vector.y.to_f64(), -2.0);
    assert_eq!(vector.z.to_f64(), -3.0);
    assert_eq!(vector.w.to_f64(), -4.0);

    let vector = FixedVec3::from(bevymath::USizeVec3::new(0, 4_294_967_296, 1_000_000_007));
    assert_eq!(vector.x.to_f64(), 0.0);
    assert_eq!(vector.y.to_f64(), 4_294_967_296.0);
    assert_eq!(vector.z.to_f64(), 1_000_000_007.0);

    let vector = FixedVec2::from(bevymath::USizeVec2::new(1, 2));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);

    let vector = FixedVec4::from(bevymath::USizeVec4::new(1, 2, 3, 4));
    assert_eq!(vector.x.to_f64(), 1.0);
    assert_eq!(vector.y.to_f64(), 2.0);
    assert_eq!(vector.z.to_f64(), 3.0);
    assert_eq!(vector.w.to_f64(), 4.0);
}

#[test]
fn the_four_by_four_matrix_is_converted_into_the_fixed_point_one() {
    let matrix = FixedMat4::try_from(bevymath::Mat4::IDENTITY).unwrap();

    let columns = matrix.to_cols_array();
    assert_array_close(
        &columns,
        &[
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    );

    for index in [0usize, 5, 10, 15] {
        assert_close(columns[index], 1.0);
    }

    assert_eq!(matrix, FixedMat4::IDENTITY);
}

#[test]
fn the_double_precision_four_by_four_matrix_is_converted_into_the_fixed_point_one() {
    let matrix = FixedMat4::try_from(bevymath::DMat4::IDENTITY).unwrap();

    let columns = matrix.to_cols_array();
    assert_array_close(
        &columns,
        &[
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    );

    assert_eq!(matrix, FixedMat4::IDENTITY);
}

#[test]
fn the_two_by_two_matrix_is_converted_into_the_fixed_point_one() {
    let matrix = FixedMat2::try_from(bevymath::Mat2::IDENTITY).unwrap();

    let columns = matrix.to_cols_array();
    assert_array_close(&columns, &[1.0, 0.0, 0.0, 1.0]);
    assert_eq!(matrix, FixedMat2::IDENTITY);

    let matrix = FixedMat2::try_from(bevymath::DMat2::IDENTITY).unwrap();
    assert_eq!(matrix, FixedMat2::IDENTITY);
}

#[test]
fn the_three_by_three_matrix_is_converted_into_the_fixed_point_one() {
    let matrix = FixedMat3::try_from(bevymath::Mat3::IDENTITY).unwrap();

    let columns = matrix.to_cols_array();
    assert_array_close(&columns, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(matrix, FixedMat3::IDENTITY);

    let matrix = FixedMat3::try_from(bevymath::DMat3::IDENTITY).unwrap();
    assert_eq!(matrix, FixedMat3::IDENTITY);
}

#[test]
fn the_aligned_three_by_three_matrix_is_converted_like_the_ordinary_one() {
    let aligned = FixedMat3::try_from(bevymath::Mat3A::IDENTITY).unwrap();
    let ordinary = FixedMat3::try_from(bevymath::Mat3::IDENTITY).unwrap();

    assert_eq!(aligned, ordinary);
    assert_eq!(aligned, FixedMat3::IDENTITY);

    let columns = aligned.to_cols_array();
    assert_array_close(&columns, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn the_quaternion_is_converted_into_the_fixed_point_one() {
    let quaternion = FixedQuat::try_from(bevymath::Quat::IDENTITY).unwrap();

    assert_close(quaternion.w, 1.0);
    assert_close(quaternion.x, 0.0);
    assert_close(quaternion.y, 0.0);
    assert_close(quaternion.z, 0.0);
    assert_eq!(quaternion, FixedQuat::IDENTITY);

    let quaternion = FixedQuat::try_from(bevymath::DQuat::IDENTITY).unwrap();

    assert_close(quaternion.w, 1.0);
    assert_close(quaternion.x, 0.0);
    assert_close(quaternion.y, 0.0);
    assert_close(quaternion.z, 0.0);
    assert_eq!(quaternion, FixedQuat::IDENTITY);
}

#[test]
fn the_affine_transform_is_converted_into_the_fixed_point_one() {
    let transform = FixedAffine3A::try_from(bevymath::Affine3A {
        matrix3: bevymath::Mat3A::IDENTITY,
        translation: bevymath::Vec3A::new(1.0, 2.0, 3.0),
    })
    .unwrap();

    assert_close(transform.translation.x, 1.0);
    assert_close(transform.translation.y, 2.0);
    assert_close(transform.translation.z, 3.0);
    assert_eq!(transform.matrix3, FixedMat3::IDENTITY);

    let transform = FixedAffine3A::try_from(bevymath::Affine3 {
        matrix3: bevymath::Mat3::IDENTITY,
        translation: bevymath::Vec3::new(1.0, 2.0, 3.0),
    })
    .unwrap();

    assert_close(transform.translation.x, 1.0);
    assert_close(transform.translation.y, 2.0);
    assert_close(transform.translation.z, 3.0);
    assert_eq!(transform.matrix3, FixedMat3::IDENTITY);

    let transform = FixedAffine3A::try_from(bevymath::DAffine3 {
        matrix3: bevymath::DMat3::IDENTITY,
        translation: bevymath::DVec3::new(1.0, 2.0, 3.0),
    })
    .unwrap();

    assert_close(transform.translation.x, 1.0);
    assert_close(transform.translation.y, 2.0);
    assert_close(transform.translation.z, 3.0);
    assert_eq!(transform.matrix3, FixedMat3::IDENTITY);
}

#[test]
fn the_not_a_number_value_is_rejected() {
    assert_eq!(
        FixedVec3::try_from(bevymath::Vec3::new(f32::NAN, 0.0, 0.0)),
        Err(ConversionError::NotANumber)
    );
    assert_eq!(
        FixedVec3::try_from(bevymath::Vec3A::new(0.0, f32::NAN, 0.0)),
        Err(ConversionError::NotANumber)
    );
    assert_eq!(
        FixedVec3::try_from(bevymath::DVec3::new(f64::NAN, 0.0, 0.0)),
        Err(ConversionError::NotANumber)
    );
    assert_eq!(
        FixedMat2::try_from(bevymath::Mat2::from_cols(
            bevymath::Vec2::splat(f32::NAN),
            bevymath::Vec2::ZERO
        )),
        Err(ConversionError::NotANumber)
    );
}

#[test]
fn the_infinite_value_is_rejected() {
    assert_eq!(
        FixedVec3::try_from(bevymath::Vec3::new(f32::INFINITY, 0.0, 0.0)),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(
        FixedVec3::try_from(bevymath::Vec3A::new(0.0, f32::NEG_INFINITY, 0.0)),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(
        FixedVec3::try_from(bevymath::DVec3::new(f64::INFINITY, 0.0, 0.0)),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(
        FixedMat2::try_from(bevymath::Mat2::from_cols(
            bevymath::Vec2::splat(f32::INFINITY),
            bevymath::Vec2::ZERO
        )),
        Err(ConversionError::OutOfRange)
    );
}
