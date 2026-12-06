//! Преобразования из аффинных преобразований библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math) в аффинные преобразования с
//! фиксированной точкой текущего крейта.

use crate::{FixedAffine3A, FixedMat3, FixedVec3};

impl TryFrom<bevymath::Affine3> for FixedAffine3A {
    /// Ошибка преобразования: компонент не помещается в диапазон типа
    /// [`Fixed`](crate::Fixed) или не является числом.
    type Error = crate::ConversionError;

    /// Преобразует аффинное преобразование `bevy_math` в преобразование с
    /// фиксированной точкой.
    ///
    /// # Ошибки
    ///
    /// Возвращает ошибку, если какой-либо компонент не помещается в
    /// representable диапазон типа [`Fixed`](crate::Fixed) или является `NaN`
    /// или бесконечностью.
    #[inline]
    fn try_from(value: bevymath::Affine3) -> Result<Self, Self::Error> {
        Ok(Self {
            matrix3: FixedMat3::try_from(value.matrix3)?,
            translation: FixedVec3::try_from(value.translation)?,
        })
    }
}

impl TryFrom<bevymath::Affine3A> for FixedAffine3A {
    /// Ошибка преобразования: компонент не помещается в диапазон типа
    /// [`Fixed`](crate::Fixed) или не является числом.
    type Error = crate::ConversionError;

    /// Преобразует аффинное преобразование `bevy_math` в преобразование с
    /// фиксированной точкой.
    ///
    /// # Ошибки
    ///
    /// Возвращает ошибку, если какой-либо компонент не помещается в
    /// representable диапазон типа [`Fixed`](crate::Fixed) или является `NaN`
    /// или бесконечностью.
    #[inline]
    fn try_from(value: bevymath::Affine3A) -> Result<Self, Self::Error> {
        Ok(Self {
            matrix3: FixedMat3::try_from(value.matrix3)?,
            translation: FixedVec3::try_from(value.translation)?,
        })
    }
}

impl TryFrom<bevymath::DAffine3> for FixedAffine3A {
    /// Ошибка преобразования: компонент не помещается в диапазон типа
    /// [`Fixed`](crate::Fixed) или не является числом.
    type Error = crate::ConversionError;

    /// Преобразует аффинное преобразование `bevy_math` в преобразование с
    /// фиксированной точкой.
    ///
    /// # Ошибки
    ///
    /// Возвращает ошибку, если какой-либо компонент не помещается в
    /// representable диапазон типа [`Fixed`](crate::Fixed) или является `NaN`
    /// или бесконечностью.
    #[inline]
    fn try_from(value: bevymath::DAffine3) -> Result<Self, Self::Error> {
        Ok(Self {
            matrix3: FixedMat3::try_from(value.matrix3)?,
            translation: FixedVec3::try_from(value.translation)?,
        })
    }
}
