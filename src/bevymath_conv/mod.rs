//! Преобразования между типами библиотеки
//! [`bevy_math`](https://docs.rs/bevy_math) и типами текущего крейта.
//!
//! Модуль доступен только при включённой фиче `bevymath`.
//!
//! Преобразования разделены на два направления:
//!
//! * [`from_bevymath`] — преобразования из типов `bevy_math` в типы крейта;
//! * [`to_bevymath`] — преобразования из типов крейта в типы `bevy_math`.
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

mod from_bevymath;
mod to_bevymath;
