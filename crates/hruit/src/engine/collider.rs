//! Collider authoring data, with mesh-local bounds measured in metres.
use super::ComponentHooks;
use crate::three::{Aabb, Mat4, Mesh, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxColliderComponent {
    pub enabled: bool,
    pub center: Vec3,
    pub size: Vec3,
    pub is_trigger: bool,
    /// Membership bits and accepted membership bits (both sides must agree).
    pub collision_layer: u32,
    pub collision_mask: u32,
}
impl Default for BoxColliderComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            center: Vec3::ZERO,
            size: Vec3::ONE,
            is_trigger: false,
            collision_layer: 1,
            collision_mask: u32::MAX,
        }
    }
}
impl BoxColliderComponent {
    pub fn from_mesh(mesh: &Mesh) -> Option<Self> {
        let bounds = Aabb::from_mesh(mesh)?;
        Some(Self {
            center: (bounds.min + bounds.max) * 0.5,
            size: bounds.max - bounds.min,
            ..Default::default()
        })
    }
    pub fn world_bounds(self, world: Mat4) -> Option<Aabb> {
        if !self.enabled
            || !self.center.is_finite()
            || !self.size.is_finite()
            || self.size.min_element() < 0.
        {
            return None;
        }
        (Aabb {
            min: self.center - self.size * 0.5,
            max: self.center + self.size * 0.5,
        })
        .transformed(world)
    }
}
impl ComponentHooks for BoxColliderComponent {}

/// References imported geometry; bounds are broad-phase only, not a mesh solver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectColliderComponent {
    pub mesh: usize,
    pub bounds: BoxColliderComponent,
    pub convex: bool,
}
impl ObjectColliderComponent {
    pub fn from_mesh(mesh_id: usize, mesh: &Mesh) -> Option<Self> {
        Some(Self {
            mesh: mesh_id,
            bounds: BoxColliderComponent::from_mesh(mesh)?,
            convex: false,
        })
    }
}
impl ComponentHooks for ObjectColliderComponent {}
