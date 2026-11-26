//! Преобразования матриц [`glam`](https://docs.rs/glam) в матрицы крейта.
//!
//! Поддерживаются как матрицы с компонентами `f32`, так и с компонентами `f64`.
//! Порядок компонентов совпадает, поскольку обе библиотеки хранят матрицы
//! в column-major порядке.

use crate::{FixedMat2, FixedMat3, FixedMat4};

// Матрицы с однократной точностью.
impl_try_from_float_matrix!(glam::Mat2, FixedMat2, 4);
impl_try_from_float_matrix!(glam::Mat3, FixedMat3, 9);
impl_try_from_float_matrix!(glam::Mat4, FixedMat4, 16);
impl_try_from_float_matrix!(glam::Mat3A, FixedMat3, 9);

// Матрицы с двойной точностью.
impl_try_from_float_matrix!(glam::DMat2, FixedMat2, 4);
impl_try_from_float_matrix!(glam::DMat3, FixedMat3, 9);
impl_try_from_float_matrix!(glam::DMat4, FixedMat4, 16);
