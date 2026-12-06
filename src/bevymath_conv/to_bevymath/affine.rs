//! Преобразования аффинных преобразований с фиксированной точкой текущего
//! крейта в аффинные преобразования библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math).

use crate::FixedAffine3A;

impl From<FixedAffine3A> for bevymath::Affine3 {
    /// Преобразует аффинное преобразование с фиксированной точкой в
    /// преобразование `bevy_math`.
    ///
    /// Компоненты округляются к ближайшему representable значению типа `f32`:
    /// мантисса типа `f32` короче, чем у типа [`Fixed`](crate::Fixed).
    #[inline]
    fn from(value: FixedAffine3A) -> Self {
        Self {
            matrix3: bevymath::Mat3::from(value.matrix3),
            translation: bevymath::Vec3::from(value.translation),
        }
    }
}

impl From<FixedAffine3A> for bevymath::Affine3A {
    /// Преобразует аффинное преобразование с фиксированной точкой в
    /// преобразование `bevy_math`.
    ///
    /// Компоненты округляются к ближайшему representable значению типа `f32`:
    /// мантисса типа `f32` короче, чем у типа [`Fixed`](crate::Fixed).
    #[inline]
    fn from(value: FixedAffine3A) -> Self {
        Self {
            matrix3: bevymath::Mat3A::from(value.matrix3),
            translation: bevymath::Vec3A::from(value.translation),
        }
    }
}

impl From<FixedAffine3A> for bevymath::DAffine3 {
    /// Преобразует аффинное преобразование с фиксированной точкой в
    /// преобразование `bevy_math`.
    ///
    /// Компоненты округляются к ближайшему representable значению типа `f64`:
    /// мантисса типа `f64` короче, чем у типа [`Fixed`](crate::Fixed).
    #[inline]
    fn from(value: FixedAffine3A) -> Self {
        Self {
            matrix3: bevymath::DMat3::from(value.matrix3),
            translation: bevymath::DVec3::from(value.translation),
        }
    }
}
