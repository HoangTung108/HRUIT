use hruit::engine::{Application, Engine, Plugin, Stage, FrameHistory};
use std::time::Duration;
struct Game;
impl Application for Game {}
struct CounterPlugin;
impl Plugin for CounterPlugin {
    fn build(&self, engine:&mut Engine) {
        engine.resources.insert(Vec::<u8>::new());
        engine.add_system(Stage::FixedUpdate,"fixed",|e| e.resources.get_mut::<Vec<u8>>().unwrap().push(1));
        engine.add_system(Stage::Update,"update",|e| e.resources.get_mut::<Vec<u8>>().unwrap().push(2));
        engine.add_system(Stage::LateUpdate,"late",|e| e.resources.get_mut::<Vec<u8>>().unwrap().push(3));
    }
}
#[test]
fn plugin_once_and_system_order_respect_pause() {
    let mut engine=Engine::new();
    assert!(engine.add_plugin(CounterPlugin));
    assert!(!engine.add_plugin(CounterPlugin));
    let dt=engine.time.fixed_delta;
    engine.step(&mut Game,dt);
    assert_eq!(engine.resources.get::<Vec<u8>>().unwrap(), &[1,2,3]);
    engine.pause(); engine.step(&mut Game,dt);
    assert_eq!(engine.resources.get::<Vec<u8>>().unwrap().len(),3);
    engine.resume(); engine.set_system_enabled("update",false);
    engine.step(&mut Game,dt);
    assert_eq!(engine.resources.get::<Vec<u8>>().unwrap(), &[1,2,3,1,3]);
}
#[test]
fn frame_history_is_bounded_and_uses_nearest_rank_percentile() {
    let mut history=FrameHistory::new(3);
    for ms in [100,10,20,30] { history.record(Duration::from_millis(ms)); }
    let stats=history.statistics();
    assert_eq!(stats.samples,3); assert_eq!(stats.mean_ms,20.);
    assert_eq!(stats.p95_ms,30.); assert_eq!(stats.fps,50.);
    history.clear(); assert_eq!(history.statistics().samples,0);
}
