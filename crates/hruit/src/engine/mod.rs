//! Unity-inspired runtime API implemented with Rust ownership and handles.

pub mod application;
pub mod animation;
pub mod material;
pub use animation::{AnimationClip, PositionKey, AnimatorComponent, AnimationSession};
pub use material::PbrMaterialComponent;
pub use crate::core::player::PlayerScene;
pub mod diagnostics;
pub mod schedule;
pub use diagnostics::{FrameHistory, FrameStats};
pub use schedule::{Plugin, Stage};
pub use crate::graphics::{Vec2 as Vector2, Vec3 as Vector3, Quat as Quaternion};
pub mod collider;
pub mod component;
pub mod components;
pub use collider::{BoxColliderComponent, ObjectColliderComponent};
pub mod debug;
pub mod guit;
pub mod input;
pub mod light;
pub mod object;
pub mod oop;
pub mod physics;
pub mod resources;
pub mod runtime;
pub mod scene;
pub mod script;
pub mod simulation;
pub use simulation::Simulation;
pub mod time;
/// Unified graphics namespace. New code should use `hruit::engine::three`.
pub use crate::three;
/// Unified GUI namespace. New code should use `hruit::engine::gui`.
pub use hruit_gui as gui;
/// Unified facade: `use hruit::engine::*` exposes runtime, three and GUI APIs.
/// Submodules remain available when an explicit namespace is preferred.
pub use crate::three::*;
pub use hruit_gui::{Island, IslandMode, Theme};
pub use hruit_gui::prelude::{Action, GuiTheme, Icon, Metrics, Motion, NoticeKind, Notifications,
    Palette, PropertyGrid, Tab};
pub mod templates;
pub mod standard;
pub use standard::{Debug, FrameContext, HMath, HDebug, HFrameContext, Mathf};

pub use application::{Application, Engine};
pub use component::{Component, ComponentContext, ComponentHooks};
pub use components::{
    AudioSourceComponent, CameraComponent, ColliderComponent, LightComponent, LightType,
    MeshRendererComponent, RigidbodyComponent, TransformComponent,
};
pub use input::{InputState, Key};
pub use object::{GameObject, ObjectId};
pub use oop::{GameObjectBuilder, MonoBehaviour, Object, Prefab};
pub use resources::{
    ResourceEntry, ResourceError, ResourceId, ResourceKind, ResourceRegistry, Resources,
};
pub use runtime::{CallbackQueue, JobHandle, JobSystem};
pub use scene::{Scene, SceneId, SceneManager};
pub use script::{Behaviour, BehaviourComponent, Rotator, Script, ScriptCompiler, ScriptComponent, ScriptContext};
pub use time::Time;
