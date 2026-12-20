//! cargo run --example opengl_model -- path/to/static-model.glb
#![cfg_attr(windows, windows_subsystem = "windows")]
use eframe::{
    egui,
    glow::{self, HasContext},
};
use hruit::three::{self, Mat4, Model, Vec3};
use std::sync::Arc;

struct Viewer {
    model: Arc<Model>,
    gpu: Arc<three::opengl::GlModel>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: Vec3,
    selected: Option<usize>,
}
impl eframe::App for Viewer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tools").show(ctx, |ui| {
            ui.label("HRUIT | OpenGL 3.3 | drag: orbit | wheel: zoom");
            let groups = three::batches(&self.model.instances).len();
            ui.label(format!(
                "{} instances / {} batches before frustum culling",
                self.model.instances.len(),
                groups
            ));
            ui.label(
                self.selected
                    .map(|index| format!("Selected instance: {index}"))
                    .unwrap_or_else(|| "Click a model to pick its triangle surface".into()),
            );
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
            if response.dragged() {
                let delta = ctx.input(|input| input.pointer.delta());
                self.yaw -= delta.x * 0.01;
                self.pitch = (self.pitch + delta.y * 0.01).clamp(-1.5, 1.5);
            }
            if response.hovered() {
                let scroll = ctx.input(|input| input.raw_scroll_delta.y);
                self.distance = (self.distance * (-scroll * 0.001).exp()).clamp(0.1, 10000.0);
            }
            let eye = self.target
                + Vec3::new(
                    self.yaw.sin() * self.pitch.cos(),
                    self.pitch.sin(),
                    self.yaw.cos() * self.pitch.cos(),
                ) * self.distance;
            let mut camera = three::PerspectiveCamera {
                aspect: rect.width().max(1.0) / rect.height().max(1.0),
                near: 0.01,
                far: 20000.0,
                ..Default::default()
            };
            if camera.look_at(eye, self.target, Vec3::Y).is_err() {
                return;
            }
            let Ok(vp) = camera.view_projection() else {
                return;
            };
            if response.clicked() {
                if let Some(pointer) = response.interact_pointer_pos() {
                    self.selected = camera
                        .screen_ray(
                            [pointer.x - rect.left(), pointer.y - rect.top()],
                            rect.width().max(1.0) as u32,
                            rect.height().max(1.0) as u32,
                        )
                        .and_then(|ray| three::raycast(&self.model, ray, 0.0, f32::INFINITY))
                        .map(|hit| hit.instance);
                }
            }
            let gpu = self.gpu.clone();
            let model = self.model.clone();
            ui.painter().add(egui::PaintCallback {
                rect,
                callback: Arc::new(eframe::egui_glow::CallbackFn::new(
                    move |_, painter| unsafe {
                        let gl = painter.gl();
                        gl.clear_color(0.10, 0.15, 0.19, 1.0);
                        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                        let _ = gpu.draw(&model, vp);
                    },
                )),
            });
        });
    }
}
fn demo() -> Model {
    let positions = [
        [-1., -1., -1.],
        [1., -1., -1.],
        [1., 1., -1.],
        [-1., 1., -1.],
        [-1., -1., 1.],
        [1., -1., 1.],
        [1., 1., 1.],
        [-1., 1., 1.],
    ];
    let vertices = positions
        .into_iter()
        .map(|position| three::Vertex {
            uv: [position[0] * 0.5 + 0.5, position[1] * 0.5 + 0.5],
            position,
            normal: Vec3::from(position).normalize().to_array(),
        })
        .collect();
    let indices = vec![
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 1, 2, 6, 1, 6, 5,
        0, 4, 7, 0, 7, 3,
    ];
    Model {
        textures: vec![three::Texture {
            width: 2,
            height: 2,
            rgba: vec![
                240, 240, 240, 255, 40, 120, 80, 255, 40, 120, 80, 255, 240, 240, 240, 255,
            ],
        }],
        meshes: vec![three::Mesh { vertices, indices }],
        materials: vec![three::Material {
            base_texture: Some(0),
            base_color: [0.35, 0.75, 0.55, 1.0],
            metallic: 0.0,
            roughness: 0.7,
        }],
        instances: (0..100)
            .map(|index| three::Instance {
                mesh: 0,
                material: 0,
                world: Mat4::from_translation(Vec3::new(
                    (index % 10) as f32 * 3.0,
                    0.0,
                    (index / 10) as f32 * 3.0,
                )),
            })
            .collect(),
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = if let Some(path) = std::env::args_os().nth(1) {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?
            .take(64 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        three::load_glb(&bytes).map_err(std::io::Error::other)?
    } else {
        demo()
    };
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for instance in &model.instances {
        for vertex in &model.meshes[instance.mesh].vertices {
            let point = instance.world.transform_point3(Vec3::from(vertex.position));
            low = low.min(point);
            high = high.max(point);
        }
    }
    let target = if low.is_finite() {
        (low + high) * 0.5
    } else {
        Vec3::ZERO
    };
    let distance = if low.is_finite() {
        (high - low).length().max(1.0) * 1.3
    } else {
        5.0
    };
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        depth_buffer: 24,
        ..Default::default()
    };
    eframe::run_native(
        "Hruit OpenGL Model Viewer",
        options,
        Box::new(move |cc| {
            let gl = cc.gl.clone().ok_or("Missing GL context")?;
            let gpu = unsafe { three::opengl::GlModel::upload(gl, &model) }
                .map_err(std::io::Error::other)?;
            Ok(Box::new(Viewer {
                model: Arc::new(model),
                gpu: Arc::new(gpu),
                yaw: 0.7,
                pitch: 0.4,
                distance,
                target,
                selected: None,
            }))
        }),
    )?;
    Ok(())
}
