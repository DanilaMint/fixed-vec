//! Преобразования из векторов библиотеки [`glam`](https://docs.rs/glam) в
//! векторы с фиксированной точкой текущего крейта.

use crate::{FixedVec2, FixedVec3, FixedVec4};

// Плавающие векторы: компоненты округляются к ближайшему representable
// значению типа `Fixed`, а значения, которые не помещаются в диапазон типа,
// возвращают ошибку.
impl_try_from_float_vector!(glam::Vec2, FixedVec2, 2);
impl_try_from_float_vector!(glam::Vec3, FixedVec3, 3);
impl_try_from_float_vector!(glam::Vec4, FixedVec4, 4);
impl_try_from_float_vector!(glam::Vec3A, FixedVec3, 3);
impl_try_from_float_vector!(glam::DVec2, FixedVec2, 2);
impl_try_from_float_vector!(glam::DVec3, FixedVec3, 3);
impl_try_from_float_vector!(glam::DVec4, FixedVec4, 4);

// Целочисленные векторы: преобразование всегда точное.
impl_from_integer_vector!(glam::IVec2, FixedVec2, 2);
impl_from_integer_vector!(glam::IVec3, FixedVec3, 3);
impl_from_integer_vector!(glam::IVec4, FixedVec4, 4);
impl_from_integer_vector!(glam::UVec2, FixedVec2, 2);
impl_from_integer_vector!(glam::UVec3, FixedVec3, 3);
impl_from_integer_vector!(glam::UVec4, FixedVec4, 4);
