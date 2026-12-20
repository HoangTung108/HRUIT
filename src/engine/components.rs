//! Standard gameplay components inspired by common Unity runtime components.

use super::{
    component::ComponentHooks,
    physics::{BodyType, Collider},
    ObjectId,
};
use crate::{
    graphics::{Color, MaterialId, TextureId, Vec3},
    space::{Bounds, Transform3d},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformComponent {
    pub local: Transform3d,
    pub parent: Option<ObjectId>,
}
impl Default for TransformComponent {
    fn default() -> Self {
        Self {
            local: Transform3d::default(),
            parent: None,
        }
    }
}
impl ComponentHooks for TransformComponent {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraComponent {
    pub enabled: bool,
    pub orthographic: bool,
    pub field_of_view: f32,
    pub near_clip: f32,
    pub far_clip: f32,
    pub orthographic_size: f32,
}
impl Default for CameraComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            orthographic: false,
            field_of_view: 60.0,
            near_clip: 0.1,
            far_clip: 1000.0,
            orthographic_size: 5.0,
        }
    }
}
impl ComponentHooks for CameraComponent {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshRendererComponent {
    pub enabled: bool,
    pub material: MaterialId,
    pub texture: Option<TextureId>,
    pub bounds: Bounds,
}
impl Default for MeshRendererComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            material: MaterialId(0),
            texture: None,
            bounds: Bounds {
                center: Vec3::ZERO,
                extents: Vec3::new(0.5, 0.5, 0.5),
            },
        }
    }
}
impl ComponentHooks for MeshRendererComponent {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightType {
    Directional,
    Point,
    Spot,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightComponent {
    pub enabled: bool,
    pub kind: LightType,
    pub color: Color,
    pub intensity: f32,
    pub range: f32,
}
impl Default for LightComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            kind: LightType::Directional,
            color: Color::WHITE,
            intensity: 1.0,
            range: 10.0,
        }
    }
}
impl ComponentHooks for LightComponent {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidbodyComponent {
    pub body_type: BodyType,
    pub mass: f32,
    pub velocity: Vec3,
    pub use_gravity: bool,
}
impl Default for RigidbodyComponent {
    fn default() -> Self {
        Self {
            body_type: BodyType::Dynamic,
            mass: 1.0,
            velocity: Vec3::ZERO,
            use_gravity: true,
        }
    }
}
impl ComponentHooks for RigidbodyComponent {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderComponent {
    pub collider: Collider,
    pub is_trigger: bool,
}
impl Default for ColliderComponent {
    fn default() -> Self {
        Self {
            collider: Collider::default(),
            is_trigger: false,
        }
    }
}
impl ComponentHooks for ColliderComponent {}

#[derive(Clone, Debug, PartialEq)]
pub struct AudioSourceComponent {
    pub enabled: bool,
    pub volume: f32,
    pub loop_audio: bool,
    pub clip: Option<String>,
}
impl Default for AudioSourceComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 1.0,
            loop_audio: false,
            clip: None,
        }
    }
}
impl ComponentHooks for AudioSourceComponent {}
