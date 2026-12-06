//! Преобразования из типов библиотеки [`bevy_math`](https://docs.rs/bevy_math)
//! в типы текущего крейта.
//!
//! # Примеры
//!
//! ```
//! use fixed_vec::FixedVec3;
//! use bevymath::Vec3;
//!
//! let vector = FixedVec3::try_from(Vec3::new(1.0, 2.0, 3.0)).unwrap();
//! assert_eq!(vector.x.to_f64(), 1.0);
//! ```

/// Реализует `TryFrom` для вектора `bevy_math` с плавающими компонентами.
///
/// Компоненты округляются к ближайшему representable значению.
macro_rules! impl_try_from_float_vector {
    ($source:ty, $target:ty, $len:literal) => {
        impl TryFrom<$source> for $target {
            /// Ошибка преобразования: компонент не помещается в диапазон типа
            /// [`Fixed`](crate::Fixed) или не является числом.
            type Error = $crate::ConversionError;

            /// Преобразует вектор `bevy_math` в вектор с фиксированной точкой.
            ///
            /// # Ошибки
            ///
            /// Возвращает ошибку, если какой-либо компонент не помещается в
            /// representable диапазон типа [`Fixed`](crate::Fixed) или является
            /// `NaN` или бесконечностью.
            #[inline]
            fn try_from(value: $source) -> Result<Self, Self::Error> {
                let source = value.to_array();
                let mut result = [<$crate::Fixed>::ZERO; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = <$crate::Fixed>::try_from(*component)?;
                }
                Ok(Self::from_array(result))
            }
        }
    };
}

/// Реализует `From` для вектора `bevy_math` с целочисленными компонентами.
///
/// Преобразование всегда точное.
macro_rules! impl_from_integer_vector {
    ($source:ty, $target:ty, $len:literal) => {
        impl From<$source> for $target {
            /// Преобразует вектор `bevy_math` в вектор с фиксированной точкой.
            ///
            /// Преобразование всегда точное: целочисленные компоненты помещаются
            /// в диапазон типа [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_array();
                let mut result = [<$crate::Fixed>::ZERO; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = <$crate::Fixed>::from(*component);
                }
                Self::from_array(result)
            }
        }
    };
}

/// Реализует `From` для вектора `bevy_math` с целочисленными компонентами типа
/// `isize` или `usize`.
///
/// Преобразование всегда точное.
macro_rules! impl_from_size_vector {
    ($source:ty, $target:ty, $len:literal, $scalar:ty) => {
        impl From<$source> for $target {
            /// Преобразует вектор `bevy_math` в вектор с фиксированной точкой.
            ///
            /// Преобразование всегда точное: целочисленные компоненты помещаются
            /// в диапазон типа [`Fixed`](crate::Fixed).
            #[inline]
            fn from(value: $source) -> Self {
                let source = value.to_array();
                let mut result = [<$crate::Fixed>::ZERO; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = <$crate::Fixed>::from(*component as $scalar);
                }
                Self::from_array(result)
            }
        }
    };
}

/// Реализует `TryFrom` для матрицы `bevy_math` с плавающими компонентами.
///
/// Компоненты округляются к ближайшему representable значению.
macro_rules! impl_try_from_float_matrix {
    ($source:ty, $target:ty, $len:literal) => {
        impl TryFrom<$source> for $target {
            /// Ошибка преобразования: компонент не помещается в диапазон типа
            /// [`Fixed`](crate::Fixed) или не является числом.
            type Error = $crate::ConversionError;

            /// Преобразует матрицу `bevy_math` в матрицу с фиксированной точкой.
            ///
            /// # Ошибки
            ///
            /// Возвращает ошибку, если какой-либо компонент не помещается в
            /// representable диапазон типа [`Fixed`](crate::Fixed) или является
            /// `NaN` или бесконечностью.
            #[inline]
            fn try_from(value: $source) -> Result<Self, Self::Error> {
                let source = value.to_cols_array();
                let mut result = [<$crate::Fixed>::ZERO; $len];
                for (index, component) in source.iter().enumerate() {
                    result[index] = <$crate::Fixed>::try_from(*component)?;
                }
                Ok(Self::from_cols_array(&result))
            }
        }
    };
}

mod affine;
mod mat;
mod quat;
mod vec;
