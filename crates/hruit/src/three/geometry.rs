//! Conservative bounds/culling and two-sided triangle picking in world units.
use crate::three::{Mat4, Mesh, Model, Ray, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}
impl Aabb {
    pub fn from_mesh(mesh: &Mesh) -> Option<Self> {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for vertex in &mesh.vertices {
            let point = Vec3::from(vertex.position);
            if !point.is_finite() {
                return None;
            }
            min = min.min(point);
            max = max.max(point);
        }
        min.is_finite().then_some(Self { min, max })
    }
    pub fn transformed(self, world: Mat4) -> Option<Self> {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for x in [self.min.x, self.max.x] {
            for y in [self.min.y, self.max.y] {
                for z in [self.min.z, self.max.z] {
                    let point = world.transform_point3(Vec3::new(x, y, z));
                    if !point.is_finite() {
                        return None;
                    }
                    min = min.min(point);
                    max = max.max(point);
                }
            }
        }
        Some(Self { min, max })
    }
    pub fn intersect_ray(self, ray: Ray) -> Option<f32> {
        if !ray.origin.is_finite()
            || !ray.direction.is_finite()
            || ray.direction.length_squared() == 0.0
        {
            return None;
        }
        let mut near = 0.0_f32;
        let mut far = f32::INFINITY;
        for axis in 0..3 {
            let direction = ray.direction[axis];
            let origin = ray.origin[axis];
            if direction == 0.0 {
                if origin < self.min[axis] || origin > self.max[axis] {
                    return None;
                }
                continue;
            }
            let a = (self.min[axis] - origin) / direction;
            let b = (self.max[axis] - origin) / direction;
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
        Some(near)
    }
}

pub struct Frustum {
    planes: [glam::Vec4; 6],
}
impl Frustum {
    /// OpenGL view-projection matrix, depth [-1,1].
    pub fn from_matrix(matrix: Mat4) -> Option<Self> {
        if !matrix.is_finite() || matrix.determinant().abs() < 1e-20 {
            return None;
        }
        let r3 = matrix.row(3);
        Some(Self {
            planes: [
                r3 + matrix.row(0),
                r3 - matrix.row(0),
                r3 + matrix.row(1),
                r3 - matrix.row(1),
                r3 + matrix.row(2),
                r3 - matrix.row(2),
            ],
        })
    }
    pub fn intersects(self: &Self, bounds: Aabb) -> bool {
        self.planes.iter().all(|plane| {
            let positive = Vec3::new(
                if plane.x >= 0.0 {
                    bounds.max.x
                } else {
                    bounds.min.x
                },
                if plane.y >= 0.0 {
                    bounds.max.y
                } else {
                    bounds.min.y
                },
                if plane.z >= 0.0 {
                    bounds.max.z
                } else {
                    bounds.min.z
                },
            );
            plane.truncate().dot(positive) + plane.w >= -1e-5
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub instance: usize,
    pub triangle: usize,
    pub distance: f32,
    pub position: Vec3,
    pub normal: Vec3,
}

/// Nearest two-sided triangle hit; limits are world distances along the ray.
/// Linear triangle traversal after AABB rejection; no BVH yet.
pub fn raycast(model: &Model, ray: Ray, near: f32, far: f32) -> Option<RayHit> {
    if !near.is_finite()
        || near < 0.0
        || far.is_nan()
        || far < near
        || !ray.origin.is_finite()
        || !ray.direction.is_finite()
    {
        return None;
    }
    let direction = ray.direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return None;
    }
    let ray = Ray {
        origin: ray.origin,
        direction,
    };
    let mut closest = far;
    let mut hit = None;
    for (instance_index, instance) in model.instances.iter().enumerate() {
        let Some(mesh) = model.meshes.get(instance.mesh) else {
            continue;
        };
        let Some(bounds) =
            Aabb::from_mesh(mesh).and_then(|bounds| bounds.transformed(instance.world))
        else {
            continue;
        };
        if bounds
            .intersect_ray(ray)
            .map_or(true, |distance| distance > closest)
        {
            continue;
        }
        for (triangle, indices) in mesh.indices.chunks_exact(3).enumerate() {
            let (Some(a), Some(b), Some(c)) = (
                mesh.vertices.get(indices[0] as usize),
                mesh.vertices.get(indices[1] as usize),
                mesh.vertices.get(indices[2] as usize),
            ) else {
                continue;
            };
            let a = instance.world.transform_point3(Vec3::from(a.position));
            let b = instance.world.transform_point3(Vec3::from(b.position));
            let c = instance.world.transform_point3(Vec3::from(c.position));
            let edge1 = b - a;
            let edge2 = c - a;
            let p = direction.cross(edge2);
            let determinant = edge1.dot(p);
            if determinant.abs() <= f32::EPSILON * edge1.length() * edge2.length() {
                continue;
            }
            let inverse = 1.0 / determinant;
            let offset = ray.origin - a;
            let u = offset.dot(p) * inverse;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = offset.cross(edge1);
            let v = direction.dot(q) * inverse;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let distance = edge2.dot(q) * inverse;
            if distance.is_finite() && distance >= near && distance <= closest {
                closest = distance;
                hit = Some(RayHit {
                    instance: instance_index,
                    triangle,
                    distance,
                    position: ray.origin + direction * distance,
                    normal: edge1.cross(edge2).normalize_or_zero(),
                });
            }
        }
    }
    hit
}
