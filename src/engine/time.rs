#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Time {
    pub delta: f32,
    pub fixed_delta: f32,
    pub elapsed: f64,
    pub frame: u64,
    pub time_scale: f32,
}
impl Default for Time {
    fn default() -> Self {
        Self {
            delta: 0.0,
            fixed_delta: 1.0 / 60.0,
            elapsed: 0.0,
            frame: 0,
            time_scale: 1.0,
        }
    }
}
impl Time {
    pub fn advance(&mut self, real_delta: f32) {
        self.delta = real_delta.max(0.0) * self.time_scale.max(0.0);
        self.elapsed += self.delta as f64;
        self.frame = self.frame.saturating_add(1);
    }
}
