//! Матрица 4x4 с фиксированно-точечными компонентами.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use fixed96q32::Fixed;

use crate::common::{div_or_zero, recip_or_zero, sin_cos_or_zero, sqrt_or_zero};
use crate::euler::FixedEulerRot;
use crate::quat::FixedQuat;
use crate::vec3::FixedVec3;
use crate::vec4::FixedVec4;

/// Четверть единицы.
const QUARTER: Fixed = Fixed::from_raw(1_073_741_824);

/// Матрица 4x4, хранящаяся по столбцам.
///
/// API повторяет [`glam::Mat4`](https://docs.rs/glam/latest/glam/struct.Mat4.html),
/// но компоненты представлены фиксированно-точечным числом [`Fixed`].
///
/// Матрица хранится по столбцам: `x_axis` — первый столбец, `y_axis` — второй,
/// `z_axis` — третий, `w_axis` — четвёртый. Элемент `M[r][c]` — компонента
/// `r` столбца `c`.
///
/// # Examples
///
/// ```
/// use fixed_vec::{FixedMat4, FixedVec3};
///
/// let matrix = FixedMat4::from_translation(FixedVec3::new(
///     1.0.try_into().unwrap(),
///     2.0.try_into().unwrap(),
///     3.0.try_into().unwrap(),
/// ));
/// let point = FixedVec3::new(
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
///     0.0.try_into().unwrap(),
/// );
/// assert_eq!(matrix.transform_point3(point).x.to_f64(), 1.0);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FixedMat4 {
    /// Первый столбец матрицы.
    pub x_axis: FixedVec4,
    /// Второй столбец матрицы.
    pub y_axis: FixedVec4,
    /// Третий столбец матрицы.
    pub z_axis: FixedVec4,
    /// Четвёртый столбец матрицы.
    pub w_axis: FixedVec4,
}

impl FixedMat4 {
    /// Единичная матрица.
    pub const IDENTITY: Self = Self::from_cols(
        FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
        FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
    );

    /// Нулевая матрица.
    pub const ZERO: Self = Self::from_cols(
        FixedVec4::ZERO,
        FixedVec4::ZERO,
        FixedVec4::ZERO,
        FixedVec4::ZERO,
    );

    /// Создаёт матрицу из четырёх столбцов.
    #[inline]
    pub const fn from_cols(
        x_axis: FixedVec4,
        y_axis: FixedVec4,
        z_axis: FixedVec4,
        w_axis: FixedVec4,
    ) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    /// Создаёт матрицу из массива компонент, записанных по столбцам.
    ///
    /// Порядок компонент: четыре компонента `x_axis`, затем `y_axis`, затем
    /// `z_axis`, затем `w_axis`.
    #[inline]
    pub const fn from_cols_array(m: &[Fixed; 16]) -> Self {
        Self::from_cols(
            FixedVec4::new(m[0], m[1], m[2], m[3]),
            FixedVec4::new(m[4], m[5], m[6], m[7]),
            FixedVec4::new(m[8], m[9], m[10], m[11]),
            FixedVec4::new(m[12], m[13], m[14], m[15]),
        )
    }

    /// Создаёт матрицу из двумерного массива компонент, записанных по столбцам.
    ///
    /// Первый внутренний массив — первый столбец матрицы, второй — второй,
    /// третий — третий, четвёртый — четвёртый.
    #[inline]
    pub const fn from_cols_array_2d(m: &[[Fixed; 4]; 4]) -> Self {
        Self::from_cols(
            FixedVec4::new(m[0][0], m[0][1], m[0][2], m[0][3]),
            FixedVec4::new(m[1][0], m[1][1], m[1][2], m[1][3]),
            FixedVec4::new(m[2][0], m[2][1], m[2][2], m[2][3]),
            FixedVec4::new(m[3][0], m[3][1], m[3][2], m[3][3]),
        )
    }

    /// Создаёт диагональную матрицу с заданными диагональными элементами.
    #[inline]
    pub const fn from_diagonal(diagonal: FixedVec4) -> Self {
        Self::from_cols(
            FixedVec4::new(diagonal.x, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, diagonal.y, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, diagonal.z, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, diagonal.w),
        )
    }

