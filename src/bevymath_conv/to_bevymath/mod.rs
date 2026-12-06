//! Преобразования из типов текущего крейта в типы библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math).
//!
//! Диапазон значений типа [`Fixed`](crate::Fixed) всегда помещается в диапазоны
//! типов `f32` и `f64`, поэтому преобразования выполняются без ошибок: теряется
//! только точность, так как мантисса типов `f32` и `f64` короче, чем у типа
//! [`Fixed`](crate::Fixed).
//!
//! # Примеры
//!
//! ```
//! use fixed_vec::FixedVec3;
//! use bevymath::Vec3;
//!
//! let vector = FixedVec3::new(
//!     1.0.try_into().unwrap(),
//!     2.0.try_into().unwrap(),
//!     3.0.try_into().unwrap(),
//! );
//! let vector = Vec3::from(vector);
//! assert_eq!(vector.x, 1.0);
//! ```

/// Реализует `From` для вектора с фиксированной точкой в вектор `bevy_math`
/// с компонентами `f32`.
///
/// Компоненты округляются к ближайшему representable значению типа `f32`.
macro_rules! impl_from_fixed_float_vector {
    ($source:ty, $target:ty, $len:literal) => {
        impl From<$source> for $target {
            /// Преобразует вектор с фиксированной точкой в вектор `bevy_math`.
            ///
            /// Компоненты округляются к ближайшему representable значению типа
            /// `f32`: мантисса типа `f32` короче, чем у типа
            /// [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_array();
                let mut result = [0.0f32; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = component.to_f32();
                }
                Self::from_array(result)
            }
        }
    };
}

/// Реализует `From` для вектора с фиксированной точкой в вектор `bevy_math`
/// с компонентами `f64`.
///
/// Компоненты округляются к ближайшему representable значению типа `f64`.
macro_rules! impl_from_fixed_double_vector {
    ($source:ty, $target:ty, $len:literal) => {
        impl From<$source> for $target {
            /// Преобразует вектор с фиксированной точкой в вектор `bevy_math`.
            ///
            /// Компоненты округляются к ближайшему representable значению типа
            /// `f64`: мантисса типа `f64` короче, чем у типа
            /// [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_array();
                let mut result = [0.0f64; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = component.to_f64();
                }
                Self::from_array(result)
            }
        }
    };
}

/// Реализует `From` для матрицы с фиксированной точкой в матрицу `bevy_math`
/// с компонентами `f32`.
///
/// Компоненты округляются к ближайшему representable значению типа `f32`.
macro_rules! impl_from_fixed_float_matrix {
    ($source:ty, $target:ty, $len:literal) => {
        impl From<$source> for $target {
            /// Преобразует матрицу с фиксированной точкой в матрицу `bevy_math`.
            ///
            /// Компоненты округляются к ближайшему representable значению типа
            /// `f32`: мантисса типа `f32` короче, чем у типа
            /// [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_cols_array();
                let mut result = [0.0f32; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = component.to_f32();
                }
                Self::from_cols_array(&result)
            }
        }
    };
}

/// Реализует `From` для матрицы с фиксированной точкой в матрицу `bevy_math`
/// с компонентами `f64`.
///
/// Компоненты округляются к ближайшему representable значению типа `f64`.
macro_rules! impl_from_fixed_double_matrix {
    ($source:ty, $target:ty, $len:literal) => {
        impl From<$source> for $target {
            /// Преобразует матрицу с фиксированной точкой в матрицу `bevy_math`.
            ///
            /// Компоненты округляются к ближайшему representable значению типа
            /// `f64`: мантисса типа `f64` короче, чем у типа
            /// [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_cols_array();
                let mut result = [0.0f64; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = component.to_f64();
                }
                Self::from_cols_array(&result)
            }
        }
    };
}

mod affine;
mod mat;
mod quat;
mod vec;
