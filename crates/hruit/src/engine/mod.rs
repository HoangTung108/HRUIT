//! Unity-inspired runtime API implemented with Rust ownership and handles.

pub mod application;
pub mod collider;
pub mod component;
pub mod components;
pub use collider::{BoxColliderComponent, ObjectColliderComponent};
pub mod debug;
pub mod guit;
pub mod input;
pub mod light;
pub mod object;
pub mod physics;
pub mod resources;
pub mod runtime;
pub mod scene;
pub mod simulation;
pub use simulation::Simulation;
pub mod time;

pub use application::{Application, Engine};
pub use component::{Component, ComponentContext, ComponentHooks};
pub use components::{
    AudioSourceComponent, CameraComponent, ColliderComponent, LightComponent, LightType,
    MeshRendererComponent, RigidbodyComponent, TransformComponent,
};
pub use input::{InputState, Key};
pub use object::{GameObject, ObjectId};
pub use resources::{
    ResourceEntry, ResourceError, ResourceId, ResourceKind, ResourceRegistry, Resources,
};
pub use runtime::{CallbackQueue, JobHandle, JobSystem};
pub use scene::{Scene, SceneId, SceneManager};
pub use time::Time;
