//! Handle-based Object3D hierarchy. Affine matrices retain shear under parents.
use crate::three::{Instance, Mat4};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Group,
    Mesh { mesh: usize, material: usize },
}
struct Node {
    name: String,
    kind: NodeKind,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    local: Mat4,
    world: Mat4,
    visible: bool,
    world_visible: bool,
}
#[derive(Default)]
pub struct SceneGraph {
    nodes: Vec<Node>,
    dirty: bool,
}
impl SceneGraph {
    pub fn add(&mut self, name: impl Into<String>, kind: NodeKind) -> NodeId {
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            name: name.into(),
            kind,
            parent: None,
            children: Vec::new(),
            local: Mat4::IDENTITY,
            world: Mat4::IDENTITY,
            visible: true,
            world_visible: true,
        });
        self.dirty = true;
        id
    }
    pub fn name(&self, id: NodeId) -> Option<&str> {
        self.nodes.get(id.0).map(|node| node.name.as_str())
    }
    pub fn set_local(&mut self, id: NodeId, local: Mat4) -> Result<(), &'static str> {
        if !local.is_finite()
            || local.x_axis.w != 0.0
            || local.y_axis.w != 0.0
            || local.z_axis.w != 0.0
            || local.w_axis.w != 1.0
            || local.determinant() <= 0.0
        {
            return Err("Expected finite, nonsingular, orientation-preserving affine matrix; bake reflections at import");
        }
        self.nodes.get_mut(id.0).ok_or("Unknown node")?.local = local;
        self.dirty = true;
        Ok(())
    }
    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> Result<(), &'static str> {
        self.nodes.get_mut(id.0).ok_or("Unknown node")?.visible = visible;
        self.dirty = true;
        Ok(())
    }
    /// Reparent with optional preservation of the full world matrix.
    pub fn reparent(
        &mut self,
        child: NodeId,
        parent: Option<NodeId>,
        keep_world: bool,
    ) -> Result<(), &'static str> {
        if self.nodes.get(child.0).is_none() {
            return Err("Unknown child");
        }
        let mut cursor = parent;
        while let Some(id) = cursor {
            if id == child {
                return Err("Hierarchy cycle");
            }
            cursor = self.nodes.get(id.0).ok_or("Unknown parent")?.parent;
        }
        self.update();
        let local = if keep_world {
            let parent_world = parent
                .map(|id| self.nodes[id.0].world)
                .unwrap_or(Mat4::IDENTITY);
            if parent_world.determinant().abs() < 1e-10 {
                return Err("Singular parent");
            }
            parent_world.inverse() * self.nodes[child.0].world
        } else {
            self.nodes[child.0].local
        };
        if let Some(old) = self.nodes[child.0].parent {
            self.nodes[old.0].children.retain(|id| *id != child);
        }
        if let Some(parent) = parent {
            self.nodes[parent.0].children.push(child);
        }
        self.nodes[child.0].parent = parent;
        self.nodes[child.0].local = local;
        self.dirty = true;
        Ok(())
    }
    /// Updates once after edits; repeated calls without edits do no traversal.
    pub fn update(&mut self) {
        if !self.dirty {
            return;
        }
        let mut stack: Vec<_> = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.parent.is_none())
            .map(|(index, _)| NodeId(index))
            .collect();
        while let Some(id) = stack.pop() {
            let (parent, visible) = self.nodes[id.0]
                .parent
                .map(|p| (self.nodes[p.0].world, self.nodes[p.0].world_visible))
                .unwrap_or((Mat4::IDENTITY, true));
            let node = &mut self.nodes[id.0];
            node.world = parent * node.local;
            node.world_visible = visible && node.visible;
            stack.extend(node.children.iter().copied());
        }
        self.dirty = false;
    }
    pub fn world_matrix(&mut self, id: NodeId) -> Option<Mat4> {
        self.update();
        self.nodes.get(id.0).map(|node| node.world)
    }
    pub fn write_instances(&mut self, out: &mut Vec<Instance>) {
        self.update();
        out.clear();
        for node in &self.nodes {
            if !node.world_visible {
                continue;
            }
            if let NodeKind::Mesh { mesh, material } = node.kind {
                out.push(Instance {
                    mesh,
                    material,
                    world: node.world,
                });
            }
        }
    }
}
