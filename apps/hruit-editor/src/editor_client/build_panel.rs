//! Nonblocking editor build jobs; scene capture stays on the UI thread.
use super::*;
use hruit::{
    build::{BuildOptions, BuildProfile, BuildTarget},
    package::{package_app, AppBuildOptions, PackageReport},
    player::PlayerScene,
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
};
enum Event {
    Progress(String),
    Finished(Result<PackageReport, String>),
}
pub struct BuildPanel {
    pub open: bool,
    profile: BuildProfile,
    offline: bool,
    output: String,
    job: Option<Receiver<Event>>,
    pub report: Option<PackageReport>,
    error: Option<String>,
    log: std::collections::VecDeque<String>,
}
impl Default for BuildPanel {
    fn default() -> Self {
        Self {
            open: false,
            profile: BuildProfile::Release,
            offline: false,
            output: format!(
                "dist/app-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
            ),
            job: None,
            report: None,
            error: None,
            log: Default::default(),
        }
    }
}
impl EditorClient {
    fn export_player_scene(&self) -> Result<PlayerScene, String> {
        let scene = self
            .editor
            .scenes
            .get(self.scene)
            .ok_or("No active scene")?;
        if !scene.get(self.camera_object).is_some_and(|o| {
            o.active()
                && o.get_component::<CameraComponent>()
                    .is_some_and(|c| c.enabled)
        }) {
            return Err("A valid active Camera is required".into());
        }
        let camera = self.runtime_game_camera();
        let light = self.scene_light();
        let data = PlayerScene {
            version: 1,
            camera_position: [camera.position.x, camera.position.y, camera.position.z],
            camera_target: [camera.target.x, camera.target.y, camera.target.z],
            fov: camera.fov_degrees,
            near: camera.near,
            far: camera.far,
            objects: scene
                .objects()
                .filter(|o| {
                    scene.is_active_in_hierarchy(o.id())
                        && o.get_component::<MeshRendererComponent>()
                            .is_some_and(|c| c.enabled)
                })
                .filter_map(|o| scene.world_matrix(o.id()).map(|m| m.to_cols_array()))
                .collect(),
            object_materials: scene.objects()
                .filter(|o|scene.is_active_in_hierarchy(o.id()) && o.get_component::<MeshRendererComponent>().is_some_and(|c|c.enabled))
                .filter(|o|scene.world_matrix(o.id()).is_some())
                .map(|o|o.get_component::<hruit::engine::PbrMaterialComponent>().copied().unwrap_or_default()).collect(),
            light_direction: light.lighting.direction.to_array(),
            light_color: light.lighting.color.to_array(),
            light_intensity: light.lighting.intensity,
            shadows: light.shadows,
            shadow_bias: light.bias,
            shadow_slope_bias: light.slope_bias,
            sky_zenith: self.sky.zenith.to_array(),
            sky_horizon: self.sky.horizon.to_array(),
            sky_ground: self.sky.ground.to_array(),
            exposure: self.sky.exposure,
            sun_glow: self.sky.sun_intensity,
        };
        data.validate()?;
        Ok(data)
    }
    pub(super) fn draw_build_panel(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.build_panel.job {
            let events: Vec<_> = rx.try_iter().collect();
            for event in events {
                match event {
                    Event::Progress(text) => {
                        self.build_panel.log.push_back(text);
                        if self.build_panel.log.len() > 200 {
                            self.build_panel.log.pop_front();
                        }
                    }
                    Event::Finished(result) => {
                        self.build_panel.job = None;
                        match result {
                            Ok(report) => {
                                self.notifications
                                    .push(NoticeKind::Success, "Application build completed");
                                self.build_panel.report = Some(report);
                                self.build_panel.error = None;
                            }
                            Err(e) => {
                                self.notifications.push(
                                    NoticeKind::Error,
                                    "Build failed - see Build Application for details",
                                );
                                self.build_panel.error = Some(e);
                            }
                        }
                    }
                }
            }
        }
        let mut open = self.build_panel.open;
        let mut start = false;
        egui::Window::new("Build Application")
            .open(&mut open)
            .default_width(440.)
            .show(ctx, |ui| {
                ui.label("Standalone Player - current scene");
                ui.small("Exports camera, cube instances, PBR materials, directional light and sky.");
                ui.small("Animation and physics runtime are not exported yet.");
                ui.add_enabled_ui(self.build_panel.job.is_none(), |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.build_panel.profile,
                            BuildProfile::Release,
                            "Release",
                        );
                        ui.selectable_value(
                            &mut self.build_panel.profile,
                            BuildProfile::Debug,
                            "Debug",
                        );
                        ui.checkbox(&mut self.build_panel.offline, "Offline");
                    });
                    ui.label("New output directory");
                    ui.text_edit_singleline(&mut self.build_panel.output);
                    start = ui
                        .add_enabled(!self.playing, egui::Button::new("Build Player"))
                        .clicked();
                });
                if self.build_panel.job.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Building in background...");
                    });
                }
                if let Some(error) = &self.build_panel.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, error);
                }
                if let Some(report) = &self.build_panel.report {
                    ui.label(report.output_dir.display().to_string());
                    ui.label(format!("{} packed resources", report.resource_count));
                    ui.horizontal(|ui| {
                        if ui.button("Run App").clicked() {
                            let mut command = std::process::Command::new(&report.executable);
                            command.current_dir(&report.output_dir);
                            #[cfg(windows)]
                            {
                                use std::os::windows::process::CommandExt;
                                command.creation_flags(0x08000000);
                            }
                            if let Err(e) = command.spawn() {
                                self.build_panel.error = Some(e.to_string());
                            }
                        }
                        if ui.button("Open Output").clicked() {
                            if let Err(e) = super::resources::reveal(&report.output_dir) {
                                self.build_panel.error = Some(e.to_string());
                            }
                        }
                    });
                }
                egui::ScrollArea::vertical()
                    .max_height(140.)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.build_panel.log {
                            ui.monospace(line);
                        }
                    });
            });
        self.build_panel.open = open;
        if start {
            let result = self.export_player_scene().and_then(|scene| scene.encode());
            match result {
                Err(e) => self.build_panel.error = Some(e),
                Ok(bytes) => {
                    let root = self.resources.project_root().to_path_buf();
                    let options = AppBuildOptions {
                        build: BuildOptions {
                            profile: self.build_panel.profile,
                            offline: self.build_panel.offline,
                            locked: true,
                            target: Some(BuildTarget::Bin("hruit-player".into())),
                            ..Default::default()
                        },
                        output_dir: PathBuf::from(&self.build_panel.output),
                        assets_dir: None,
                        runtime_files: vec![],
                        generated_assets: vec![(
                            PathBuf::from(hruit::player::STARTUP_SCENE),
                            bytes,
                        )],
                    };
                    let (tx, rx) = mpsc::channel();
                    self.build_panel.job = Some(rx);
                    self.build_panel.error = None;
                    self.build_panel.log.clear();
                    std::thread::spawn(move || {
                        let result = package_app(root, &options, |phase| {
                            let _ = tx.send(Event::Progress(phase.into()));
                        })
                        .map_err(|e| e.to_string());
                        let _ = tx.send(Event::Finished(result));
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_uses_current_camera_world_transforms_and_visible_meshes() {
        let mut client = EditorClient::default();
        client.create_cube();
        let id = client.editor.selection.selected.unwrap();
        client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .get_mut(id)
            .unwrap()
            .set_position(Vec3::new(2., 4., 6.));
        let data = client.export_player_scene().unwrap();
        assert_eq!(data.camera_position, [0., 3., 7.]);
        assert_eq!(data.objects.len(), 1);
        client.editor.scenes.get_mut(client.scene).unwrap().get_mut(id).unwrap()
            .add_component(hruit::engine::PbrMaterialComponent { base_color:[0.1,0.2,0.3,1.],metallic:0.9,roughness:0.15 });
        let material_export=client.export_player_scene().unwrap();
        assert_eq!(material_export.object_materials[0].metallic,0.9);
        assert_eq!(PlayerScene::decode(&material_export.encode().unwrap()).unwrap().object_materials,material_export.object_materials);
        let position = hruit::three::Mat4::from_cols_array(&data.objects[0])
            .transform_point3(hruit::three::Vec3::ZERO);
        assert_eq!(position, hruit::three::Vec3::new(2., 4., 6.));
        assert_eq!(
            PlayerScene::decode(&data.encode().unwrap())
                .unwrap()
                .objects,
            data.objects
        );
        client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .get_mut(client.camera_object)
            .unwrap()
            .set_active(false);
        assert!(client.export_player_scene().is_err());
    }
}
