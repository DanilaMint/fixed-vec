//! The order of the Euler rotations.

/// The order in which the Euler rotations are applied.
///
/// The values match [`glam::EulerRot`](https://docs.rs/glam/latest/glam/enum.EulerRot.html).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FixedEulerRot {
    /// The rotations are applied in the `x`, `y`, `z` order.
    XYZ,
    /// The rotations are applied in the `x`, `z`, `y` order.
    XZY,
    /// The rotations are applied in the `y`, `x`, `z` order.
    YXZ,
    /// The rotations are applied in the `y`, `z`, `x` order.
    YZX,
    /// The rotations are applied in the `z`, `x`, `y` order.
    ZXY,
    /// The rotations are applied in the `z`, `y`, `x` order.
    ZYX,
}
