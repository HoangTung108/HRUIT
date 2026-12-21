//! Reusable scene light component. The editor currently renders one primary sun.
use super::component::ComponentHooks;
use crate::graphics::{Color, Vec3};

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
    /// Local direction toward a directional light source.
    pub direction: Vec3,
    pub shadows: bool,
    pub shadow_bias: f32,
    pub shadow_slope_bias: f32,
}
impl Default for LightComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            kind: LightType::Directional,
            color: Color::WHITE,
            intensity: 1.0,
            range: 10.0,
            direction: Vec3::new(0.4, 0.8, 0.5),
            shadows: true,
            shadow_bias: 0.0002,
            shadow_slope_bias: 0.001,
        }
    }
}
impl ComponentHooks for LightComponent {}
