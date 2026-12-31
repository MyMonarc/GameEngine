//! Núcleo de simulación: sin dependencias y sin asignaciones por frame.
pub mod camera;
pub mod combat;
pub mod events;
pub mod ffi;
pub mod grid;
pub mod math;
pub mod perf;
pub mod pool;
pub mod save;
pub mod time;
pub mod world;

#[cfg(test)]
mod tests;
