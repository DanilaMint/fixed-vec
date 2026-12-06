//! Преобразования матриц библиотеки [`bevy_math`](https://docs.rs/bevy_math) в
//! матрицы крейта.
//!
//! Поддерживаются как матрицы с компонентами `f32`, так и с компонентами `f64`.
//! Порядок компонентов совпадает, поскольку обе библиотеки хранят матрицы
//! в column-major порядке.

use crate::{FixedMat2, FixedMat3, FixedMat4};

// Матрицы с однократной точностью.
impl_try_from_float_matrix!(bevymath::Mat2, FixedMat2, 4);
impl_try_from_float_matrix!(bevymath::Mat3, FixedMat3, 9);
impl_try_from_float_matrix!(bevymath::Mat4, FixedMat4, 16);
impl_try_from_float_matrix!(bevymath::Mat3A, FixedMat3, 9);

// Матрицы с двойной точностью.
impl_try_from_float_matrix!(bevymath::DMat2, FixedMat2, 4);
impl_try_from_float_matrix!(bevymath::DMat3, FixedMat3, 9);
impl_try_from_float_matrix!(bevymath::DMat4, FixedMat4, 16);
