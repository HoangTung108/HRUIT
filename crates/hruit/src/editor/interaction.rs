//! Rust equivalents of the projection and axis-drag contract used by TransformControls.
use crate::{
    graphics::{Vec2, Vec3},
    renderer::Camera3d,
    space::{Plane, Ray},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}
impl Axis {
    pub fn direction(self) -> Vec3 {
        match self {
            Self::X => Vec3::new(1.0, 0.0, 0.0),
            Self::Y => Vec3::new(0.0, 1.0, 0.0),
            Self::Z => Vec3::new(0.0, 0.0, 1.0),
        }
    }
}

/// Select the closest projected axis segment with a pixel-space hit tolerance.
pub fn pick_axis(camera: Camera3d, origin: Vec3, length: f32, pointer: Vec2) -> Option<Axis> {
    let start = camera.project(origin)?;
    let mut best = 9.0_f32;
    let mut result = None;
    for axis in [Axis::X, Axis::Y, Axis::Z] {
        let Some(end) = camera.project(origin.add(axis.direction().scaled(length))) else {
            continue;
        };
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let squared = dx * dx + dy * dy;
        if squared < 16.0 {
            continue;
        }
        let t =
            (((pointer.x - start.x) * dx + (pointer.y - start.y) * dy) / squared).clamp(0.15, 1.0);
        let distance = ((pointer.x - start.x - t * dx).powi(2)
            + (pointer.y - start.y - t * dy).powi(2))
        .sqrt();
        if distance < best {
            best = distance;
            result = Some(axis);
        }
    }
    result
}

#[derive(Clone, Copy, Debug)]
pub struct AxisDrag {
    axis: Vec3,
    plane: Plane,
    origin: Vec3,
    anchor: Vec3,
}
impl AxisDrag {
    pub fn begin(camera: Camera3d, ray: Ray, origin: Vec3, axis: Axis) -> Option<Self> {
        let axis = axis.direction();
        let view = camera.position.sub(origin).normalized();
        let normal = view.sub(axis.scaled(view.dot(axis))).normalized();
        if normal == Vec3::ZERO {
            return None;
        }
        let plane = Plane {
            normal,
            distance: -normal.dot(origin),
        };
        let anchor = ray.at(ray.intersect_plane(plane)?);
        Some(Self {
            axis,
            plane,
            origin,
            anchor,
        })
    }
    pub fn update(self, ray: Ray, snap: f32) -> Option<Vec3> {
        let hit = ray.at(ray.intersect_plane(self.plane)?);
        let mut delta = hit.sub(self.anchor).dot(self.axis);
        if snap.is_finite() && snap > 0.0 {
            delta = (delta / snap).round() * snap;
        }
        Some(self.origin.add(self.axis.scaled(delta)))
    }
}
