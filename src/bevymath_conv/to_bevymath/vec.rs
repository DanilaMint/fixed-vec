//! Преобразования векторов с фиксированной точкой текущего крейта в векторы
//! библиотеки [`bevy_math`](https://docs.rs/bevy_math).

use crate::{FixedVec2, FixedVec3, FixedVec4};

// Векторы с однократной точностью.
impl_from_fixed_float_vector!(FixedVec2, bevymath::Vec2, 2);
impl_from_fixed_float_vector!(FixedVec3, bevymath::Vec3, 3);
impl_from_fixed_float_vector!(FixedVec3, bevymath::Vec3A, 3);
impl_from_fixed_float_vector!(FixedVec4, bevymath::Vec4, 4);

// Векторы с двойной точностью.
impl_from_fixed_double_vector!(FixedVec2, bevymath::DVec2, 2);
impl_from_fixed_double_vector!(FixedVec3, bevymath::DVec3, 3);
impl_from_fixed_double_vector!(FixedVec4, bevymath::DVec4, 4);
