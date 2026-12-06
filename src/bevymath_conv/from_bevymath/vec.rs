//! Преобразования из векторов библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math) в векторы с фиксированной точкой
//! текущего крейта.

use crate::{FixedVec2, FixedVec3, FixedVec4};

// Плавающие векторы: компоненты округляются к ближайшему representable
// значению типа `Fixed`, а значения, которые не помещаются в диапазон типа,
// возвращают ошибку.
impl_try_from_float_vector!(bevymath::Vec2, FixedVec2, 2);
impl_try_from_float_vector!(bevymath::Vec3, FixedVec3, 3);
impl_try_from_float_vector!(bevymath::Vec4, FixedVec4, 4);
impl_try_from_float_vector!(bevymath::Vec3A, FixedVec3, 3);
impl_try_from_float_vector!(bevymath::DVec2, FixedVec2, 2);
impl_try_from_float_vector!(bevymath::DVec3, FixedVec3, 3);
impl_try_from_float_vector!(bevymath::DVec4, FixedVec4, 4);

// Целочисленные векторы: преобразование всегда точное.
impl_from_integer_vector!(bevymath::I8Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::I8Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::I8Vec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::U8Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::U8Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::U8Vec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::I16Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::I16Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::I16Vec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::U16Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::U16Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::U16Vec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::IVec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::IVec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::IVec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::UVec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::UVec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::UVec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::I64Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::I64Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::I64Vec4, FixedVec4, 4);
impl_from_integer_vector!(bevymath::U64Vec2, FixedVec2, 2);
impl_from_integer_vector!(bevymath::U64Vec3, FixedVec3, 3);
impl_from_integer_vector!(bevymath::U64Vec4, FixedVec4, 4);

// Векторы с целочисленными компонентами типа `isize` и `usize`: преобразование
// всегда точное, а приведение к типу `i64` и `u64` не теряет точности.
impl_from_size_vector!(bevymath::ISizeVec2, FixedVec2, 2, i64);
impl_from_size_vector!(bevymath::ISizeVec3, FixedVec3, 3, i64);
impl_from_size_vector!(bevymath::ISizeVec4, FixedVec4, 4, i64);
impl_from_size_vector!(bevymath::USizeVec2, FixedVec2, 2, u64);
impl_from_size_vector!(bevymath::USizeVec3, FixedVec3, 3, u64);
impl_from_size_vector!(bevymath::USizeVec4, FixedVec4, 4, u64);
