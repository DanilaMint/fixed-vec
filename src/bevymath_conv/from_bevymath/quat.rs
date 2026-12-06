//! Преобразования из кватернионов библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math) в кватернионы с фиксированной
//! точкой текущего крейта.

use crate::{Fixed, FixedQuat};

impl TryFrom<bevymath::Quat> for FixedQuat {
    /// Ошибка преобразования: компонент не помещается в диапазон типа
    /// [`Fixed`](crate::Fixed) или не является числом.
    type Error = crate::ConversionError;

    /// Преобразует кватернион `bevy_math` в кватернион с фиксированной точкой.
    ///
    /// # Ошибки
    ///
    /// Возвращает ошибку, если какой-либо компонент не помещается в
    /// representable диапазон типа [`Fixed`](crate::Fixed) или является `NaN`
    /// или бесконечностью.
    #[inline]
    fn try_from(value: bevymath::Quat) -> Result<Self, Self::Error> {
        Ok(Self::from_xyzw(
            Fixed::try_from(value.x)?,
            Fixed::try_from(value.y)?,
            Fixed::try_from(value.z)?,
            Fixed::try_from(value.w)?,
        ))
    }
}

impl TryFrom<bevymath::DQuat> for FixedQuat {
    /// Ошибка преобразования: компонент не помещается в диапазон типа
    /// [`Fixed`](crate::Fixed) или не является числом.
    type Error = crate::ConversionError;

    /// Преобразует кватернион `bevy_math` в кватернион с фиксированной точкой.
    ///
    /// # Ошибки
    ///
    /// Возвращает ошибку, если какой-либо компонент не помещается в
    /// representable диапазон типа [`Fixed`](crate::Fixed) или является `NaN`
    /// или бесконечностью.
    #[inline]
    fn try_from(value: bevymath::DQuat) -> Result<Self, Self::Error> {
        Ok(Self::from_xyzw(
            Fixed::try_from(value.x)?,
            Fixed::try_from(value.y)?,
            Fixed::try_from(value.z)?,
            Fixed::try_from(value.w)?,
        ))
    }
}
