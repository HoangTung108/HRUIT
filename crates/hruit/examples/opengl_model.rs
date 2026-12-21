//! cargo run --example opengl_model -- path/to/static-model.glb
#![cfg_attr(windows, windows_subsystem = "windows")]
use eframe::{
    egui,
    glow::{self, HasContext},
};
use hruit::three::{self, Mat4, Model, Vec3};
use std::sync::{Arc, Mutex};

struct Viewer {
    model: Arc<Model>,
    gpu: Arc<three::opengl::GlModel>,
    sky: Arc<three::opengl::SkyRenderer>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: Vec3,
    selected: Option<usize>,
    shadow: Arc<Mutex<three::opengl::ShadowMap>>,
    light: three::lighting::Lighting,
    bounds: three::Aabb,
    shadows: bool,
    sun_angle: f32,
    report: Arc<Mutex<String>>,
}
impl eframe::App for Viewer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tools").show(ctx, |ui| {
            ui.label("HRUIT | OpenGL 3.3 | drag: orbit | wheel: zoom");
            let groups = three::winding_batches(&self.model.instances).len();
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
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.shadows, "Realtime shadows");
                ui.add(egui::Slider::new(&mut self.sun_angle, 0.0..=6.28).text("Sun azimuth"));
                ui.add(
                    egui::Slider::new(&mut self.light.intensity, 0.0..=5.0).text("Sun intensity"),
                );
                ui.add(egui::Slider::new(&mut self.light.exposure, 0.1..=3.0).text("Exposure"));
            });
            ui.label(self.report.lock().unwrap().as_str());
        });
        self.light.direction =
            Vec3::new(self.sun_angle.cos(), 0.65, self.sun_angle.sin()).normalize();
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
            let sky = self.sky.clone();
            let model = self.model.clone();
            let shadow = self.shadow.clone();
            let light = self.light;
            let shadows = self.shadows;
            let matrix = light.shadow_matrix(self.bounds).unwrap();
            let report = self.report.clone();
            let report_context = ctx.clone();
            ui.painter().add(egui::PaintCallback {
                rect,
                callback: Arc::new(eframe::egui_glow::CallbackFn::new(
                    move |_, painter| unsafe {
                        let gl = painter.gl();
                        gl.clear_color(0.10, 0.15, 0.19, 1.0);
                        gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                        let mut map = shadow.lock().unwrap();
                        map.settings.enabled = shadows;
                        let result = sky
                            .draw(
                                camera,
                                three::opengl::SkySettings {
                                    sun_direction: light.direction,
                                    exposure: light.exposure,
                                    ..Default::default()
                                },
                            )
                            .and_then(|_| map.update(&gpu, &model, matrix, 0))
                            .and_then(|shadow_calls| {
                                gpu.draw_pbr(&model, vp, camera.world.w_axis.truncate(), light, Some(&map))
                                    .map(|stats| (shadow_calls, stats))
                            });
                        let message = match result {
                            Ok((shadow_calls, stats)) => format!(
                                "Color draws: {} | Shadow draws: {} | Culled: {}",
                                stats.draw_calls, shadow_calls, stats.culled
                            ),
                            Err(error) => format!("Render error: {error}"),
                        };
                        let mut report = report.lock().unwrap();
                        if *report != message {
                            *report = message;
                            report_context.request_repaint();
                        }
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
    let indices = vec![
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 1, 2, 6, 1, 6, 5,
        0, 4, 7, 0, 7, 3,
    ];
    let mut vertices = Vec::with_capacity(indices.len());
    for face in indices.chunks_exact(3) {
        let a = Vec3::from(positions[face[0]]);
        let b = Vec3::from(positions[face[1]]);
        let c = Vec3::from(positions[face[2]]);
        let normal = (b - a).cross(c - a).normalize();
        for index in face {
            let position = positions[*index];
            let uv = if normal.x.abs() > 0.5 {
                [position[2], position[1]]
            } else if normal.y.abs() > 0.5 {
                [position[0], position[2]]
            } else {
                [position[0], position[1]]
            };
            vertices.push(three::Vertex {
                position,
                normal: normal.to_array(),
                uv: [uv[0] * 0.5 + 0.5, uv[1] * 0.5 + 0.5],
            });
        }
    }
    let indices = (0..vertices.len() as u32).collect();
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
    let mut model = if let Some(path) = std::env::args_os().nth(1) {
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
    let extent = if low.is_finite() {
        (high - low).length().max(2.0) * 0.6
    } else {
        5.0
    };
    let floor_y = if low.is_finite() { low.y - 0.02 } else { -1.0 };
    let mesh = model.meshes.len();
    let material = model.materials.len();
    model.meshes.push(three::Mesh {
        vertices: [
            [-extent, floor_y, -extent],
            [extent, floor_y, -extent],
            [extent, floor_y, extent],
            [-extent, floor_y, extent],
        ]
        .into_iter()
        .map(|position| three::Vertex {
            position,
            normal: [0., 1., 0.],
            uv: [0., 0.],
        })
        .collect(),
        indices: vec![0, 2, 1, 0, 3, 2],
    });
    model.materials.push(three::Material {
        base_color: [0.35, 0.38, 0.32, 1.0],
        metallic: 0.,
        roughness: 1.,
        base_texture: None,
    });
    let floor_center = Vec3::new(target.x, 0., target.z);
    model.instances.push(three::Instance {
        mesh,
        material,
        world: Mat4::from_translation(floor_center),
    });
    let floor_low = Vec3::new(target.x - extent, floor_y, target.z - extent);
    let floor_high = Vec3::new(target.x + extent, floor_y, target.z + extent);
    let bounds = three::Aabb {
        min: low.min(floor_low),
        max: high.max(floor_high),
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
            let gpu = unsafe { three::opengl::GlModel::upload(gl.clone(), &model) }
                .map_err(std::io::Error::other)?;
            let sky = unsafe { three::opengl::SkyRenderer::new(gl.clone()) }
                .map_err(std::io::Error::other)?;
            let shadow = unsafe {
                three::opengl::ShadowMap::new(gl, three::lighting::ShadowSettings::default())
            }
            .map_err(std::io::Error::other)?;
            Ok(Box::new(Viewer {
                model: Arc::new(model),
                gpu: Arc::new(gpu),
                sky: Arc::new(sky),
                yaw: 0.7,
                pitch: 0.4,
                distance,
                target,
                selected: None,
                shadow: Arc::new(Mutex::new(shadow)),
                light: Default::default(),
                bounds,
                shadows: true,
                sun_angle: 0.7,
                report: Arc::new(Mutex::new(String::new())),
            }))
        }),
    )?;
    Ok(())
}
