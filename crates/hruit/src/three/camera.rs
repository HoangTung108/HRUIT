//! Right-handed camera, Y up, local forward -Z, OpenGL NDC depth [-1, 1].
use crate::three::{Mat4, Vec3};
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}
#[derive(Clone, Copy, Debug)]
pub struct PerspectiveCamera {
    pub world: Mat4,
    pub fov_y_radians: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}
impl Default for PerspectiveCamera {
    fn default() -> Self {
        Self {
            world: Mat4::from_translation(Vec3::new(0.0, 0.0, 5.0)),
            fov_y_radians: 50_f32.to_radians(),
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 1000.0,
        }
    }
}
impl PerspectiveCamera {
    pub fn look_at(&mut self, eye: Vec3, target: Vec3, up: Vec3) -> Result<(), &'static str> {
        let forward = target - eye;
        if !eye.is_finite()
            || !target.is_finite()
            || !up.is_finite()
            || forward.cross(up).length_squared() < 1e-12
        {
            return Err("Degenerate camera orientation");
        }
        self.world = Mat4::look_at_rh(eye, target, up).inverse();
        Ok(())
    }
    pub fn view_projection(self) -> Result<Mat4, &'static str> {
        if !self.world.is_finite()
            || self.world.determinant().abs() < 1e-10
            || !self.aspect.is_finite()
            || self.aspect <= 0.0
            || !self.near.is_finite()
            || !self.far.is_finite()
            || self.near <= 0.0
            || self.far <= self.near
            || !self.fov_y_radians.is_finite()
            || self.fov_y_radians <= 0.0
            || self.fov_y_radians >= std::f32::consts::PI
        {
            return Err("Invalid camera parameters");
        }
        Ok(
            Mat4::perspective_rh_gl(self.fov_y_radians, self.aspect, self.near, self.far)
                * self.world.inverse(),
        )
    }
    /// Pixel origin is top-left; points outside the clip volume return None.
    pub fn project(self, point: Vec3, width: u32, height: u32) -> Option<[f32; 2]> {
        if width == 0 || height == 0 || !point.is_finite() {
            return None;
        }
        let clip = self.view_projection().ok()? * point.extend(1.0);
        if clip.w <= 0.0 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.abs().max_element() > 1.0 {
            return None;
        }
        Some([
            (ndc.x + 1.0) * 0.5 * width as f32,
            (1.0 - ndc.y) * 0.5 * height as f32,
        ])
    }
    pub fn screen_ray(self, pixel: [f32; 2], width: u32, height: u32) -> Option<Ray> {
        if width == 0 || height == 0 || pixel.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let inverse = self.view_projection().ok()?.inverse();
        let x = pixel[0] / width as f32 * 2.0 - 1.0;
        let y = 1.0 - pixel[1] / height as f32 * 2.0;
        let near = inverse.project_point3(Vec3::new(x, y, -1.0));
        let far = inverse.project_point3(Vec3::new(x, y, 1.0));
        let direction = (far - near).normalize_or_zero();
        if !direction.is_finite() || direction == Vec3::ZERO {
            return None;
        }
        Some(Ray {
            origin: self.world.transform_point3(Vec3::ZERO),
            direction,
        })
    }
}