    /// Создаёт матрицу переноса на вектор `translation`.
    #[inline]
    pub const fn from_translation(translation: FixedVec3) -> Self {
        Self::from_cols(
            FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Создаёт матрицу масштабирования по вектору `scale`.
    #[inline]
    pub const fn from_scale(scale: FixedVec3) -> Self {
        Self::from_cols(
            FixedVec4::new(scale.x, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, scale.y, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, scale.z, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Создаёт матрицу поворота вокруг оси `x` на угол `angle` (в радианах).
    ///
    /// Поворот выполняется против часовой стрелки, если смотреть вдоль
    /// положительного направления оси `x`.
    #[inline]
    pub fn from_rotation_x(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(Fixed::ONE, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, cos, sin, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, -sin, cos, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Создаёт матрицу поворота вокруг оси `y` на угол `angle` (в радианах).
    #[inline]
    pub fn from_rotation_y(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(cos, Fixed::ZERO, -sin, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ONE, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(sin, Fixed::ZERO, cos, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Создаёт матрицу поворота вокруг оси `z` на угол `angle` (в радианах).
    #[inline]
    pub fn from_rotation_z(angle: Fixed) -> Self {
        let (sin, cos) = sin_cos_or_zero(angle);
        Self::from_cols(
            FixedVec4::new(cos, sin, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(-sin, cos, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ONE, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::ONE),
        )
    }

    /// Создаёт матрицу поворота `rotation` с переносом на `translation`.
    ///
    /// Кватернион поворота должен быть нормированным.
    #[inline]
    pub fn from_rotation_translation(rotation: FixedQuat, translation: FixedVec3) -> Self {
        let (x_axis, y_axis, z_axis) = rotation_columns(rotation);
        Self::from_cols(
            x_axis,
            y_axis,
            z_axis,
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Создаёт матрицу поворота по кватерниону `rotation`.
    ///
    /// Кватернион поворота должен быть нормированным.
    #[inline]
    pub fn from_quat(rotation: FixedQuat) -> Self {
        Self::from_rotation_translation(rotation, FixedVec3::ZERO)
    }

    /// Создаёт матрицу поворота вокруг оси `axis` на угол `angle` (в радианах).
    ///
    /// Ось нормируется, поэтому её длина не влияет на результат.
    #[inline]
    pub fn from_axis_angle(axis: FixedVec3, angle: Fixed) -> Self {
        Self::from_quat(FixedQuat::from_axis_angle(axis, angle))
    }

    /// Создаёт матрицу поворота по углам Эйлера `euler` в порядке `order`.
    ///
    /// Значения углов соответствуют осям так же, как в
    /// [`FixedQuat::from_euler`].
    #[inline]
    pub fn from_euler(euler: FixedVec3, order: FixedEulerRot) -> Self {
        Self::from_quat(FixedQuat::from_euler(euler.x, euler.y, euler.z, order))
    }

    /// Создаёт матрицу масштабирования, поворота и переноса.
    ///
    /// Масштаб применяется к столбцам матрицы поворота, перенос задаётся
    /// четвёртым столбцом.
    #[inline]
    pub fn from_scale_rotation_translation(
        scale: FixedVec3,
        rotation: FixedQuat,
        translation: FixedVec3,
    ) -> Self {
        let (x_axis, y_axis, z_axis) = rotation_columns(rotation);
        Self::from_cols(
            FixedVec4::new(
                x_axis.x * scale.x,
                x_axis.y * scale.x,
                x_axis.z * scale.x,
                Fixed::ZERO,
            ),
            FixedVec4::new(
                y_axis.x * scale.y,
                y_axis.y * scale.y,
                y_axis.z * scale.y,
                Fixed::ZERO,
            ),
            FixedVec4::new(
                z_axis.x * scale.z,
                z_axis.y * scale.z,
                z_axis.z * scale.z,
                Fixed::ZERO,
            ),
            FixedVec4::new(translation.x, translation.y, translation.z, Fixed::ONE),
        )
    }

    /// Возвращает массив компонент матрицы, записанных по столбцам.
    ///
    /// Порядок компонент: четыре компонента `x_axis`, затем `y_axis`, затем
    /// `z_axis`, затем `w_axis`.
    #[inline]
    pub const fn to_cols_array(&self) -> [Fixed; 16] {
        [
            self.x_axis.x,
            self.x_axis.y,
            self.x_axis.z,
            self.x_axis.w,
            self.y_axis.x,
            self.y_axis.y,
            self.y_axis.z,
            self.y_axis.w,
            self.z_axis.x,
            self.z_axis.y,
            self.z_axis.z,
            self.z_axis.w,
            self.w_axis.x,
            self.w_axis.y,
            self.w_axis.z,
            self.w_axis.w,
        ]
    }

    /// Возвращает двумерный массив компонент матрицы, записанных по столбцам.
    ///
    /// Первый внутренний массив — компоненты первого столбца, второй — второго,
    /// третий — третьего, четвёртый — четвёртого.
    #[inline]
    pub const fn to_cols_array_2d(&self) -> [[Fixed; 4]; 4] {
        [
            self.x_axis.to_array(),
            self.y_axis.to_array(),
            self.z_axis.to_array(),
            self.w_axis.to_array(),
        ]
    }

    /// Возвращает столбцы матрицы.
    #[inline]
    pub const fn to_cols(&self) -> (FixedVec4, FixedVec4, FixedVec4, FixedVec4) {
        (self.x_axis, self.y_axis, self.z_axis, self.w_axis)
    }

    /// Возвращает масштаб, поворот и перенос, заданные матрицей.
    ///
    /// Масштаб определяется по длинам столбцов, поворот — по нормализованным
    /// столбцам, перенос — по четвёртому столбцу.
    pub fn to_scale_rotation_translation(&self) -> (FixedVec3, FixedQuat, FixedVec3) {
        let determinant = self.determinant();
        let sign = if determinant.is_negative() {
            Fixed::NEG_ONE
        } else {
            Fixed::ONE
        };

        let x_axis = FixedVec3::new(self.x_axis.x, self.x_axis.y, self.x_axis.z);
        let y_axis = FixedVec3::new(self.y_axis.x, self.y_axis.y, self.y_axis.z);
        let z_axis = FixedVec3::new(self.z_axis.x, self.z_axis.y, self.z_axis.z);

        let scale = FixedVec3::new(x_axis.length() * sign, y_axis.length(), z_axis.length());
        let rotation = quat_from_rotation_columns(
            x_axis * recip_or_zero(scale.x),
            y_axis * recip_or_zero(scale.y),
            z_axis * recip_or_zero(scale.z),
        );
        let translation = FixedVec3::new(self.w_axis.x, self.w_axis.y, self.w_axis.z);

        (scale, rotation, translation)
    }

    /// Возвращает транспонированную матрицу.
    ///
    /// Матрица хранится по столбцам, поэтому строки исходной матрицы
    /// становятся столбцами результата.
    #[inline]
    pub const fn transpose(&self) -> Self {
        Self::from_cols(
            FixedVec4::new(self.x_axis.x, self.y_axis.x, self.z_axis.x, self.w_axis.x),
            FixedVec4::new(self.x_axis.y, self.y_axis.y, self.z_axis.y, self.w_axis.y),
            FixedVec4::new(self.x_axis.z, self.y_axis.z, self.z_axis.z, self.w_axis.z),
            FixedVec4::new(self.x_axis.w, self.y_axis.w, self.z_axis.w, self.w_axis.w),
        )
    }

    /// Возвращает определитель матрицы.
    pub fn determinant(&self) -> Fixed {
        let mut determinant = Fixed::ZERO;
        for column in 0..4 {
            determinant += cofactor(self, 0, column) * element(self, 0, column);
        }
        determinant
    }

    /// Возвращает обратную матрицу или [`None`], если матрица вырожденная.
    ///
    /// [`None`] возвращается и тогда, когда обратная матрица не представима
    /// типом [`Fixed`].
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        if determinant.is_zero() {
            return None;
        }

        let reciprocal = determinant.recip()?;
        let x_axis = inverse_column(self, 0, reciprocal);
        let y_axis = inverse_column(self, 1, reciprocal);
        let z_axis = inverse_column(self, 2, reciprocal);
        let w_axis = inverse_column(self, 3, reciprocal);

        Some(Self::from_cols(x_axis, y_axis, z_axis, w_axis))
    }

    /// Возвращает произведение матриц `self * rhs`.
    ///
    /// Столбцы результата — результат применения `self` к столбцам `rhs`.
    #[inline]
    pub fn mul_mat(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.mul_vec(rhs.x_axis),
            self.mul_vec(rhs.y_axis),
            self.mul_vec(rhs.z_axis),
            self.mul_vec(rhs.w_axis),
        )
    }

    /// Возвращает результат умножения матрицы на вектор-столбец `rhs`.
    #[inline]
    pub fn mul_vec(&self, rhs: FixedVec4) -> FixedVec4 {
        FixedVec4::new(
            self.x_axis.x * rhs.x
                + self.y_axis.x * rhs.y
                + self.z_axis.x * rhs.z
                + self.w_axis.x * rhs.w,
            self.x_axis.y * rhs.x
                + self.y_axis.y * rhs.y
                + self.z_axis.y * rhs.z
                + self.w_axis.y * rhs.w,
            self.x_axis.z * rhs.x
                + self.y_axis.z * rhs.y
                + self.z_axis.z * rhs.z
                + self.w_axis.z * rhs.w,
            self.x_axis.w * rhs.x
                + self.y_axis.w * rhs.y
                + self.z_axis.w * rhs.z
                + self.w_axis.w * rhs.w,
        )
    }

    /// Возвращает покомпонентную сумму матриц `self + rhs`.
    #[inline]
    pub fn add(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        )
    }

    /// Возвращает покомпонентную разность матриц `self - rhs`.
    #[inline]
    pub fn sub(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        )
    }

    /// Возвращает покомпонентное произведение матриц `self * rhs`.
    ///
    /// В отличие от оператора `*`, который выполняет произведение матриц,
    /// этот метод умножает компоненты друг на друга.
    #[inline]
    pub fn mul(&self, rhs: &Self) -> Self {
        Self::from_cols(
            self.x_axis * rhs.x_axis,
            self.y_axis * rhs.y_axis,
            self.z_axis * rhs.z_axis,
            self.w_axis * rhs.w_axis,
        )
    }

    /// Возвращает покомпонентное частное матриц `self / rhs`.
    ///
    /// Деление на ноль даёт ноль вместо ошибки.
    #[inline]
    pub fn div(&self, rhs: &Self) -> Self {
        Self::from_cols(
            div_vec(self.x_axis, rhs.x_axis),
            div_vec(self.y_axis, rhs.y_axis),
            div_vec(self.z_axis, rhs.z_axis),
            div_vec(self.w_axis, rhs.w_axis),
        )
    }

    /// Возвращает матрицу с покомпонентными абсолютными значениями.
    #[inline]
    pub fn abs(&self) -> Self {
        Self::from_cols(
            self.x_axis.abs(),
            self.y_axis.abs(),
            self.z_axis.abs(),
            self.w_axis.abs(),
        )
    }

    /// Возвращает матрицу, умноженную на скаляр `rhs`.
    #[inline]
    pub fn mul_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            self.x_axis * rhs,
            self.y_axis * rhs,
            self.z_axis * rhs,
            self.w_axis * rhs,
        )
    }

    /// Возвращает матрицу, делённую на скаляр `rhs`.
    ///
    /// Деление на ноль даёт нулевую матрицу вместо ошибки.
    #[inline]
    pub fn div_scalar(&self, rhs: Fixed) -> Self {
        Self::from_cols(
            div_vec(self.x_axis, FixedVec4::splat(rhs)),
            div_vec(self.y_axis, FixedVec4::splat(rhs)),
            div_vec(self.z_axis, FixedVec4::splat(rhs)),
            div_vec(self.w_axis, FixedVec4::splat(rhs)),
        )
    }

    /// Преобразует точку `rhs` как точку трёхмерного пространства.
    ///
    /// Вычисляется произведение `self * (x, y, z, 1)`, берутся компоненты
    /// `x`, `y` и `z` результата.
    #[inline]
    pub fn transform_point3(&self, rhs: FixedVec3) -> FixedVec3 {
        let transformed = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ONE));
        FixedVec3::new(transformed.x, transformed.y, transformed.z)
    }

    /// Преобразует вектор `rhs` как направление в трёхмерном пространстве.
    ///
    /// Вычисляется произведение `self * (x, y, z, 0)`, берутся компоненты
    /// `x`, `y` и `z` результата.
    #[inline]
    pub fn transform_vector3(&self, rhs: FixedVec3) -> FixedVec3 {
        let transformed = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ZERO));
        FixedVec3::new(transformed.x, transformed.y, transformed.z)
    }

    /// Проецирует точку `rhs` перспективной проекцией.
    ///
    /// Вычисляется произведение `self * (x, y, z, 1)`, после чего результат
    /// делится на свою компоненту `w`.
    #[inline]
    pub fn project_point3(&self, rhs: FixedVec3) -> FixedVec3 {
        let projected = self.mul_vec(FixedVec4::new(rhs.x, rhs.y, rhs.z, Fixed::ONE));
        let reciprocal = recip_or_zero(projected.w);
        FixedVec3::new(
            projected.x * reciprocal,
            projected.y * reciprocal,
            projected.z * reciprocal,
        )
    }

    /// Создаёт матрицу вида для левой системы координат.
    ///
    /// Камера находится в точке `eye` и смотрит в точку `center`, направление
    /// вверх задано вектором `up`. Если длина вектора направления равна нулю,
    /// возвращается единичная матрица.
    #[inline]
    pub fn look_at_lh(eye: FixedVec3, center: FixedVec3, up: FixedVec3) -> Self {
        Self::look_to_lh(eye, center - eye, up)
    }

    /// Создаёт матрицу вида для правой системы координат.
    ///
    /// Камера находится в точке `eye` и смотрит в точку `center`, направление
    /// вверх задано вектором `up`. Если длина вектора направления равна нулю,
    /// возвращается единичная матрица.
    #[inline]
    pub fn look_at_rh(eye: FixedVec3, center: FixedVec3, up: FixedVec3) -> Self {
        Self::look_to_rh(eye, center - eye, up)
    }

    /// Создаёт матрицу вида для левой системы координат по направлению.
    ///
    /// Камера находится в точке `eye` и смотрит в направлении `direction`,
    /// направление вверх задано вектором `up`. Если длина вектора направления
    /// равна нулю, возвращается единичная матрица.
    pub fn look_to_lh(eye: FixedVec3, direction: FixedVec3, up: FixedVec3) -> Self {
        let forward = direction.normalize_or_zero();
        if forward.length().is_zero() {
            return Self::IDENTITY;
        }

        let right = up.cross(forward).normalize_or_zero();
        let upwards = forward.cross(right);

        Self::from_cols(
            FixedVec4::new(right.x, upwards.x, forward.x, Fixed::ZERO),
            FixedVec4::new(right.y, upwards.y, forward.y, Fixed::ZERO),
            FixedVec4::new(right.z, upwards.z, forward.z, Fixed::ZERO),
            FixedVec4::new(
                -right.dot(eye),
                -upwards.dot(eye),
                -forward.dot(eye),
                Fixed::ONE,
            ),
        )
    }

    /// Создаёт матрицу вида для правой системы координат по направлению.
    ///
    /// Камера находится в точке `eye` и смотрит в направлении `direction`,
    /// направление вверх задано вектором `up`. Если длина вектора направления
    /// равна нулю, возвращается единичная матрица.
    pub fn look_to_rh(eye: FixedVec3, direction: FixedVec3, up: FixedVec3) -> Self {
        let forward = direction.normalize_or_zero();
        if forward.length().is_zero() {
            return Self::IDENTITY;
        }

        let right = forward.cross(up).normalize_or_zero();
        let upwards = right.cross(forward);

        Self::from_cols(
            FixedVec4::new(right.x, upwards.x, -forward.x, Fixed::ZERO),
            FixedVec4::new(right.y, upwards.y, -forward.y, Fixed::ZERO),
            FixedVec4::new(right.z, upwards.z, -forward.z, Fixed::ZERO),
            FixedVec4::new(
                -right.dot(eye),
                -upwards.dot(eye),
                forward.dot(eye),
                Fixed::ONE,
            ),
        )
    }

    /// Создаёт перспективную матрицу проекции для правой системы координат.
    ///
    /// Значения соответствуют вызову `gluPerspective`: `fov_y_radians` —
    /// угол обзора по вертикали в радианах, `aspect` — отношение сторон
    /// экрана, `near` и `far` — расстояния до ближней и дальней плоскостей
    /// отсечения.
    pub fn perspective_rh_gl(fov_y_radians: Fixed, aspect: Fixed, near: Fixed, far: Fixed) -> Self {
        let two = Fixed::from_int(2);
        let tangent = (fov_y_radians * Fixed::HALF).tan().unwrap_or(Fixed::ZERO);
        let focal = recip_or_zero(tangent);
        let inverse_range = recip_or_zero(far - near);

        Self::from_cols(
            FixedVec4::new(
                focal * recip_or_zero(aspect),
                Fixed::ZERO,
                Fixed::ZERO,
                Fixed::ZERO,
            ),
            FixedVec4::new(Fixed::ZERO, focal, Fixed::ZERO, Fixed::ZERO),
            // Матрица хранится по столбцам, поэтому строка `2` матрицы `glu`
            // разложена по столбцам: `z_axis.z` и `w_axis.z`.
            FixedVec4::new(
                Fixed::ZERO,
                Fixed::ZERO,
                -(far + near) * inverse_range,
                Fixed::NEG_ONE,
            ),
            FixedVec4::new(
                Fixed::ZERO,
                Fixed::ZERO,
                -two * far * near * inverse_range,
                Fixed::ZERO,
            ),
        )
    }

    /// Создаёт ортографическую матрицу проекции для правой системы координат.
    ///
    /// Значения соответствуют вызову `gluOrtho`: `left`, `right`, `bottom`,
    /// `top` — границы видимой области, `near` и `far` — расстояния до ближней
    /// и дальней плоскостей отсечения.
    pub fn orthographic_rh_gl(
        left: Fixed,
        right: Fixed,
        bottom: Fixed,
        top: Fixed,
        near: Fixed,
        far: Fixed,
    ) -> Self {
        let two = Fixed::from_int(2);
        let inverse_width = recip_or_zero(right - left);
        let inverse_height = recip_or_zero(top - bottom);
        let inverse_depth = recip_or_zero(far - near);

        Self::from_cols(
            FixedVec4::new(two * inverse_width, Fixed::ZERO, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, two * inverse_height, Fixed::ZERO, Fixed::ZERO),
            FixedVec4::new(Fixed::ZERO, Fixed::ZERO, -two * inverse_depth, Fixed::ZERO),
            FixedVec4::new(
                (right + left) * recip_or_zero(left - right),
                (top + bottom) * recip_or_zero(bottom - top),
                -(far + near) * inverse_depth,
                Fixed::ONE,
            ),
        )
    }

    /// Возвращает `true`, если все компоненты конечны.
    ///
    /// Тип [`Fixed`] не имеет представления бесконечности и `NaN`, поэтому
    /// результат всегда равен `true`.
    #[inline]
    pub fn is_finite(&self) -> bool {
        true
    }

    /// Возвращает `true`, если хотя бы одна компонента равна `NaN`.
    ///
    /// Тип [`Fixed`] не имеет представления `NaN`, поэтому результат всегда
    /// равен `false`.
    #[inline]
    pub fn is_nan(&self) -> bool {
        false
    }
}

/// Возвращает столбец матрицы с заданным индексом.
///
/// Индекс вне диапазона `0..4` даёт нулевой столбец.
#[inline]
fn matrix_column(matrix: &FixedMat4, index: usize) -> FixedVec4 {
    match index {
        0 => matrix.x_axis,
        1 => matrix.y_axis,
        2 => matrix.z_axis,
        3 => matrix.w_axis,
        _ => FixedVec4::ZERO,
    }
}

/// Возвращает элемент матрицы `matrix[row][column]`.
#[inline]
fn element(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    matrix_column(matrix, column)[row]
}

/// Возвращает минор матрицы: определитель подматрицы 3x3, полученной
/// удалением строки `row` и столбца `column`.
fn minor3(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    let mut rows = [0usize; 3];
    let mut columns = [0usize; 3];

    let mut row_index = 0;
    for index in 0..4 {
        if index != row {
            rows[row_index] = index;
            row_index += 1;
        }
    }

    let mut column_index = 0;
    for index in 0..4 {
        if index != column {
            columns[column_index] = index;
            column_index += 1;
        }
    }

    let first = matrix_column(matrix, columns[0]);
    let second = matrix_column(matrix, columns[1]);
    let third = matrix_column(matrix, columns[2]);

    let a = FixedVec3::new(first[rows[0]], first[rows[1]], first[rows[2]]);
    let b = FixedVec3::new(second[rows[0]], second[rows[1]], second[rows[2]]);
    let c = FixedVec3::new(third[rows[0]], third[rows[1]], third[rows[2]]);

    a.x * (b.y * c.z - b.z * c.y) - b.x * (a.y * c.z - a.z * c.y) + c.x * (a.y * b.z - a.z * b.y)
}

/// Возвращает алгебраическое дополнение элемента `matrix[row][column]`.
fn cofactor(matrix: &FixedMat4, row: usize, column: usize) -> Fixed {
    let minor = minor3(matrix, row, column);
    if (row + column).is_multiple_of(2) {
        minor
    } else {
        -minor
    }
}

/// Возвращает столбец обратной матрицы с индексом `index`.
///
/// Обратная матрица равна транспонированной матрице алгебраических дополнений,
/// делённой на определитель.
fn inverse_column(matrix: &FixedMat4, index: usize, reciprocal: Fixed) -> FixedVec4 {
    let x = cofactor(matrix, index, 0) * reciprocal;
    let y = cofactor(matrix, index, 1) * reciprocal;
    let z = cofactor(matrix, index, 2) * reciprocal;
    let w = cofactor(matrix, index, 3) * reciprocal;
    FixedVec4::new(x, y, z, w)
}

/// Возвращает покомпонентное частное двух векторов.
///
/// Деление на ноль даёт ноль вместо ошибки.
#[inline]
fn div_vec(lhs: FixedVec4, rhs: FixedVec4) -> FixedVec4 {
    FixedVec4::new(
        div_or_zero(lhs.x, rhs.x),
        div_or_zero(lhs.y, rhs.y),
        div_or_zero(lhs.z, rhs.z),
        div_or_zero(lhs.w, rhs.w),
    )
}

/// Возвращает столбцы матрицы поворота, соответствующей кватерниону.
///
/// Формула совпадает с используемой в модуле кватернионов, но продублирована
/// здесь, потому что модуль не предоставляет её наружу.
fn rotation_columns(rotation: FixedQuat) -> (FixedVec4, FixedVec4, FixedVec4) {
    let (x, y, z, w) = (rotation.x, rotation.y, rotation.z, rotation.w);
    let two = Fixed::from_int(2);
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let yz = y * z;
    let zx = z * x;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    (
        FixedVec4::new(
            Fixed::ONE - two * (yy + zz),
            two * (xy + wz),
            two * (zx - wy),
            Fixed::ZERO,
        ),
        FixedVec4::new(
            two * (xy - wz),
            Fixed::ONE - two * (xx + zz),
            two * (yz + wx),
            Fixed::ZERO,
        ),
        FixedVec4::new(
            two * (zx + wy),
            two * (yz - wx),
            Fixed::ONE - two * (xx + yy),
            Fixed::ZERO,
        ),
    )
}

/// Возвращает кватернион поворота, соответствующий столбцам матрицы.
///
/// Столбцы должны задавать ортогональный базис с положительным
/// ориентирующим объёмом.
fn quat_from_rotation_columns(
    x_axis: FixedVec3,
    y_axis: FixedVec3,
    z_axis: FixedVec3,
) -> FixedQuat {
    let m00 = x_axis.x;
    let m01 = y_axis.x;
    let m02 = z_axis.x;
    let m10 = x_axis.y;
    let m11 = y_axis.y;
    let m12 = z_axis.y;
    let m20 = x_axis.z;
    let m21 = y_axis.z;
    let m22 = z_axis.z;

    let trace = m00 + m11 + m22;

    if trace > Fixed::ZERO {
        let s = sqrt_or_zero(trace + Fixed::ONE) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m21 - m12) * reciprocal,
            (m02 - m20) * reciprocal,
            (m10 - m01) * reciprocal,
            s * QUARTER,
        )
    } else if m00 > m11 && m00 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m00 - m11 - m22) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            s * QUARTER,
            (m01 + m10) * reciprocal,
            (m02 + m20) * reciprocal,
            (m21 - m12) * reciprocal,
        )
    } else if m11 > m22 {
        let s = sqrt_or_zero(Fixed::ONE + m11 - m00 - m22) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m01 + m10) * reciprocal,
            s * QUARTER,
            (m12 + m21) * reciprocal,
            (m02 - m20) * reciprocal,
        )
    } else {
        let s = sqrt_or_zero(Fixed::ONE + m22 - m00 - m11) * Fixed::from_int(2);
        let reciprocal = recip_or_zero(s);
        FixedQuat::from_xyzw(
            (m02 + m20) * reciprocal,
            (m12 + m21) * reciprocal,
            s * QUARTER,
            (m10 - m01) * reciprocal,
        )
    }
}

