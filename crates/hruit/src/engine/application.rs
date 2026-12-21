use super::{scene::SceneManager, time::Time, resources::Resources, runtime::{CallbackQueue, JobSystem}};

pub trait Application {
    fn start(&mut self, _engine: &mut Engine) {}
    fn update(&mut self, _engine: &mut Engine) {}
    fn fixed_update(&mut self, _engine: &mut Engine) {}
    fn late_update(&mut self, _engine: &mut Engine) {}
}
pub struct Engine {
    pub scenes: SceneManager,
    /// Application-owned typed services. Editor-only state must not be stored here.
    pub resources: Resources,
    pub jobs: JobSystem,
    pub callbacks: CallbackQueue,
    pub time: Time,
    fixed_accumulator: f32,
    exit_requested: bool,
}
impl Default for Engine {
    fn default() -> Self {
        Self {
            scenes: SceneManager::default(),
            resources: Resources::default(),
            jobs: JobSystem::new(std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(1).max(1))),
            callbacks: CallbackQueue::default(),
            time: Time::default(),
            fixed_accumulator: 0.0,
            exit_requested: false,
        }
    }
}
impl Engine {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }
    pub fn step<A: Application>(&mut self, app: &mut A, real_delta: f32) {
        self.callbacks.drain();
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
    pub fn run_forever<A: Application>(&mut self, app: &mut A) {
        self.exit_requested = false;
        app.start(self);
        let frame_time = std::time::Duration::from_secs_f32(self.time.fixed_delta);
        while !self.exit_requested {
            let start = std::time::Instant::now();
            self.step(app, self.time.fixed_delta);
            let elapsed = start.elapsed();
            if elapsed < frame_time {
                std::thread::sleep(frame_time - elapsed);
            }
        }
    }
}
