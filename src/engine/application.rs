use super::{scene::SceneManager, time::Time};

pub trait Application {
    fn start(&mut self, _engine: &mut Engine) {}
    fn update(&mut self, _engine: &mut Engine) {}
    fn fixed_update(&mut self, _engine: &mut Engine) {}
    fn late_update(&mut self, _engine: &mut Engine) {}
}
pub struct Engine {
    pub scenes: SceneManager,
    pub time: Time,
    fixed_accumulator: f32,
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            scenes: SceneManager::default(),
            time: Time::default(),
            fixed_accumulator: 0.0,
        }
    }
}
impl Engine {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn step<A: Application>(&mut self, app: &mut A, real_delta: f32) {
        self.time.advance(real_delta.min(0.25));
        self.fixed_accumulator += self.time.delta;
        while self.fixed_accumulator >= self.time.fixed_delta {
            app.fixed_update(self);
            self.fixed_accumulator -= self.time.fixed_delta;
        }
        app.update(self);
        if let Some(scene) = self.scenes.active_mut() {
            scene.update(self.time);
        }
        app.late_update(self);
    }
    pub fn run<A: Application>(&mut self, app: &mut A, frames: Option<u64>) {
        app.start(self);
        let mut count = 0;
        while frames.map_or(true, |limit| count < limit) {
            self.step(app, self.time.fixed_delta);
            count += 1;
        }
    }
}
