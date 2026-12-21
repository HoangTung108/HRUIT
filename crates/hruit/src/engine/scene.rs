use super::{
    object::{GameObject, ObjectId},
    time::Time,
};
use crate::space::Transform3d;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SceneId(pub u32);
pub struct Scene {
    pub id: SceneId,
    pub name: String,
    objects: Vec<GameObject>,
    next_id: u64,
}
impl Scene {
    fn new(id: SceneId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            objects: Vec::new(),
            next_id: 1,
        }
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn set_name(&mut self, name: impl Into<String>) { self.name = name.into(); }
    pub fn object_count(&self) -> usize { self.objects.len() }
    pub fn active_objects(&self) -> impl Iterator<Item = &GameObject> { self.objects.iter().filter(|o| o.active()) }
    pub fn spawn(&mut self, name: impl Into<String>) -> ObjectId {
        let id = ObjectId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.objects.push(GameObject::new(id, name));
        id
    }
    pub fn get(&self, id: ObjectId) -> Option<&GameObject> {
        self.objects.iter().find(|object| object.id() == id)
    }
    pub fn contains(&self, id: ObjectId) -> bool { self.get(id).is_some() }
    pub fn set_active(&mut self, id: ObjectId, active: bool) -> bool { self.get_mut(id).map(|o| { o.set_active(active); }).is_some() }
    pub fn is_active_in_hierarchy(&self, id: ObjectId) -> bool {
        let mut cursor = Some(id);
        for _ in 0..=self.objects.len() {
            let Some(current) = cursor else { return true; };
            let Some(object) = self.get(current) else { return false; };
            if !object.active() { return false; }
            cursor = object.parent();
        }
        false
    }
    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut GameObject> {
        self.objects.iter_mut().find(|object| object.id() == id)
    }
    pub fn destroy(&mut self, id: ObjectId) -> bool {
        let old = self.objects.len();
        self.objects.retain(|object| object.id() != id);
        old != self.objects.len()
    }
    pub fn set_parent(&mut self, child: ObjectId, parent: Option<ObjectId>) -> bool {
        if parent == Some(child) || parent.is_some_and(|parent| self.get(parent).is_none()) {
            return false;
        }
        let mut cursor = parent;
        while let Some(ancestor) = cursor {
            if ancestor == child {
                return false;
            }
            cursor = self.get(ancestor).and_then(GameObject::parent);
        }
        self.get_mut(child)
            .map(|object| object.set_parent(parent))
            .is_some()
    }
    pub fn children(&self, parent: ObjectId) -> impl Iterator<Item = &GameObject> {
        self.objects
            .iter()
            .filter(move |object| object.parent() == Some(parent))
    }
    pub fn objects(&self) -> impl Iterator<Item = &GameObject> {
        self.objects.iter()
    }
    pub fn objects_mut(&mut self) -> impl Iterator<Item = &mut GameObject> { self.objects.iter_mut() }
    pub fn find_by_name(&self, name: &str) -> Option<&GameObject> { self.objects.iter().find(|o| o.name() == name) }
    pub fn find_by_name_mut(&mut self, name: &str) -> Option<&mut GameObject> { self.objects.iter_mut().find(|o| o.name() == name) }
    pub fn find_by_tag(&self, tag: &str) -> impl Iterator<Item = &GameObject> { let tag = tag.to_owned(); self.objects.iter().filter(move |o| o.compare_tag(&tag)) }
    pub fn find_by_tag_mut(&mut self, tag: &str) -> impl Iterator<Item = &mut GameObject> { let tag = tag.to_owned(); self.objects.iter_mut().filter(move |o| o.compare_tag(&tag)) }
    pub fn find_by_layer(&self, layer: u8) -> impl Iterator<Item = &GameObject> { self.objects.iter().filter(move |o| o.is_layer(layer)) }
    pub fn roots(&self) -> impl Iterator<Item = &GameObject> { self.objects.iter().filter(|o| o.parent().is_none()) }
    /// Full affine hierarchy transform; unlike decomposed TRS this preserves shear.
    pub fn world_matrix(&self, id: ObjectId) -> Option<crate::three::Mat4> {
        use crate::three::{Mat4, Quat, Vec3};
        let mut matrix = Mat4::IDENTITY;
        let mut cursor = Some(id);
        for _ in 0..=self.objects.len() {
            let Some(id) = cursor else {
                return Some(matrix);
            };
            let object = self.get(id)?;
            let local = object.transform();
            let rotation = Quat::from_xyzw(
                local.rotation.x,
                local.rotation.y,
                local.rotation.z,
                local.rotation.w,
            )
            .normalize();
            matrix = Mat4::from_scale_rotation_translation(
                Vec3::new(local.scale.x, local.scale.y, local.scale.z),
                rotation,
                Vec3::new(
                    local.translation.x,
                    local.translation.y,
                    local.translation.z,
                ),
            ) * matrix;
            cursor = object.parent();
        }
        None
    }
    /// Returns the composed world transform, including all parents.
    pub fn world_transform(&self, id: ObjectId) -> Option<Transform3d> {
        self.world_transform_inner(id, 0)
    }
    fn world_transform_inner(&self, id: ObjectId, depth: usize) -> Option<Transform3d> {
        if depth > self.objects.len() {
            return None;
        }
        let object = self.get(id)?;
        let local = Transform3d::from(object.transform());
        match object.parent() {
            Some(parent) => self
                .world_transform_inner(parent, depth + 1)
                .map(|parent| Transform3d::composed(parent, local)),
            None => Some(local),
        }
    }
    pub(crate) fn update(&mut self, time: Time) {
        for object in &mut self.objects {
            let mut context = super::component::ComponentContext {
                object: object.id(),
                time,
            };
            object.update_components(&mut context);
        }
    }
}
#[derive(Default)]
pub struct SceneManager {
    scenes: Vec<Scene>,
    active: Option<SceneId>,
    next_id: u32,
}
impl SceneManager {
    pub fn create(&mut self, name: impl Into<String>) -> SceneId {
        let id = SceneId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.scenes.push(Scene::new(id, name));
        if self.active.is_none() {
            self.active = Some(id);
        }
        id
    }
    pub fn set_active(&mut self, id: SceneId) -> bool {
        if self.scenes.iter().any(|scene| scene.id == id) {
            self.active = Some(id);
            true
        } else {
            false
        }
    }
    pub fn active(&self) -> Option<&Scene> {
        self.active
            .and_then(|id| self.scenes.iter().find(|scene| scene.id == id))
    }
    pub fn active_mut(&mut self) -> Option<&mut Scene> {
        self.active
            .and_then(|id| self.scenes.iter_mut().find(|scene| scene.id == id))
    }
    pub fn active_id(&self) -> Option<SceneId> { self.active }
    pub fn get(&self, id: SceneId) -> Option<&Scene> {
        self.scenes.iter().find(|scene| scene.id == id)
    }
    pub fn get_mut(&mut self, id: SceneId) -> Option<&mut Scene> {
        self.scenes.iter_mut().find(|scene| scene.id == id)
    }
    pub fn len(&self) -> usize {
        self.scenes.len()
    }
    pub fn scenes(&self) -> impl Iterator<Item = &Scene> { self.scenes.iter() }
    pub fn find_by_name(&self, name: &str) -> Option<&Scene> { self.scenes.iter().find(|scene| scene.name == name) }
}
