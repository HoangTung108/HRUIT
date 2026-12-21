//! Standard gameplay components inspired by common Unity runtime components.

use super::{
    component::ComponentHooks,
    physics::{BodyType, Collider},
    ObjectId,
};
use crate::{
    graphics::{MaterialId, TextureId, Vec3},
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
    pub show_frustum: bool,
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
            show_frustum: true,
        }
    }
}
impl ComponentHooks for CameraComponent {}
impl CameraComponent {
    pub fn frustum_corners(
        self,
        world: crate::three::Mat4,
        aspect: f32,
    ) -> Option<[crate::three::Vec3; 8]> {
        if !aspect.is_finite()
            || aspect <= 0.
            || self.near_clip <= 0.
            || self.far_clip <= self.near_clip
        {
            return None;
        }
        let projection = if self.orthographic {
            if !self.orthographic_size.is_finite() || self.orthographic_size <= 0. {
                return None;
            }
            let h = self.orthographic_size;
            crate::three::Mat4::orthographic_rh_gl(
                -h * aspect,
                h * aspect,
                -h,
                h,
                self.near_clip,
                self.far_clip,
            )
        } else {
            if !self.field_of_view.is_finite() || !(0.1..179.).contains(&self.field_of_view) {
                return None;
            }
            crate::three::Mat4::perspective_rh_gl(
                self.field_of_view.to_radians(),
                aspect,
                self.near_clip,
                self.far_clip,
            )
        };
        let inverse = world * projection.inverse();
        if !inverse.is_finite() {
            return None;
        }
        Some(
            [
                [-1., -1., -1.],
                [1., -1., -1.],
                [1., 1., -1.],
                [-1., 1., -1.],
                [-1., -1., 1.],
                [1., -1., 1.],
                [1., 1., 1.],
                [-1., 1., 1.],
            ]
            .map(|p| inverse.project_point3(crate::three::Vec3::from(p))),
        )
    }
}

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

pub use super::light::{LightComponent, LightType};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidbodyComponent {
    pub body_type: BodyType,
    pub mass: f32,
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub use_gravity: bool,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub ccd: bool,
}
impl Default for RigidbodyComponent {
    fn default() -> Self {
        Self {
            body_type: BodyType::Dynamic,
            mass: 1.0,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            use_gravity: true,
            friction: 0.6,
            restitution: 0.0,
            linear_damping: 0.05,
            angular_damping: 0.05,
            ccd: true,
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
