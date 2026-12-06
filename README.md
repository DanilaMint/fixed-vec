# fixed-vec

Fixed-point mathematics modelled after the [`glam`](https://docs.rs/glam) library.

The crate provides vectors, matrices, a quaternion and an affine transform built
on top of the [`Fixed`](https://docs.rs/fixed96q32) scalar of the `fixed96q32`
crate (1 sign bit, 95 integral bits and 32 fractional bits).

## Types

| Type             | `glam` counterpart | Description                        |
| ---------------- | ------------------ | ---------------------------------- |
| `FixedVec2`      | `Vec2`             | Two component vector               |
| `FixedVec3`      | `Vec3`             | Three component vector             |
| `FixedVec4`      | `Vec4`             | Four component vector              |
| `FixedMat2`      | `Mat2`             | 2x2 matrix                         |
| `FixedMat3`      | `Mat3`             | 3x3 matrix                         |
| `FixedMat4`      | `Mat4`             | 4x4 matrix                         |
| `FixedQuat`      | `Quat`             | Quaternion                         |
| `FixedAffine3A`  | `Affine3A`         | Affine transform                   |
| `FixedEulerRot`  | `EulerRot`         | Order of the Euler rotations       |

## Conventions

* vectors and matrices are stored in column-major order, exactly like in `glam`;
* a matrix `m` transforms a point `v` as `m * v`, that is, the result is the
  linear combination of the columns of the matrix with the coefficients taken
  from `v`;
* the `*` operator of the matrices means the matrix product, while the
  component-wise multiplication is available through the `mul` method;
* the arithmetic is fixed-point: the intermediate values are truncated towards
  zero, so the results of the computations may differ from the floating point
  ones by an amount of the order of `1e-9`.

## Example

```rust
use fixed_vec::{FixedMat4, FixedQuat, FixedVec3};

let rotation = FixedQuat::from_rotation_z(std::f64::consts::FRAC_PI_2.try_into().unwrap());
let matrix = FixedMat4::from_rotation_translation(
    rotation,
    FixedVec3::new(
        1.0.try_into().unwrap(),
        2.0.try_into().unwrap(),
        3.0.try_into().unwrap(),
    ),
);

let point = FixedVec3::new(
    1.0.try_into().unwrap(),
    0.0.try_into().unwrap(),
    0.0.try_into().unwrap(),
);

let transformed = matrix.transform_point3(point);
assert!((transformed.x.to_f64() - 1.0).abs() < 1e-9);
assert!((transformed.y.to_f64() - 3.0).abs() < 1e-9);
```

## Features

* the crate is `no_std`;
* the API mirrors `glam`, so moving from the floating point arithmetic is a
  matter of replacing the scalar type;
* every type supports `Copy`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Debug` and
  `Display`;
* the values of the types of `glam` can be converted into the types of the
  crate: the feature `glam` is enabled by default;
* the documentation of every method explains the rounding behaviour of the
  fixed-point arithmetic.

## Differences from `glam`

* the alignment aware variants are missing (`Vec3A`, `Vec4A`, `Mat3A`, `Mat4A`):
  the `Fixed` scalar already occupies 16 bytes and is aligned to 16 bytes; the
  values of `Vec3A` and `Mat3A` can nevertheless be converted into the types of
  the crate;
* the integer and boolean vector variants are missing (`I8Vec*`, `U8Vec*`,
  `I16Vec*`, `U16Vec*`, `IVec*`, `UVec*`, `I64Vec*`, `U64Vec*`, `ISizeVec*`,
  `USizeVec*`, `BVec*`) as well as the `f64` variants (`DVec*`, `DQuat`,
  `DMat*`): the fixed-point arithmetic has no separate integer type; the values
  of the integer and of the `f64` variants can nevertheless be converted into
  the types of the crate;
* the swizzle fields (`v.xy`, `v.xyz` and alike) are missing: they require
  macros with unstable capabilities;
* the `Fixed` type has no representation of `NaN` and of the infinities, so
  `is_finite` always returns `true` and `is_nan` always returns `false`;
* the computations that produce `NaN` in `glam` (a division by zero, the square
  root of a negative number, the reciprocal of zero) give zero here, or they
  return `Option` when the result is undefined.

## Преобразования из `glam`

Фича `glam`, включённая по умолчанию, добавляет преобразования из типов
библиотеки `glam` в типы крейта:

| Типы `glam`                              | Типы крейта                 | Преобразование |
| ---------------------------------------- | --------------------------- | -------------- |
| `Vec2`, `Vec3`, `Vec4`, `Vec3A`         | `FixedVec2`, `FixedVec3`, `FixedVec4` | `TryFrom`      |
| `DVec2`, `DVec3`, `DVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `TryFrom`      |
| `I8Vec2`, `I8Vec3`, `I8Vec4`             | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U8Vec2`, `U8Vec3`, `U8Vec4`             | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `I16Vec2`, `I16Vec3`, `I16Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U16Vec2`, `U16Vec3`, `U16Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `IVec2`, `IVec3`, `IVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `UVec2`, `UVec3`, `UVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `I64Vec2`, `I64Vec3`, `I64Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U64Vec2`, `U64Vec3`, `U64Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `ISizeVec2`, `ISizeVec3`, `ISizeVec4`    | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `USizeVec2`, `USizeVec3`, `USizeVec4`    | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `Mat2`, `Mat3`, `Mat4`, `Mat3A`          | `FixedMat2`, `FixedMat3`, `FixedMat4` | `TryFrom`      |
| `DMat2`, `DMat3`, `DMat4`                | `FixedMat2`, `FixedMat3`, `FixedMat4` | `TryFrom`      |
| `Quat`, `DQuat`                          | `FixedQuat`                 | `TryFrom`      |
| `Affine3`, `Affine3A`, `DAffine3`        | `FixedAffine3A`             | `TryFrom`      |

```rust
use fixed_vec::FixedVec3;
use glam::Vec3;

let vector = FixedVec3::try_from(Vec3::new(1.0, 2.0, 3.0)).unwrap();
assert_eq!(vector.x.to_f64(), 1.0);
```

Плавающие компоненты округляются к ближайшему representable значению типа
`Fixed`, поэтому преобразование возвращает ошибку `ConversionError` для `NaN`,
бесконечностей и значений вне representable диапазона. Целочисленные
компоненты преобразуются точно, поэтому для них используется `From`.

Фичу можно отключить, если преобразования из `glam` не нужны:

```toml
[dependencies]
fixed-vec = { version = "0.1", default-features = false }
```

## Преобразования из `bevy_math`

Фича `bevymath` (выключена по умолчанию) добавляет преобразования из типов
библиотеки `bevy_math` в типы крейта:

| Типы `bevy_math`                        | Типы крейта                 | Преобразование |
| ---------------------------------------- | --------------------------- | -------------- |
| `Vec2`, `Vec3`, `Vec4`, `Vec3A`         | `FixedVec2`, `FixedVec3`, `FixedVec4` | `TryFrom`      |
| `DVec2`, `DVec3`, `DVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `TryFrom`      |
| `I8Vec2`, `I8Vec3`, `I8Vec4`             | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U8Vec2`, `U8Vec3`, `U8Vec4`             | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `I16Vec2`, `I16Vec3`, `I16Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U16Vec2`, `U16Vec3`, `U16Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `IVec2`, `IVec3`, `IVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `UVec2`, `UVec3`, `UVec4`                | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `I64Vec2`, `I64Vec3`, `I64Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `U64Vec2`, `U64Vec3`, `U64Vec4`          | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `ISizeVec2`, `ISizeVec3`, `ISizeVec4`    | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `USizeVec2`, `USizeVec3`, `USizeVec4`    | `FixedVec2`, `FixedVec3`, `FixedVec4` | `From`         |
| `Mat2`, `Mat3`, `Mat4`, `Mat3A`          | `FixedMat2`, `FixedMat3`, `FixedMat4` | `TryFrom`      |
| `DMat2`, `DMat3`, `DMat4`                | `FixedMat2`, `FixedMat3`, `FixedMat4` | `TryFrom`      |
| `Quat`, `DQuat`                          | `FixedQuat`                 | `TryFrom`      |
| `Affine3`, `Affine3A`, `DAffine3`        | `FixedAffine3A`             | `TryFrom`      |

```rust,ignore
use fixed_vec::FixedVec3;
use bevymath::Vec3;

let vector = FixedVec3::try_from(Vec3::new(1.0, 2.0, 3.0)).unwrap();
assert_eq!(vector.x.to_f64(), 1.0);
```

Правила округления и ошибки те же, что и у преобразований из `glam`.

Типы `bevy_math` — это реэкспорты `glam`, поэтому фича `bevymath` подключает
дополнительную зависимость на ту же версию `glam`: без неё библиотека
`bevy_math` собирается только с целочисленными векторами `i32` и `u32`.

### Обратные преобразования

Обратные преобразования реализованы трейтом `From`:

| Типы крейта                 | Типы `bevy_math`                        | Преобразование |
| --------------------------- | --------------------------------------- | -------------- |
| `FixedVec2`, `FixedVec3`, `FixedVec4` | `Vec2`, `Vec3`, `Vec3A`, `Vec4` | `From`         |
| `FixedVec2`, `FixedVec3`, `FixedVec4` | `DVec2`, `DVec3`, `DVec4`   | `From`         |
| `FixedMat2`, `FixedMat3`, `FixedMat4` | `Mat2`, `Mat3`, `Mat3A`, `Mat4` | `From`  |
| `FixedMat2`, `FixedMat3`, `FixedMat4` | `DMat2`, `DMat3`, `DMat4`   | `From`         |
| `FixedQuat`                 | `Quat`, `DQuat`                          | `From`         |
| `FixedAffine3A`             | `Affine3`, `Affine3A`, `DAffine3`        | `From`         |

```rust,ignore
use fixed_vec::FixedVec3;
use bevymath::Vec3;

let vector = FixedVec3::new(
    1.0.try_into().unwrap(),
    2.0.try_into().unwrap(),
    3.0.try_into().unwrap(),
);
let vector = Vec3::from(vector);
assert_eq!(vector.x, 1.0);
```

Диапазон значений типа `Fixed` всегда помещается в диапазоны типов `f32` и
`f64`, поэтому преобразования не могут завершиться ошибкой: теряется только
точность, так как мантисса типов `f32` и `f64` короче, чем у типа `Fixed`.

## Accessing the values as `f64`

The scalar values of the vectors are available in the `f64` form through the
methods with the `_f64` suffix: `x_f64()`, `y_f64()`, `z_f64()`, `w_f64()`,
`to_array_f64()`, `dot_f64()`, `length_f64()`, `length_squared_f64()`,
`distance_f64()` and `distance_squared_f64()`.

```rust
use fixed_vec::FixedVec3;

let vector = FixedVec3::new(
    3.0.try_into().unwrap(),
    4.0.try_into().unwrap(),
    0.0.try_into().unwrap(),
);

assert_eq!(vector.length_f64(), 5.0);
assert_eq!(vector.x_f64(), 3.0);
```

The geometry is computed in the fixed-point arithmetic and only then converted,
so the `f64` methods agree with the fixed-point ones to the last bit.

## License

Licensed under the MIT License, see [LICENSE](LICENSE).
