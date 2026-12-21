//! Small Rust-native model/render package. This is not a complete three.js port.
pub mod camera;
pub mod geometry;
pub mod import_space;
pub mod lighting;
pub mod model;
pub mod opengl;
pub mod scene;
pub mod texture;
pub use camera::{PerspectiveCamera, Ray};
pub use geometry::{raycast, Aabb, Frustum, RayHit};
pub use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
pub use model::{load_glb, Instance, Material, Mesh, Model, Vertex};
pub use scene::{NodeId, NodeKind, SceneGraph};
pub use texture::Texture;

/// Group opaque instances by shared mesh/material for indexed instanced draws.
pub fn batches(instances: &[Instance]) -> std::collections::BTreeMap<(usize, usize), Vec<Mat4>> {
    let mut result = std::collections::BTreeMap::new();
    for instance in instances {
        result
            .entry((instance.mesh, instance.material))
            .or_insert_with(Vec::new)
            .push(instance.world);
    }
    result
}

/// Separate reflected transforms so single-sided rasterization keeps outward faces.
pub fn winding_batches(
    instances: &[Instance],
) -> std::collections::BTreeMap<(usize, usize, bool), Vec<Mat4>> {
    let mut groups = std::collections::BTreeMap::new();
    for instance in instances {
        groups
            .entry((
                instance.mesh,
                instance.material,
                instance.world.determinant() < 0.,
            ))
            .or_insert_with(Vec::new)
            .push(instance.world);
    }
    groups
}
