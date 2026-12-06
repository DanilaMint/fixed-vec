//! Преобразования матриц с фиксированной точкой текущего крейта в матрицы
//! библиотеки [`bevy_math`](https://docs.rs/bevy_math).
//!
//! Порядок компонентов совпадает, поскольку обе библиотеки хранят матрицы
//! в column-major порядке.

use crate::{FixedMat2, FixedMat3, FixedMat4};

// Матрицы с однократной точностью.
impl_from_fixed_float_matrix!(FixedMat2, bevymath::Mat2, 4);
impl_from_fixed_float_matrix!(FixedMat3, bevymath::Mat3, 9);
impl_from_fixed_float_matrix!(FixedMat3, bevymath::Mat3A, 9);
impl_from_fixed_float_matrix!(FixedMat4, bevymath::Mat4, 16);

// Матрицы с двойной точностью.
impl_from_fixed_double_matrix!(FixedMat2, bevymath::DMat2, 4);
impl_from_fixed_double_matrix!(FixedMat3, bevymath::DMat3, 9);
impl_from_fixed_double_matrix!(FixedMat4, bevymath::DMat4, 16);
