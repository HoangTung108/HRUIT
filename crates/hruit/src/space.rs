//! World/local coordinate primitives used by transforms, cameras and physics.

use crate::graphics::{Quat, Transform, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    #[default]
    World,
    Local,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform3d {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for Transform3d {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::default(),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}
impl From<Transform> for Transform3d {
    fn from(value: Transform) -> Self {
        Self {
            position: value.translation,
            rotation: value.rotation,
            scale: value.scale,
        }
    }
}
impl From<Transform3d> for Transform {
    fn from(value: Transform3d) -> Self {
        Self {
            translation: value.position,
            rotation: value.rotation,
            scale: value.scale,
        }
    }
}
impl Transform3d {
    pub fn composed(parent: Self, local: Self) -> Self {
        Self {
            position: parent.transform_point(local.position),
            rotation: parent.rotation.mul(local.rotation),
            scale: Vec3::new(
                parent.scale.x * local.scale.x,
                parent.scale.y * local.scale.y,
                parent.scale.z * local.scale.z,
            ),
        }
    }

    pub fn world_point(self, parent: Option<Self>, local: Vec3) -> Vec3 {
        match parent {
            Some(parent) => Self::composed(parent, self).transform_point(local),
            None => self.transform_point(local),
        }
    }

    pub fn translated(mut self, delta: Vec3, space: Space) -> Self {
        match space {
            Space::World => {
                self.position.x += delta.x;
                self.position.y += delta.y;
                self.position.z += delta.z;
            }
            Space::Local => {
                let delta = self.rotation.rotate_vec3(delta);
                self.position.x += delta.x;
                self.position.y += delta.y;
                self.position.z += delta.z;
            }
        }
        self
    }
    pub fn transform_point(self, local: Vec3) -> Vec3 {
        let scaled = Vec3::new(
            local.x * self.scale.x,
            local.y * self.scale.y,
            local.z * self.scale.z,
        );
        let rotated = self.rotation.rotate_vec3(scaled);
        Vec3::new(
            self.position.x + rotated.x,
            self.position.y + rotated.y,
            self.position.z + rotated.z,
        )
    }
    pub fn inverse_transform_point(self, world: Vec3) -> Vec3 {
        let relative = Vec3::new(
            world.x - self.position.x,
            world.y - self.position.y,
            world.z - self.position.z,
        );
        let unrotated = self.rotation.conjugate().rotate_vec3(relative);
        Vec3::new(
            unrotated.x / self.scale.x.max(f32::EPSILON),
            unrotated.y / self.scale.y.max(f32::EPSILON),
            unrotated.z / self.scale.z.max(f32::EPSILON),
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}
impl Ray {
    pub fn normalized(self) -> Self { Self { origin: self.origin, direction: self.direction.normalized() } }
    pub fn closest_point(self, point: Vec3) -> Vec3 { self.at(self.direction.dot(point.sub(self.origin)).max(0.0)) }
    pub fn distance_to_point(self, point: Vec3) -> f32 { self.closest_point(point).distance(point) }
    pub fn intersect_sphere(self, center: Vec3, radius: f32) -> Option<f32> {
        if radius < 0.0 || !radius.is_finite() { return None; }
        let offset = self.origin.sub(center); let a = self.direction.dot(self.direction);
        if a <= f32::EPSILON { return None; }
        let b = 2.0 * offset.dot(self.direction); let c = offset.dot(offset) - radius * radius;
        let discriminant = b*b - 4.0*a*c; if discriminant < 0.0 { return None; }
        let root = discriminant.sqrt(); let near = (-b-root)/(2.0*a); let far = (-b+root)/(2.0*a);
        if near >= 0.0 { Some(near) } else if far >= 0.0 { Some(far) } else { None }
    }
    pub fn at(self, distance: f32) -> Vec3 {
        Vec3::new(
            self.origin.x + self.direction.x * distance,
            self.origin.y + self.direction.y * distance,
            self.origin.z + self.direction.z * distance,
        )
    }

    /// Returns the first non-negative hit distance against an axis-aligned box.
    pub fn intersect_bounds(self, bounds: Bounds) -> Option<f32> {
        let min = bounds.min();
        let max = bounds.max();
        let mut near = 0.0_f32;
        let mut far = f32::INFINITY;
        for (origin, direction, low, high) in [
            (self.origin.x, self.direction.x, min.x, max.x),
            (self.origin.y, self.direction.y, min.y, max.y),
            (self.origin.z, self.direction.z, min.z, max.z),
        ] {
            if direction.abs() <= f32::EPSILON {
                if origin < low || origin > high {
                    return None;
                }
                continue;
            }
            let mut axis_near = (low - origin) / direction;
            let mut axis_far = (high - origin) / direction;
            if axis_near > axis_far {
                std::mem::swap(&mut axis_near, &mut axis_far);
            }
            near = near.max(axis_near);
            far = far.min(axis_far);
            if near > far {
                return None;
            }
        }
        (far >= 0.0).then_some(near.max(0.0))
    }

    /// Intersects the ray with a plane defined by `normal · point + distance = 0`.
    pub fn intersect_plane(self, plane: Plane) -> Option<f32> {
        let denominator = plane.normal.dot(self.direction);
        if denominator.abs() <= f32::EPSILON {
            return None;
        }
        let distance = -(plane.normal.dot(self.origin) + plane.distance) / denominator;
        (distance >= 0.0).then_some(distance)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub distance: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub center: Vec3,
    pub extents: Vec3,
}
impl Bounds {
    pub fn min(self) -> Vec3 {
        Vec3::new(
            self.center.x - self.extents.x,
            self.center.y - self.extents.y,
            self.center.z - self.extents.z,
        )
    }
    pub fn max(self) -> Vec3 {
        Vec3::new(
            self.center.x + self.extents.x,
            self.center.y + self.extents.y,
            self.center.z + self.extents.z,
        )
    }
    pub fn contains(self, point: Vec3) -> bool {
        let min = self.min();
        let max = self.max();
        point.x >= min.x
            && point.x <= max.x
            && point.y >= min.y
            && point.y <= max.y
            && point.z >= min.z
            && point.z <= max.z
    }
    pub fn size(self) -> Vec3 { self.extents.scaled(2.0) }
    pub fn encapsulate(&mut self, point: Vec3) { let min=self.min(); let max=self.max(); let next_min=Vec3::new(min.x.min(point.x),min.y.min(point.y),min.z.min(point.z)); let next_max=Vec3::new(max.x.max(point.x),max.y.max(point.y),max.z.max(point.z)); self.center=(next_min.add(next_max)).scaled(0.5); self.extents=(next_max.sub(next_min)).scaled(0.5); }
    pub fn intersects(self, other: Self) -> bool { let a_min=self.min(); let a_max=self.max(); let b_min=other.min(); let b_max=other.max(); a_min.x<=b_max.x && a_max.x>=b_min.x && a_min.y<=b_max.y && a_max.y>=b_min.y && a_min.z<=b_max.z && a_max.z>=b_min.z }
    pub fn closest_point(self, point: Vec3) -> Vec3 { let min=self.min(); let max=self.max(); Vec3::new(point.x.clamp(min.x,max.x), point.y.clamp(min.y,max.y), point.z.clamp(min.z,max.z)) }
}
