//! Bounded frame history shared by runtime and editor clients.
use std::{collections::VecDeque, time::Duration};
pub struct FrameHistory { samples: VecDeque<f64>, capacity: usize }
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats { pub samples: usize, pub mean_ms: f64, pub p95_ms: f64, pub max_ms: f64, pub fps: f64 }
impl Default for FrameHistory { fn default() -> Self { Self::new(240) } }
impl FrameHistory {
    pub fn new(capacity: usize) -> Self { Self { samples: VecDeque::with_capacity(capacity.clamp(1,4096)), capacity: capacity.clamp(1,4096) } }
    pub fn record(&mut self, delta: Duration) {
        let ms=delta.as_secs_f64()*1000.;
        if ms <= 0. { return; }
        if self.samples.len()==self.capacity { self.samples.pop_front(); }
        self.samples.push_back(ms);
    }
    pub fn samples_ms(&self) -> impl Iterator<Item=f64> + '_ { self.samples.iter().copied() }
    pub fn clear(&mut self) { self.samples.clear(); }
    pub fn statistics(&self) -> FrameStats {
        if self.samples.is_empty() { return FrameStats::default(); }
        let mut sorted:Vec<_>=self.samples_ms().collect();
        sorted.sort_by(f64::total_cmp);
        let mean=sorted.iter().sum::<f64>()/sorted.len() as f64;
        FrameStats { samples:sorted.len(), mean_ms:mean, p95_ms:sorted[(sorted.len()*95).div_ceil(100)-1], max_ms:*sorted.last().unwrap(), fps:1000./mean }
    }
}
