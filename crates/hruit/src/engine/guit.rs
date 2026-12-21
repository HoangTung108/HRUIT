//! Simple application loop API. It is backend-neutral and easy to connect to a GUI.

use std::{
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Quit,
    Tick,
}
#[derive(Clone, Copy, Debug)]
pub struct FrameContext {
    pub frame: u64,
    pub delta: Duration,
}
pub trait App {
    fn event(&mut self, _event: Event) {}
    fn update(&mut self, frame: FrameContext);
}
pub struct Runtime {
    pub max_fps: u32,
    pub stop: bool,
}
impl Default for Runtime {
    fn default() -> Self {
        Self {
            max_fps: 60,
            stop: false,
        }
    }
}
impl Runtime {
    pub fn run<A: App>(&mut self, app: &mut A) {
        let frame_time = Duration::from_secs_f64(1.0 / self.max_fps.max(1) as f64);
        let mut number = 0;
        let mut previous = Instant::now();
        while !self.stop {
            let start = Instant::now();
            let now = Instant::now();
            app.event(Event::Tick);
            app.update(FrameContext {
                frame: number,
                delta: now.duration_since(previous),
            });
            previous = now;
            number += 1;
            let elapsed = start.elapsed();
            if elapsed < frame_time {
                thread::sleep(frame_time - elapsed);
            }
        }
    }
    pub fn request_stop(&mut self) {
        self.stop = true;
    }
}
