//! Lightweight 3D editor camera and selection state.
pub mod interaction;

use crate::{
    engine::{ObjectId, SceneId, SceneManager},
    graphics::{Quat, Vec3},
    renderer::{Camera3d, Viewport},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoMode {
    Translate,
    Rotate,
    Scale,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EditorCamera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub viewport: Viewport,
}
impl Default for EditorCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: 0.8,
            pitch: 0.35,
            distance: 6.0,
            viewport: Viewport::new(1280, 720),
        }
    }
}
impl EditorCamera {
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw += dx;
        self.pitch = (self.pitch + dy).clamp(-1.5, 1.5);
    }
    pub fn zoom(&mut self, amount: f32) {
        self.distance = (self.distance * (1.0 - amount * 0.1)).clamp(0.25, 1000.0);
    }
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.target.x += dx;
        self.target.y += dy;
    }
    pub fn position(self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(
            self.target.x + self.distance * cp * self.yaw.sin(),
            self.target.y + self.distance * self.pitch.sin(),
            self.target.z + self.distance * cp * self.yaw.cos(),
        )
    }
    pub fn camera(self) -> Camera3d {
        Camera3d {
            position: self.position(),
            target: self.target,
            viewport: self.viewport,
            ..Default::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode {
    None,
    Object,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorSelection {
    pub selected: Option<ObjectId>,
}
impl EditorSelection {
    pub fn select(&mut self, object: ObjectId) {
        self.selected = Some(object);
    }
    pub fn clear(&mut self) {
        self.selected = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditCommand {
    SetPosition {
        scene: SceneId,
        object: ObjectId,
        before: Vec3,
        after: Vec3,
    },
    SetRotation {
        scene: SceneId,
        object: ObjectId,
        before: Quat,
        after: Quat,
    },
    SetScale {
        scene: SceneId,
        object: ObjectId,
        before: Vec3,
        after: Vec3,
    },
}
pub struct EditorSession {
    pub scenes: SceneManager,
    pub camera: EditorCamera,
    pub selection: EditorSelection,
    undo: Vec<EditCommand>,
    redo: Vec<EditCommand>,
}
impl Default for EditorSession {
    fn default() -> Self {
        Self {
            scenes: SceneManager::default(),
            camera: EditorCamera::default(),
            selection: EditorSelection::default(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}
impl EditorSession {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn select(&mut self, scene: SceneId, object: ObjectId) -> bool {
        if self
            .scenes
            .get(scene)
            .and_then(|scene| scene.get(object))
            .is_some()
        {
            self.selection.select(object);
            self.scenes.set_active(scene);
            true
        } else {
            false
        }
    }
    pub fn move_selected(&mut self, position: Vec3) -> bool {
        let scene = self.scenes.active().map(|scene| scene.id);
        let object = self.selection.selected;
        let (Some(scene), Some(object)) = (scene, object) else {
            return false;
        };
        let Some(target) = self.scenes.get(scene).and_then(|scene| scene.get(object)) else {
            return false;
        };
        let before = target.transform().translation;
        if before == position {
            return false;
        }
        if let Some(target) = self
            .scenes
            .get_mut(scene)
            .and_then(|scene| scene.get_mut(object))
        {
            target.set_position(position);
            self.undo.push(EditCommand::SetPosition {
                scene,
                object,
                before,
                after: position,
            });
            self.redo.clear();
            true
        } else {
            false
        }
    }
    pub fn undo(&mut self) -> bool {
        let Some(command) = self.undo.pop() else {
            return false;
        };
        self.apply_command(command, false);
        self.redo.push(command);
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(command) = self.redo.pop() else {
            return false;
        };
        self.apply_command(command, true);
        self.undo.push(command);
        true
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn rotate_selected(&mut self, rotation: Quat) -> bool {
        let Some((scene, object)) = self.selected_target() else {
            return false;
        };
        let Some(target) = self.scenes.get(scene).and_then(|scene| scene.get(object)) else {
            return false;
        };
        let before = target.transform().rotation;
        if before == rotation {
            return false;
        }
        if let Some(target) = self
            .scenes
            .get_mut(scene)
            .and_then(|scene| scene.get_mut(object))
        {
            target.set_rotation(rotation);
            self.undo.push(EditCommand::SetRotation {
                scene,
                object,
                before,
                after: rotation,
            });
            self.redo.clear();
            true
        } else {
            false
        }
    }
    pub fn scale_selected(&mut self, scale: Vec3) -> bool {
        if [scale.x, scale.y, scale.z]
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.)
        {
            return false;
        }
        let Some((scene, object)) = self.selected_target() else {
            return false;
        };
        let Some(target) = self.scenes.get(scene).and_then(|scene| scene.get(object)) else {
            return false;
        };
        let before = target.transform().scale;
        if before == scale {
            return false;
        }
        if let Some(target) = self
            .scenes
            .get_mut(scene)
            .and_then(|scene| scene.get_mut(object))
        {
            target.set_scale(scale);
            self.undo.push(EditCommand::SetScale {
                scene,
                object,
                before,
                after: scale,
            });
            self.redo.clear();
            true
        } else {
            false
        }
    }
    fn selected_target(&self) -> Option<(SceneId, ObjectId)> {
        Some((self.scenes.active()?.id, self.selection.selected?))
    }
    fn apply_command(&mut self, command: EditCommand, forward: bool) {
        let (scene, object) = match command {
            EditCommand::SetPosition { scene, object, .. }
            | EditCommand::SetRotation { scene, object, .. }
            | EditCommand::SetScale { scene, object, .. } => (scene, object),
        };
        if let Some(target) = self
            .scenes
            .get_mut(scene)
            .and_then(|scene| scene.get_mut(object))
        {
            match command {
                EditCommand::SetPosition { before, after, .. } => {
                    target.set_position(if forward { after } else { before })
                }
                EditCommand::SetRotation { before, after, .. } => {
                    target.set_rotation(if forward { after } else { before })
                }
                EditCommand::SetScale { before, after, .. } => {
                    target.set_scale(if forward { after } else { before })
                }
            }
        }
    }
}
