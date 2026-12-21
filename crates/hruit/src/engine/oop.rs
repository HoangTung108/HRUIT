//! C#-style object conventions implemented with Rust composition.
use super::{component::{Component, ComponentContext}, object::{GameObject, ObjectId}, scene::Scene};

/// Common identity contract for engine objects.
pub trait Object { fn id(&self) -> ObjectId; fn name(&self) -> &str; }
impl Object for GameObject { fn id(&self) -> ObjectId { self.id() } fn name(&self) -> &str { self.name() } }

/// Unity-like behaviour alias: implement this for reusable object scripts.
pub trait MonoBehaviour: Component {
    fn awake(&mut self, _ctx: &mut ComponentContext) {}
    fn start(&mut self, _ctx: &mut ComponentContext) {}
}

/// Fluent, type-safe object construction; equivalent to a small C# factory/prefab.
pub struct GameObjectBuilder { name: String, active: bool }
impl GameObjectBuilder {
    pub fn new(name: impl Into<String>) -> Self { Self { name: name.into(), active: true } }
    pub fn active(mut self, active: bool) -> Self { self.active = active; self }
    pub fn build(self, scene: &mut Scene) -> ObjectId {
        let id = scene.spawn(self.name);
        if !self.active { scene.get_mut(id).expect("spawned object").set_active(false); }
        id
    }
    pub fn with_component<C: Component>(self, scene: &mut Scene, component: C) -> ObjectId {
        let id = self.build(scene);
        scene.get_mut(id).expect("spawned object").add_component(component);
        id
    }
}

/// Reusable factory object. The closure is owned, Send and can be stored as an asset.
pub struct Prefab<C> { name: String, component: C }
impl<C: Component> Prefab<C> {
    pub fn new(name: impl Into<String>, component: C) -> Self { Self { name: name.into(), component } }
    pub fn instantiate(self, scene: &mut Scene) -> ObjectId {
        GameObjectBuilder::new(self.name).with_component(scene, self.component)
    }
}
