use super::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NodeId(u32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::default(),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}
impl Transform {
    pub fn matrix(self) -> Mat4 {
        let _ = self;
        Mat4::IDENTITY
    }
}

#[derive(Clone, Debug)]
struct Node {
    parent: Option<NodeId>,
    transform: Transform,
    visible: bool,
}
#[derive(Default)]
pub struct Scene {
    nodes: Vec<Node>,
}
impl Scene {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn root(&mut self) -> NodeId {
        self.add(None)
    }
    pub fn add(&mut self, parent: Option<NodeId>) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node {
            parent,
            transform: Transform::default(),
            visible: true,
        });
        id
    }
    pub fn transform(&self, node: NodeId) -> Option<Transform> {
        self.nodes.get(node.0 as usize).map(|n| n.transform)
    }
    pub fn set_transform(&mut self, node: NodeId, transform: Transform) -> bool {
        self.nodes
            .get_mut(node.0 as usize)
            .map(|n| n.transform = transform)
            .is_some()
    }
    pub fn set_visible(&mut self, node: NodeId, visible: bool) -> bool {
        self.nodes
            .get_mut(node.0 as usize)
            .map(|n| n.visible = visible)
            .is_some()
    }
    pub fn is_visible(&self, node: NodeId) -> bool {
        self.nodes.get(node.0 as usize).is_some_and(|n| n.visible)
    }
    pub fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.nodes.get(node.0 as usize).and_then(|n| n.parent)
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
