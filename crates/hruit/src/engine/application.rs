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
    paused: bool,
    max_fixed_steps: u32,
    systems: Vec<super::schedule::System>,
    plugins: std::collections::HashSet<std::any::TypeId>,
    system_overrides: std::collections::HashMap<String, bool>,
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
            paused: false,
            max_fixed_steps: 8,
            systems: Vec::new(),
            plugins: std::collections::HashSet::new(),
            system_overrides: std::collections::HashMap::new(),
        }
    }
}
impl Engine {
    /// Registers a plugin once per concrete type. Returns false for duplicates.
    pub fn add_plugin<P: super::Plugin>(&mut self, plugin: P) -> bool {
        if !self.plugins.insert(std::any::TypeId::of::<P>()) { return false; }
        plugin.build(self);
        true
    }
    pub fn add_system(&mut self, stage: super::Stage, name: impl Into<String>, system: impl FnMut(&mut Engine) + Send + 'static) {
        self.systems.push(super::schedule::System { name:name.into(), stage, enabled:true, callback:Box::new(system) });
    }
    /// Names are labels, not identities; toggles all systems with this name.
    pub fn set_system_enabled(&mut self, name: &str, enabled: bool) -> usize {
        self.system_overrides.insert(name.to_owned(), enabled);
        let mut changed=0;
        for s in &mut self.systems { if s.name==name { s.enabled=enabled; changed+=1; } }
        changed
    }
    pub fn systems(&self) -> impl Iterator<Item=(&str, super::Stage, bool)> {
        self.systems.iter().map(|s| (s.name.as_str(),s.stage,s.enabled))
    }
    fn run_stage(&mut self, stage: super::Stage) {
        let mut systems=std::mem::take(&mut self.systems);
        for system in &mut systems {
            if let Some(enabled)=self.system_overrides.get(&system.name) { system.enabled=*enabled; }
            if system.enabled && system.stage==stage { (system.callback)(self); }
        }
        for system in &mut systems {
            if let Some(enabled)=self.system_overrides.get(&system.name) { system.enabled=*enabled; }
        }
        systems.append(&mut self.systems);
        self.systems=systems;
    }
    pub fn new() -> Self {
        Self::default()
    }
    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }
    pub fn paused(&self) -> bool { self.paused }
    pub fn pause(&mut self) { self.paused = true; }
    pub fn resume(&mut self) { self.paused = false; }
    pub fn set_time_scale(&mut self, scale: f32) { self.time.time_scale = scale.max(0.0); }
    pub fn set_fixed_delta(&mut self, seconds: f32) { if seconds.is_finite() && seconds > 0.0 { self.time.fixed_delta = seconds.min(0.25); } }
    pub fn set_max_fixed_steps(&mut self, steps: u32) { self.max_fixed_steps = steps.clamp(1, 64); }
    pub fn step<A: Application>(&mut self, app: &mut A, real_delta: f32) {
        self.callbacks.drain();
        if self.paused { self.callbacks.drain(); return; }
        self.time.advance(real_delta.clamp(0.0, 0.25));
        self.fixed_accumulator += self.time.delta;
        let mut fixed_steps = 0;
        while self.fixed_accumulator >= self.time.fixed_delta && fixed_steps < self.max_fixed_steps {
            app.fixed_update(self);
            self.run_stage(super::Stage::FixedUpdate);
            self.fixed_accumulator -= self.time.fixed_delta;
            fixed_steps += 1;
        }
        if fixed_steps == self.max_fixed_steps { self.fixed_accumulator = 0.0; }
        app.update(self);
        self.run_stage(super::Stage::Update);
        if let Some(scene) = self.scenes.active_mut() {
            scene.update(self.time);
        }
        app.late_update(self);
        self.run_stage(super::Stage::LateUpdate);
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
