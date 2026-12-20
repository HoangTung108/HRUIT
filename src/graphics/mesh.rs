use super::{Color, GraphicsError, Result, Vec2, Vec3};

const MAX_MESH_ELEMENTS: usize = 4_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex2d {
    pub position: Vec2,
    pub uv: Vec2,
    pub color: Color,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex3d {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mesh<V> {
    pub vertices: Vec<V>,
    pub indices: Vec<u32>,
}

impl<V> Mesh<V> {
    pub fn new(vertices: Vec<V>, indices: Vec<u32>) -> Result<Self> {
        if vertices.len() > MAX_MESH_ELEMENTS || indices.len() > MAX_MESH_ELEMENTS {
            return Err(GraphicsError::MeshTooLarge {
                vertices: vertices.len(),
                indices: indices.len(),
            });
        }
        if indices
            .iter()
            .copied()
            .find(|&i| i as usize >= vertices.len())
            .is_some()
        {
            let index = indices
                .iter()
                .copied()
                .find(|&i| i as usize >= vertices.len())
                .unwrap();
            return Err(GraphicsError::IndexOutOfBounds {
                index,
                vertex_count: vertices.len(),
            });
        }
        if !indices.is_empty() && indices.len() % 3 != 0 {
            return Err(GraphicsError::InvalidInput(
                "triangle index count must be divisible by three",
            ));
        }
        Ok(Self { vertices, indices })
    }
}

pub struct MeshBuilder<V> {
    vertices: Vec<V>,
    indices: Vec<u32>,
}
impl<V> MeshBuilder<V> {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }
    pub fn vertex(mut self, vertex: V) -> Self {
        self.vertices.push(vertex);
        self
    }
    pub fn triangle(mut self, a: u32, b: u32, c: u32) -> Self {
        self.indices.extend([a, b, c]);
        self
    }
    pub fn build(self) -> Result<Mesh<V>> {
        Mesh::new(self.vertices, self.indices)
    }
}
impl<V> Default for MeshBuilder<V> {
    fn default() -> Self {
        Self::new()
    }
}
