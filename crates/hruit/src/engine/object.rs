use super::component::{Component, ComponentContext};
use crate::graphics::{Quat, Transform, Vec3};
use std::any::TypeId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ObjectId(pub u64);

/// A scene entity. Components carry behavior; the object owns their lifetime.
pub struct GameObject {
    id: ObjectId,
    name: String,
    active: bool,
    tag: String,
    layer: u8,
    parent: Option<ObjectId>,
    transform: Transform,
    components: Vec<Box<dyn Component>>,
    started: bool,
}
impl GameObject {
    pub(crate) fn new(id: ObjectId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            active: true,
            tag: "Untagged".into(),
            layer: 0,
            parent: None,
            transform: Transform::default(),
            components: Vec::new(),
            started: false,
        }
    }
    pub fn id(&self) -> ObjectId {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
    pub fn active(&self) -> bool {
        self.active
    }
    pub fn is_active(&self) -> bool { self.active }
    pub fn layer(&self) -> u8 { self.layer }
    pub fn set_layer(&mut self, layer: u8) { self.layer = layer.min(31); }
    pub fn is_layer(&self, layer: u8) -> bool { self.layer == layer }
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }
    pub fn tag(&self) -> &str { &self.tag }
    pub fn set_tag(&mut self, tag: impl Into<String>) { self.tag = tag.into(); }
    pub fn compare_tag(&self, tag: &str) -> bool { self.tag == tag }
    pub fn parent(&self) -> Option<ObjectId> {
        self.parent
    }
    pub fn has_parent(&self) -> bool { self.parent.is_some() }
    pub fn transform(&self) -> Transform {
        self.transform
    }
    pub fn position(&self) -> Vec3 { self.transform.translation }
    pub fn rotation(&self) -> Quat { self.transform.rotation }
    pub fn scale(&self) -> Vec3 { self.transform.scale }
    pub fn forward(&self) -> Vec3 { self.transform.rotation.rotate_vec3(Vec3::new(0.0, 0.0, 1.0)).normalized() }
    pub fn up(&self) -> Vec3 { self.transform.rotation.rotate_vec3(Vec3::Y).normalized() }
    pub fn right(&self) -> Vec3 { self.transform.rotation.rotate_vec3(Vec3::X).normalized() }
    pub fn down(&self) -> Vec3 {self.transform.rotation.rotate_vec3(Vec3::Y.scaled(-1.0)).normalized()}
    pub fn set_position(&mut self, position: Vec3) {
        self.transform.translation = position;
    }
    pub fn translate(&mut self, delta: Vec3) { self.transform.translation = self.transform.translation.add(delta); }
    pub fn set_rotation(&mut self, rotation: Quat) {
        self.transform.rotation = rotation;
    }
    pub fn rotate(&mut self, axis: Vec3, angle_radians: f32) { self.transform.rotation = self.transform.rotation.mul(Quat::from_axis_angle(axis, angle_radians)); }
    pub fn reset_transform(&mut self) { self.transform = Transform::default(); }
    pub fn set_scale(&mut self, scale: Vec3) {
        self.try_set_scale(scale);
    }
    /// Reject invalid/negative/zero scale without moving or mirroring the object.
    pub fn try_set_scale(&mut self, scale: Vec3) -> bool {
        if [scale.x, scale.y, scale.z]
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return false;
        }
        self.transform.scale = scale;
        true
    }
    pub fn add_component<T: Component>(&mut self, component: T) -> &mut T {
        self.components.push(Box::new(component));
        self.components
            .last_mut()
            .unwrap()
            .as_any_mut()
            .downcast_mut()
            .unwrap()
    }
    pub fn has_component<T: Component>(&self) -> bool {
        self.components
            .iter()
            .any(|component| component.as_any().type_id() == TypeId::of::<T>())
    }
    pub fn component_count(&self) -> usize {
        self.components.len()
    }
    pub fn get_component<T: Component>(&self) -> Option<&T> {
        self.components
            .iter()
            .find_map(|component| component.as_any().downcast_ref::<T>())
    }
    pub fn get_component_mut<T: Component>(&mut self) -> Option<&mut T> {
        self.components
            .iter_mut()
            .find_map(|component| component.as_any_mut().downcast_mut::<T>())
    }
    pub fn remove_component<T: Component>(&mut self) -> bool {
        let before = self.components.len();
        self.components
            .retain(|component| component.as_any().type_id() != TypeId::of::<T>());
        before != self.components.len()
    }
    pub(crate) fn update_components(&mut self, context: &mut ComponentContext) {
        if !self.active {
            return;
        }
        if !self.started {
            for component in &mut self.components { component.on_start(context); }
            self.started = true;
        }
        for component in &mut self.components {
            component.on_update(context);
        }
    }
    pub(crate) fn set_parent(&mut self, parent: Option<ObjectId>) {
        self.parent = parent;
    }
}
