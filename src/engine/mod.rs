//! Unity-inspired runtime API implemented with Rust ownership and handles.

pub mod application;
pub mod component;
pub mod debug;
pub mod guit;
pub mod input;
pub mod object;
pub mod physics;
pub mod resources;
pub mod scene;
pub mod time;

pub use application::{Application, Engine};
pub use component::{Component, ComponentContext, ComponentHooks};
pub use input::{InputState, Key};
pub use object::{GameObject, ObjectId};
pub use resources::Resources;
pub use scene::{Scene, SceneId, SceneManager};
pub use time::Time;
