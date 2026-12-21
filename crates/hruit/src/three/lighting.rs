use crate::three::{Aabb, Mat4, Vec3};

/// Linear RGB lighting, direction points from the surface toward the sun.
#[derive(Clone, Copy, Debug)]
pub struct Lighting {
    pub direction: Vec3,
    pub color: Vec3,
    pub intensity: f32,
    pub sky: Vec3,
    pub ground: Vec3,
    pub exposure: f32,
}
impl Default for Lighting {
    fn default() -> Self {
        Self {
            direction: Vec3::new(0.4, 0.8, 0.5).normalize(),
            color: Vec3::new(1.0, 0.95, 0.85),
            intensity: 2.0,
            sky: Vec3::new(0.25, 0.32, 0.42),
            ground: Vec3::new(0.08, 0.10, 0.07),
            exposure: 1.0,
        }
    }
}
impl Lighting {
    /// Returns the world-space ambient/hemisphere contribution for any surface normal.
    pub fn ambient(self, normal: Vec3) -> Vec3 { let n = normal.normalize(); self.ground.lerp(self.sky, n.y * 0.5 + 0.5) }
    /// Returns direct sun irradiance for a normalized surface normal.
    pub fn direct(self, normal: Vec3) -> Vec3 { let n=normal.normalize(); self.color * (n.dot(self.direction.normalize()).max(0.0) * self.intensity) }
    /// Evaluates global lighting before material/shadow modulation.
    pub fn evaluate(self, normal: Vec3) -> Vec3 { self.ambient(normal) + self.direct(normal) }
    pub fn validate(self) -> Result<(), &'static str> {
        if !self.direction.is_finite()
            || self.direction.length_squared() < 1e-10
            || [self.color, self.sky, self.ground]
                .iter()
                .any(|v| !v.is_finite() || v.min_element() < 0.)
            || !self.intensity.is_finite()
            || self.intensity < 0.
            || !self.exposure.is_finite()
            || self.exposure <= 0.
        {
            return Err("Invalid lighting");
        }
        Ok(())
    }
    /// Fits a single orthographic sun shadow camera around scene bounds.
    pub fn shadow_matrix(self, bounds: Aabb) -> Result<Mat4, &'static str> {
        self.validate()?;
        if !bounds.min.is_finite() || !bounds.max.is_finite() || bounds.min.cmpgt(bounds.max).any()
        {
            return Err("Invalid shadow bounds");
        }
        let center = (bounds.min + bounds.max) * 0.5;
        let radius = ((bounds.max - bounds.min).length() * 0.5).max(0.5) * 1.1;
        let direction = self.direction.normalize();
        let up = if direction.dot(Vec3::Y).abs() > 0.98 {
            Vec3::Z
        } else {
            Vec3::Y
        };
        Ok(
            Mat4::orthographic_rh_gl(-radius, radius, -radius, radius, 0.1, radius * 6.)
                * Mat4::look_at_rh(center + direction * radius * 3., center, up),
        )
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ShadowSettings {
    pub resolution: u32,
    pub bias: f32,
    pub slope_bias: f32,
    pub enabled: bool,
}
impl Default for ShadowSettings {
    fn default() -> Self {
        Self {
            resolution: 2048,
            bias: 0.0003,
            slope_bias: 0.002,
            enabled: true,
        }
    }
}
impl ShadowSettings {
    pub fn validate(self) -> Result<(), &'static str> {
        if !(256..=4096).contains(&self.resolution)
            || !self.resolution.is_power_of_two()
            || !self.bias.is_finite()
            || self.bias < 0.
            || !self.slope_bias.is_finite()
            || self.slope_bias < 0.
        {
            return Err("Invalid shadow settings");
        }
        Ok(())
    }
}
