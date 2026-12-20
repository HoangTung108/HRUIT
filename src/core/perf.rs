//! Small performance primitives: frame budgets, profiling and visibility bounds.

use crate::graphics::Vec3;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameBudget {
    pub target_fps: u32,
    pub max_delta: f32,
    pub max_fixed_steps: u32,
}
impl Default for FrameBudget {
    fn default() -> Self {
        Self {
            target_fps: 60,
            max_delta: 0.25,
            max_fixed_steps: 8,
        }
    }
}
impl FrameBudget {
    pub fn frame_time(self) -> Duration {
        Duration::from_secs_f32(1.0 / self.target_fps.max(1) as f32)
    }
    pub fn clamp_delta(self, delta: f32) -> f32 {
        delta.clamp(0.0, self.max_delta.max(0.0))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProfileSample {
    pub cpu_ms: f32,
    pub draw_calls: usize,
    pub triangles: usize,
    pub visible: usize,
    pub culled: usize,
}
pub struct FrameProfiler {
    start: Instant,
    pub last: ProfileSample,
}
impl Default for FrameProfiler {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            last: ProfileSample::default(),
        }
    }
}
impl FrameProfiler {
    pub fn begin(&mut self) {
        self.start = Instant::now();
    }
    pub fn end(&mut self, mut sample: ProfileSample) -> ProfileSample {
        sample.cpu_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        self.last = sample;
        sample
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereBounds {
    pub center: Vec3,
    pub radius: f32,
}
impl SphereBounds {
    pub fn visible_from(self, camera: Vec3, near: f32, far: f32) -> bool {
        let dx = self.center.x - camera.x;
        let dy = self.center.y - camera.y;
        let dz = self.center.z - camera.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        distance + self.radius >= near && distance - self.radius <= far
    }
}
