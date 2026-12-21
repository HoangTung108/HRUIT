//! Hruit standard runtime helpers, independent of any external engine naming.
use super::time::Time;

pub struct HMath;
impl HMath {
    pub fn abs(value: f32) -> f32 { value.abs() }
    pub fn min(a: f32, b: f32) -> f32 { a.min(b) }
    pub fn max(a: f32, b: f32) -> f32 { a.max(b) }
    pub fn sign(value: f32) -> f32 { if value < 0.0 { -1.0 } else if value > 0.0 { 1.0 } else { 0.0 } }
    pub fn sqrt(value: f32) -> f32 { value.max(0.0).sqrt() }
    pub fn sin(value: f32) -> f32 { value.sin() }
    pub fn cos(value: f32) -> f32 { value.cos() }
    pub fn radians(degrees: f32) -> f32 { degrees.to_radians() }
    pub fn degrees(radians: f32) -> f32 { radians.to_degrees() }
    pub fn clamp(value: f32, min: f32, max: f32) -> f32 { value.max(min).min(max) }
    pub fn clamp01(value: f32) -> f32 { Self::clamp(value, 0.0, 1.0) }
    pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * Self::clamp01(t) }
    pub fn smooth_step(a: f32, b: f32, t: f32) -> f32 { let t = Self::clamp01(t); Self::lerp(a, b, t*t*(3.0-2.0*t)) }
    pub fn ping_pong(value: f32, length: f32) -> f32 { let r = Self::repeat(value, length*2.0); length - (r-length).abs() }
    pub fn inverse_lerp(a: f32, b: f32, value: f32) -> f32 { if (b-a).abs() <= f32::EPSILON { 0.0 } else { Self::clamp01((value-a)/(b-a)) } }
    pub fn repeat(value: f32, length: f32) -> f32 { if length <= 0.0 { 0.0 } else { value - (value / length).floor() * length } }
    pub fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 { if (target-current).abs() <= max_delta.abs() { target } else { current + (target-current).signum()*max_delta.abs() } }
    pub fn approximately(a: f32, b: f32) -> bool { (a-b).abs() <= 1e-5_f32.max(1e-5 * a.abs().max(b.abs())) }
}
pub struct HDebug;
impl HDebug {
    pub fn log(message: impl AsRef<str>) { eprintln!("[Hruit] {}", message.as_ref()); }
    pub fn warn(message: impl AsRef<str>) { eprintln!("[Hruit][Warn] {}", message.as_ref()); }
    pub fn error(message: impl AsRef<str>) { eprintln!("[Hruit][Error] {}", message.as_ref()); }
}
#[derive(Clone, Copy, Debug)] pub struct HFrameContext { pub time: Time }

// Stable public API names. Keep these aliases for existing clients; H* names are
// implementation-neutral names used by the generated script/template layer.
pub type Mathf = HMath;
pub type Debug = HDebug;
pub type FrameContext = HFrameContext;
