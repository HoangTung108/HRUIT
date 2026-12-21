//! Standalone graphics player. Loads packaged assets relative to its executable.
#![cfg_attr(windows, windows_subsystem = "windows")]
use hruit::desktop as eframe;
use hruit::renderer::desktop as gpu;
use hruit::{
    egui,
    player::{PlayerScene, ResourceBundle},
    three,
};
use std::sync::Arc;
struct Player {
    renderer: Arc<gpu::EditorRenderer>,
    scene: Result<PlayerScene, String>,
    _resources: Option<ResourceBundle>,
}
impl eframe::App for Player {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| match &self.scene {
                Err(error) => {
                    ui.heading("Unable to load application");
                    ui.label(error);
                }
                Ok(scene) => {
                    let (rect, _) =
                        ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
                    let light = gpu::SceneLight {
                        lighting: three::lighting::Lighting {
                            direction: scene.light_direction.into(),
                            color: scene.light_color.into(),
                            intensity: scene.light_intensity,
                            exposure: scene.exposure,
                            ..Default::default()
                        },
                        shadows: scene.shadows,
                        bias: scene.shadow_bias,
                        slope_bias: scene.shadow_slope_bias,
                    };
                    let instances = scene
                        .objects
                        .iter()
                        .map(|world| three::Instance {
                            mesh: 0,
                            material: 0,
                            world: three::Mat4::from_cols_array(world),
                        })
                        .collect();
                    self.renderer.submit(
                        ui.painter(),
                        rect,
                        scene.camera(),
                        instances,
                        scene.sky(),
                        light,
                        false,
                    );
                }
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}
fn main() -> eframe::Result<()> {
    let resources = ResourceBundle::beside_executable();
    let scene = resources
        .as_ref()
        .map_err(Clone::clone)
        .and_then(ResourceBundle::startup_scene);
    if std::env::args().any(|a| a == "--verify") {
        match scene {
            Ok(scene) => {
                println!(
                    "Verified resources and {} scene objects",
                    scene.objects.len()
                );
                return Ok(());
            }
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
    }
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        depth_buffer: 24,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280., 720.])
            .with_title("Hruit Application"),
        ..Default::default()
    };
    eframe::run_native(
        "Hruit Application",
        options,
        Box::new(move |cc| {
            let gl = cc.gl.clone().ok_or("OpenGL unavailable")?;
            let renderer =
                unsafe { gpu::EditorRenderer::new(gl) }.map_err(std::io::Error::other)?;
            Ok(Box::new(Player {
                renderer: Arc::new(renderer),
                scene,
                _resources: resources.ok(),
            }))
        }),
    )
}
