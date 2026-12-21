//! Linear translation tracks in parent-local coordinates, time in seconds.
use super::{ComponentHooks, ObjectId, Scene, RigidbodyComponent, physics::BodyType};
use crate::graphics::{Transform, Vec3};
#[derive(Clone, Copy, Debug)]
pub struct PositionKey { pub time: f32, pub value: Vec3 }
#[derive(Clone, Debug)]
pub struct AnimationClip { keys: Vec<PositionKey> }
impl AnimationClip {
    pub fn new(keys: Vec<PositionKey>) -> Result<Self, &'static str> {
        if keys.len()<2 || keys[0].time!=0.0 || keys.iter().any(|k| !k.time.is_finite() || ![k.value.x,k.value.y,k.value.z].iter().all(|v|v.is_finite()))
            || keys.windows(2).any(|w|w[0].time>=w[1].time) { return Err("Keys must be finite, start at zero and strictly increase"); }
        Ok(Self { keys })
    }
    pub fn duration(&self) -> f32 { self.keys.last().unwrap().time }
    pub fn keys(&self) -> &[PositionKey] { &self.keys }
    /// Transactional: invalid edits preserve the previous clip.
    pub fn replace_keys(&mut self, keys: Vec<PositionKey>) -> Result<(), &'static str> {
        *self=Self::new(keys)?;
        Ok(())
    }
    pub fn sample(&self, seconds: f32, looping: bool) -> Vec3 {
        let t=if !seconds.is_finite() { 0. } else if looping { seconds.rem_euclid(self.duration()) } else { seconds.clamp(0.,self.duration()) };
        let index=self.keys.partition_point(|key|key.time<=t).saturating_sub(1);
        if index+1==self.keys.len() { return self.keys[index].value; }
        let a=self.keys[index]; let b=self.keys[index+1];
        a.value.lerp(b.value,(t-a.time)/(b.time-a.time))
    }
}
#[derive(Clone, Debug)]
pub struct AnimatorComponent { pub clip: AnimationClip, pub looping: bool, pub speed: f32, pub playing: bool, elapsed: f32 }
impl AnimatorComponent {
    pub fn new(clip: AnimationClip) -> Self { Self { clip, looping:true, speed:1., playing:true, elapsed:0. } }
    pub fn elapsed(&self) -> f32 { self.elapsed }
    pub fn seek(&mut self, seconds: f32) -> Result<(), &'static str> { if !seconds.is_finite() || seconds<0. { return Err("Invalid animation time"); } self.elapsed=seconds; Ok(()) }
}
impl ComponentHooks for AnimatorComponent {}
/// Captures authoring transforms and animation clocks for Play/Stop restoration.
pub struct AnimationSession { snapshot: Vec<(ObjectId,Transform,AnimatorComponent)> }
impl AnimationSession {
    pub fn from_scene(scene:&Scene) -> Self { Self { snapshot:scene.objects().filter_map(|o|Some((o.id(),o.transform(),o.get_component::<AnimatorComponent>()?.clone()))).collect() } }
    pub fn step(&mut self, scene:&mut Scene, delta:f32) -> Result<(), &'static str> {
        if !delta.is_finite() || delta<0. { return Err("Invalid animation delta"); }
        let ids:Vec<_>=self.snapshot.iter().map(|s|s.0).filter(|id|scene.is_active_in_hierarchy(*id)).collect();
        for id in ids {
            let Some(object)=scene.get_mut(id) else { continue };
            if object.get_component::<RigidbodyComponent>().is_some_and(|r|r.body_type==BodyType::Dynamic) { continue; }
            let Some(animator)=object.get_component_mut::<AnimatorComponent>() else { continue };
            if !animator.playing || !animator.speed.is_finite() { continue; }
            animator.elapsed=(animator.elapsed+delta*animator.speed.max(0.)).min(f32::MAX);
            let p=animator.clip.sample(animator.elapsed,animator.looping);
            if !animator.looping && animator.elapsed>=animator.clip.duration() { animator.playing=false; }
            object.set_position(p);
        }
        Ok(())
    }
    pub fn restore(self, scene:&mut Scene) {
        for (id,t,clock) in self.snapshot {
            if let Some(o)=scene.get_mut(id) {
                o.set_position(t.translation); o.set_rotation(t.rotation); o.set_scale(t.scale);
                if let Some(a)=o.get_component_mut::<AnimatorComponent>() { *a=clock; }
            }
        }
    }
}
