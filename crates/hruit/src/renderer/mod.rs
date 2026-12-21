//! Backend-neutral 2D/3D render flow: camera -> passes -> backend.

use crate::{
    graphics::{Color, DrawCommand, Frame, Vec2, Vec3},
    space::Ray,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
impl Viewport {
    pub const fn new(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }
    pub fn aspect(self) -> f32 {
        if self.height == 0 {
            1.0
        } else {
            self.width as f32 / self.height as f32
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2d {
    pub position: Vec2,
    pub zoom: f32,
    pub viewport: Viewport,
    pub clear: Color,
}
impl Default for Camera2d {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
            viewport: Viewport::new(1280, 720),
            clear: Color::rgb(0.08, 0.09, 0.12),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera3d {
    pub position: Vec3,
    pub target: Vec3,
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
    pub viewport: Viewport,
    pub clear: Color,
}
impl Default for Camera3d {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            fov_degrees: 60.0,
            near: 0.1,
            far: 1000.0,
            viewport: Viewport::new(1280, 720),
            clear: Color::rgb(0.03, 0.04, 0.07),
        }
    }
}
impl Camera3d {
    /// Projects into the same pixel coordinates consumed by `screen_ray`.
    pub fn project(self, point: Vec3) -> Option<Vec2> {
        if self.viewport.width == 0 || self.viewport.height == 0 {
            return None;
        }
        let forward = self.target.sub(self.position).normalized();
        let right = forward.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
        if right == Vec3::ZERO {
            return None;
        }
        let up = right.cross(forward);
        let relative = point.sub(self.position);
        let depth = relative.dot(forward);
        if depth < self.near || depth > self.far {
            return None;
        }
        let focal = self.viewport.height as f32 * 0.5 / (self.fov_degrees.to_radians() * 0.5).tan();
        Some(Vec2::new(
            self.viewport.x as f32
                + self.viewport.width as f32 * 0.5
                + relative.dot(right) * focal / depth,
            self.viewport.y as f32 + self.viewport.height as f32 * 0.5
                - relative.dot(up) * focal / depth,
        ))
    }
    /// Builds a world-space ray from a pixel in the camera viewport.
    pub fn screen_ray(self, screen_x: f32, screen_y: f32) -> Option<Ray> {
        if self.viewport.width == 0 || self.viewport.height == 0 {
            return None;
        }
        let aspect = self.viewport.aspect();
        let ndc_x = ((screen_x - self.viewport.x as f32) / self.viewport.width as f32) * 2.0 - 1.0;
        let ndc_y = 1.0 - ((screen_y - self.viewport.y as f32) / self.viewport.height as f32) * 2.0;
        let forward = self.target.sub(self.position).normalized();
        if forward == Vec3::ZERO {
            return None;
        }
        let world_up = Vec3::new(0.0, 1.0, 0.0);
        let right = forward.cross(world_up).normalized();
        let up = right.cross(forward).normalized();
        let tangent = (self.fov_degrees.to_radians() * 0.5).tan();
        let direction = forward
            .add(right.scaled(ndc_x * aspect * tangent))
            .add(up.scaled(ndc_y * tangent))
            .normalized();
        Some(Ray {
            origin: self.position,
            direction,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    TwoD(Camera2d),
    ThreeD(Camera3d),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderPassKind {
    Clear,
    Opaque2d,
    Transparent2d,
    Opaque3d,
    Transparent3d,
    Ui,
}
#[derive(Clone, Debug)]
pub struct RenderPass {
    pub kind: RenderPassKind,
    pub commands: Vec<DrawCommand>,
}
#[derive(Clone, Debug)]
pub struct RenderFrame {
    pub number: u64,
    pub view: View,
    pub passes: Vec<RenderPass>,
    pub stats: RenderStats,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub submitted: usize,
    pub batches: usize,
    pub culled: usize,
}
impl RenderFrame {
    pub fn new(number: u64, view: View) -> Self {
        Self {
            number,
            view,
            stats: RenderStats::default(),
            passes: vec![
                RenderPass {
                    kind: RenderPassKind::Clear,
                    commands: Vec::new(),
                },
                RenderPass {
                    kind: RenderPassKind::Opaque3d,
                    commands: Vec::new(),
                },
                RenderPass {
                    kind: RenderPassKind::Transparent3d,
                    commands: Vec::new(),
                },
                RenderPass {
                    kind: RenderPassKind::Opaque2d,
                    commands: Vec::new(),
                },
                RenderPass {
                    kind: RenderPassKind::Transparent2d,
                    commands: Vec::new(),
                },
                RenderPass {
                    kind: RenderPassKind::Ui,
                    commands: Vec::new(),
                },
            ],
        }
    }
    pub fn command_count(&self) -> usize {
        self.passes.iter().map(|pass| pass.commands.len()).sum()
    }
}
pub trait Renderer {
    fn begin_frame(&mut self, frame: &RenderFrame);
    fn submit(&mut self, pass: RenderPassKind, commands: &[DrawCommand]);
    fn end_frame(&mut self, frame: &RenderFrame);
}
#[derive(Default)]
pub struct NullRenderer {
    pub frames: u64,
    pub commands: usize,
}
impl Renderer for NullRenderer {
    fn begin_frame(&mut self, _frame: &RenderFrame) {
        self.commands = 0;
    }
    fn submit(&mut self, _pass: RenderPassKind, commands: &[DrawCommand]) {
        self.commands += commands.len();
    }
    fn end_frame(&mut self, _frame: &RenderFrame) {
        self.frames += 1;
    }
}
pub struct RenderPipeline<R> {
    pub backend: R,
    next_frame: u64,
}
impl<R: Renderer> RenderPipeline<R> {
    pub fn new(backend: R) -> Self {
        Self {
            backend,
            next_frame: 0,
        }
    }
    pub fn render(&mut self, view: View, source: &Frame) -> RenderFrame {
        self.render_with_limit(view, source, usize::MAX)
    }
    pub fn render_with_limit(
        &mut self,
        view: View,
        source: &Frame,
        max_commands: usize,
    ) -> RenderFrame {
        let mut frame = RenderFrame::new(self.next_frame, view);
        self.next_frame = self.next_frame.saturating_add(1);
        self.backend.begin_frame(&frame);
        for command in &source.commands {
            if frame.stats.submitted >= max_commands {
                frame.stats.culled += 1;
                continue;
            }
            let kind = match command {
                DrawCommand::Mesh3d { .. } => RenderPassKind::Opaque3d,
                DrawCommand::Mesh2d { .. } => RenderPassKind::Opaque2d,
                DrawCommand::Sprite { .. } => RenderPassKind::Transparent2d,
            };
            frame
                .passes
                .iter_mut()
                .find(|pass| pass.kind == kind)
                .unwrap()
                .commands
                .push(command.clone());
            frame.stats.submitted += 1;
        }
        frame.stats.batches = frame
            .passes
            .iter()
            .filter(|pass| !pass.commands.is_empty())
            .count();
        for pass in &frame.passes {
            self.backend.submit(pass.kind, &pass.commands);
        }
        self.backend.end_frame(&frame);
        frame
    }
}
#[cfg(feature = "desktop")]
pub mod desktop;