impl Default for FixedMat4 {
    /// Возвращает единичную матрицу.
    #[inline]
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl core::fmt::Debug for FixedMat4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "FixedMat4({:?}, {:?}, {:?}, {:?})",
            self.x_axis, self.y_axis, self.z_axis, self.w_axis
        )
    }
}

impl core::fmt::Display for FixedMat4 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "({}, {}, {}, {})\n({}, {}, {}, {})\n({}, {}, {}, {})\n({}, {}, {}, {})",
            self.x_axis.x,
            self.y_axis.x,
            self.z_axis.x,
            self.w_axis.x,
            self.x_axis.y,
            self.y_axis.y,
            self.z_axis.y,
            self.w_axis.y,
            self.x_axis.z,
            self.y_axis.z,
            self.z_axis.z,
            self.w_axis.z,
            self.x_axis.w,
            self.y_axis.w,
            self.z_axis.w,
            self.w_axis.w,
        )
    }
}

impl Add for FixedMat4 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis + rhs.x_axis,
            self.y_axis + rhs.y_axis,
            self.z_axis + rhs.z_axis,
            self.w_axis + rhs.w_axis,
        )
    }
}

impl AddAssign for FixedMat4 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for FixedMat4 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_cols(
            self.x_axis - rhs.x_axis,
            self.y_axis - rhs.y_axis,
            self.z_axis - rhs.z_axis,
            self.w_axis - rhs.w_axis,
        )
    }
}

impl SubAssign for FixedMat4 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for FixedMat4 {
    type Output = Self;

    /// Выполняет **произведение матриц** `self * rhs`.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_mat(&rhs)
    }
}

impl MulAssign for FixedMat4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Mul<FixedVec4> for FixedMat4 {
    type Output = FixedVec4;

    #[inline]
    fn mul(self, rhs: FixedVec4) -> FixedVec4 {
        self.mul_vec(rhs)
    }
}

impl Mul<Fixed> for FixedMat4 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Fixed) -> Self {
        self.mul_scalar(rhs)
    }
}

impl MulAssign<Fixed> for FixedMat4 {
    #[inline]
    fn mul_assign(&mut self, rhs: Fixed) {
        *self = *self * rhs;
    }
}

impl Div<Fixed> for FixedMat4 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Fixed) -> Self {
        self.div_scalar(rhs)
    }
}

impl DivAssign<Fixed> for FixedMat4 {
    #[inline]
    fn div_assign(&mut self, rhs: Fixed) {
        *self = *self / rhs;
    }
}
