//! Hruit engine facade: engine, three, GUI, resources and application builds.
pub use egui;
pub mod three;
#[cfg(feature = "desktop")]
pub use eframe as desktop;
pub use hruit_gui as gui;
pub use hruit_gui::{Island, IslandMode, Theme};
pub mod cli;
pub mod core;
pub mod engine;
pub mod graphics;
pub use core::{build, console, hra, package, perf, player};
pub mod editor;
pub use engine::{guit, physics};
pub mod platform;
pub mod renderer;
pub mod space;
