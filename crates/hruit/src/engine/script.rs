//! Open, Rust-native object scripts. Scripts are components and remain independent of GUI.
use super::{component::{ComponentContext, ComponentHooks}, object::ObjectId, time::Time};
use crate::core::build::{BuildError, BuildOptions, BuildReport, BuildSystem};
use std::path::Path;

/// Stable lifecycle contract for user-defined object behaviour.
pub trait Script: Send + 'static {
    fn awake(&mut self, _ctx: &ScriptContext<'_>) {}
    fn start(&mut self, _ctx: &ScriptContext<'_>) {}
    fn update(&mut self, _ctx: &ScriptContext<'_>) {}
    fn fixed_update(&mut self, _ctx: &ScriptContext<'_>) {}
    fn late_update(&mut self, _ctx: &ScriptContext<'_>) {}
}
/// Standard behaviour contract, analogous to a C# `MonoBehaviour` base class.
pub trait Behaviour: Send + 'static {
    fn awake(&mut self, _ctx: &ScriptContext<'_>) {}
    fn start(&mut self, _ctx: &ScriptContext<'_>) {}
    fn update(&mut self, _ctx: &ScriptContext<'_>) {}
    fn fixed_update(&mut self, _ctx: &ScriptContext<'_>) {}
    fn late_update(&mut self, _ctx: &ScriptContext<'_>) {}
}
pub struct BehaviourComponent<B: Behaviour> { pub behaviour: B, enabled: bool, started: bool }
impl<B: Behaviour> BehaviourComponent<B> {
    pub fn new(behaviour: B) -> Self { Self { behaviour, enabled: true, started: false } }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_enabled(&mut self, value: bool) { self.enabled = value; }
}
impl<B: Behaviour> ComponentHooks for BehaviourComponent<B> {
    fn on_update(&mut self, ctx: &mut ComponentContext) {
        if !self.enabled { return; }
        let view = ScriptContext { object: ctx.object, time: &ctx.time };
        if !self.started { self.behaviour.awake(&view); self.behaviour.start(&view); self.started = true; }
        self.behaviour.update(&view); self.behaviour.late_update(&view);
    }
}
/// Read-only frame context. Mutation goes through explicit engine APIs/components.
#[derive(Clone, Copy, Debug)]
pub struct ScriptContext<'a> { pub object: ObjectId, pub time: &'a Time }
/// Adapter allowing any `Script` to be attached to a `GameObject` as a normal component.
pub struct ScriptComponent<S: Script> { pub script: S, started: bool }
impl<S: Script> ScriptComponent<S> { pub fn new(script: S) -> Self { Self { script, started: false } } }
impl<S: Script> ComponentHooks for ScriptComponent<S> {
    fn on_start(&mut self, ctx: &mut ComponentContext) {
        let view = ScriptContext { object: ctx.object, time: &ctx.time };
        self.script.awake(&view);
        self.script.start(&view);
        self.started = true;
    }
    fn on_update(&mut self, ctx: &mut ComponentContext) {
        let view = ScriptContext { object: ctx.object, time: &ctx.time };
        if !self.started { self.script.awake(&view); self.script.start(&view); self.started = true; }
        self.script.update(&view);
        self.script.late_update(&view);
    }
}
/// Compiles a script Cargo project using the same safe argument-based build pipeline as apps.
pub struct ScriptCompiler;
impl ScriptCompiler {
    pub fn compile(root: impl AsRef<Path>, options: &BuildOptions) -> Result<BuildReport, BuildError> {
        BuildSystem::new(root.as_ref().to_path_buf())?.build(options)
    }
}

/// Minimal OOP example: state belongs to the object instance, not global/static data.
#[derive(Default)]
pub struct Rotator { pub speed: f32, pub updates: u64 }
impl Script for Rotator {
    fn update(&mut self, ctx: &ScriptContext<'_>) { self.updates = self.updates.saturating_add(1); let _ = (self.speed, ctx.object); }
}
