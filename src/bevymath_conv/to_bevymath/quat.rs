//! Преобразования кватернионов с фиксированной точкой текущего крейта в
//! кватернионы библиотеки [`bevy_math`](https://docs.rs/bevy_math).

use crate::FixedQuat;

impl From<FixedQuat> for bevymath::Quat {
    /// Преобразует кватернион с фиксированной точкой в кватернион `bevy_math`.
    ///
    /// Компоненты округляются к ближайшему representable значению типа `f32`:
    /// мантисса типа `f32` короче, чем у типа [`Fixed`](crate::Fixed).
    #[inline]
    fn from(value: FixedQuat) -> Self {
        let [x, y, z, w] = value.to_array();
        Self::from_xyzw(x.to_f32(), y.to_f32(), z.to_f32(), w.to_f32())
    }
}

impl From<FixedQuat> for bevymath::DQuat {
    /// Преобразует кватернион с фиксированной точкой в кватернион `bevy_math`.
    ///
    /// Компоненты округляются к ближайшему representable значению типа `f64`:
    /// мантисса типа `f64` короче, чем у типа [`Fixed`](crate::Fixed).
    #[inline]
    fn from(value: FixedQuat) -> Self {
        let [x, y, z, w] = value.to_array();
        Self::from_xyzw(x.to_f64(), y.to_f64(), z.to_f64(), w.to_f64())
    }
}
