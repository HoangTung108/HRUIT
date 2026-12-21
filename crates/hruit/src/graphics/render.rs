use super::{Color, Mat4, Vec2};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MaterialId(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    #[default]
    Opaque,
    Alpha,
    Additive,
}
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    Sprite {
        texture: Option<TextureId>,
        transform: Mat4,
        size: Vec2,
        tint: Color,
        layer: i16,
    },
    Mesh2d {
        material: MaterialId,
        vertices: usize,
        indices: usize,
        layer: i16,
    },
    Mesh3d {
        material: MaterialId,
        vertices: usize,
        indices: usize,
        transform: Mat4,
        depth: f32,
    },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    pub draw_calls: usize,
    pub sprites: usize,
    pub triangles: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub commands: Vec<DrawCommand>,
    pub stats: FrameStats,
}
pub struct RenderQueue {
    frame: Frame,
}
impl RenderQueue {
    pub fn new() -> Self {
        Self {
            frame: Frame::default(),
        }
    }
    pub fn clear(&mut self) {
        self.frame.commands.clear();
        self.frame.stats = FrameStats::default();
    }
    pub fn sprite(
        &mut self,
        texture: Option<TextureId>,
        transform: Mat4,
        size: Vec2,
        tint: Color,
        layer: i16,
    ) {
        self.frame.commands.push(DrawCommand::Sprite {
            texture,
            transform,
            size,
            tint,
            layer,
        });
    }
    pub fn mesh_2d(&mut self, material: MaterialId, vertices: usize, indices: usize, layer: i16) {
        self.frame.commands.push(DrawCommand::Mesh2d {
            material,
            vertices,
            indices,
            layer,
        });
    }
    pub fn mesh_3d(
        &mut self,
        material: MaterialId,
        vertices: usize,
        indices: usize,
        transform: Mat4,
        depth: f32,
    ) {
        self.frame.commands.push(DrawCommand::Mesh3d {
            material,
            vertices,
            indices,
            transform,
            depth,
        });
    }
    pub fn finish(mut self) -> Frame {
        self.frame
            .commands
            .sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
        self.frame.stats.draw_calls = self.frame.commands.len();
        self.frame.stats.sprites = self
            .frame
            .commands
            .iter()
            .filter(|c| matches!(c, DrawCommand::Sprite { .. }))
            .count();
        self.frame.stats.triangles = self
            .frame
            .commands
            .iter()
            .map(|c| match c {
                DrawCommand::Mesh2d { indices, .. } | DrawCommand::Mesh3d { indices, .. } => {
                    indices / 3
                }
                _ => 2,
            })
            .sum();
        self.frame
    }
}
impl Default for RenderQueue {
    fn default() -> Self {
        Self::new()
    }
}
fn sort_key(command: &DrawCommand) -> (u8, i32) {
    match command {
        DrawCommand::Mesh3d { depth, .. } => (0, (*depth * 1000.0) as i32),
        DrawCommand::Sprite { layer, .. } | DrawCommand::Mesh2d { layer, .. } => (1, *layer as i32),
    }
}
