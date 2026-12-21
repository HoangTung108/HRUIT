//! Lightweight Unity-like editor client: hierarchy, scene/game views,
//! inspector and project panel. It is intentionally data-oriented and keeps
//! allocations outside the hot paint path where practical.
#![cfg_attr(windows, windows_subsystem = "windows")]

use hruit::{
    editor::{EditorSession, GizmoMode},
    egui,
    engine::{CameraComponent, LightComponent, MeshRendererComponent, ObjectId, SceneId},
    graphics::{Quat, Vec3},
    renderer::Camera3d,
    space::{Bounds, Plane, Ray},
};
use std::sync::Arc;
use std::time::{Duration, Instant};
#[path = "editor_client/build_panel.rs"]
mod build_panel;
use hruit::desktop as eframe;
use hruit::gui::icons;
use hruit::renderer::desktop as gpu;
#[path = "editor_client/platform.rs"]
mod platform;
#[path = "editor_client/resources.rs"]
mod resources;
use hruit::gui::inspector::{component_section, vector_fields};
use icons::Icon;

struct EditorClient {
    build_panel: build_panel::BuildPanel,
    renderer: Option<Arc<gpu::EditorRenderer>>,
    sky: hruit::three::opengl::SkySettings,
    editor: EditorSession,
    scene: SceneId,
    camera_object: ObjectId,
    light_object: ObjectId,
    objects: Vec<(&'static str, ObjectId)>,
    tab: ViewTab,
    playing: bool,
    paused: bool,
    simulation: Option<hruit::engine::simulation::Simulation>,
    physics_tick: Instant,
    physics_error: Option<String>,
    console: std::collections::VecDeque<String>,
    console_open: bool,
    resources: resources::Browser,
    scene_hovered: bool,
    tool_offset: egui::Vec2,
    impulse: Vec3,
    show_grid: bool,
    started: Instant,
    frames: u64,
    last_fps: Instant,
    fps: f32,
    gizmo: GizmoMode,
    split_views: bool,
    game_camera: Camera3d,
    drag_object: Option<ObjectId>,
    drag_offset: Vec3,
    drag_plane_y: f32,
    drag_start_position: Vec3,
    drag_start_rotation: Quat,
    drag_start_scale: Vec3,
    drag_axis: u8,
    axis_drag: Option<(hruit::editor::interaction::AxisDrag, ObjectId, Vec3)>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewTab {
    Scene,
    Game,
}
impl Default for EditorClient {
    fn default() -> Self {
        let mut editor = EditorSession::new();
        let scene = editor.scenes.create("SampleScene");
        let camera = editor.scenes.get_mut(scene).unwrap().spawn("Main Camera");
        editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(camera)
            .unwrap()
            .add_component(CameraComponent::default());
        editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(camera)
            .unwrap()
            .set_position(Vec3::new(0.0, 3.0, 7.0));
        editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(camera)
            .unwrap()
            .set_rotation(Quat::from_axis_angle(Vec3::new(1., 0., 0.), -0.34));
        let light = editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .spawn("Directional Light");
        editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(light)
            .unwrap()
            .add_component(LightComponent::default());
        editor.select(scene, camera);
        Self {
            build_panel: Default::default(),
            renderer: None,
            sky: Default::default(),
            editor,
            scene,
            camera_object: camera,
            light_object: light,
            objects: vec![("Main Camera", camera), ("Directional Light", light)],
            tab: ViewTab::Scene,
            playing: false,
            paused: false,
            simulation: None,
            physics_tick: Instant::now(),
            physics_error: None,
            console: Default::default(),
            console_open: false,
            resources: Default::default(),
            scene_hovered: false,
            tool_offset: egui::vec2(12., 12.),
            impulse: Vec3::new(0., 3., 0.),
            show_grid: true,
            started: Instant::now(),
            frames: 0,
            last_fps: Instant::now(),
            fps: 60.0,
            gizmo: GizmoMode::Translate,
            split_views: true,
            game_camera: Camera3d {
                position: Vec3::new(0.0, 3.0, 7.0),
                target: Vec3::new(0.0, 0.5, 0.0),
                ..Default::default()
            },
            drag_object: None,
            drag_offset: Vec3::ZERO,
            drag_plane_y: 0.0,
            drag_start_position: Vec3::ZERO,
            drag_start_rotation: Quat::default(),
            drag_start_scale: Vec3::new(1.0, 1.0, 1.0),
            drag_axis: 0,
            axis_drag: None,
        }
    }
}
impl EditorClient {
    fn update_physics(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.physics_tick).as_secs_f32();
        self.physics_tick = now;
        if self.playing && self.simulation.is_none() {
            let meshes = std::collections::HashMap::from([(0, gpu::cube())]);
            match hruit::engine::simulation::Simulation::from_scene(
                self.editor.scenes.get(self.scene).unwrap(),
                &meshes,
            ) {
                Ok(sim) => {
                    self.simulation = Some(sim);
                    self.paused = false;
                    self.physics_error = None;
                }
                Err(error) => {
                    self.playing = false;
                    self.physics_error = Some(error);
                }
            }
        }
        if !self.playing {
            if let Some(sim) = self.simulation.take() {
                sim.restore(self.editor.scenes.get_mut(self.scene).unwrap());
            }
            self.paused = false;
        } else if !self.paused {
            if let Some(sim) = &mut self.simulation {
                if let Err(error) = sim.step(self.editor.scenes.get_mut(self.scene).unwrap(), delta)
                {
                    self.paused = true;
                    self.physics_error = Some(error);
                } else {
                    let scene = self.editor.scenes.get(self.scene).unwrap();
                    for event in sim.events() {
                        let name = |id| scene.get(id).map(|o| o.name()).unwrap_or("Deleted");
                        self.console.push_back(format!(
                            "{} {}: {} / {}",
                            if event.is_trigger {
                                "Trigger"
                            } else {
                                "Collision"
                            },
                            if event.started { "Enter" } else { "Exit" },
                            name(event.a),
                            name(event.b)
                        ));
                        if self.console.len() > 500 {
                            self.console.pop_front();
                        }
                    }
                }
            }
        }
    }
    fn create_cube(&mut self) {
        let scene = self.editor.scenes.get_mut(self.scene).unwrap();
        let id = scene.spawn("Cube");
        let object = scene.get_mut(id).unwrap();
        object.set_position(Vec3::new(0., 0.5, 0.));
        object.add_component(MeshRendererComponent::default());
        self.objects.push(("Cube", id));
        self.editor.select(self.scene, id);
    }
    fn scene_light(&self) -> gpu::SceneLight {
        let mut light = gpu::SceneLight {
            lighting: hruit::three::lighting::Lighting {
                intensity: 0.,
                exposure: self.sky.exposure,
                ..Default::default()
            },
            shadows: false,
            bias: 0.0002,
            slope_bias: 0.001,
        };
        if let Some(scene) = self.editor.scenes.get(self.scene) {
            if let Some(object) = scene
                .get(self.light_object)
                .filter(|object| object.active())
            {
                if let Some(component) = object.get_component::<LightComponent>().filter(|light| {
                    light.enabled && light.kind == hruit::engine::LightType::Directional
                }) {
                    let direction = scene
                        .world_transform(object.id())
                        .map(|world| world.rotation.rotate_vec3(component.direction))
                        .unwrap_or(component.direction)
                        .normalized();
                    if direction != Vec3::ZERO {
                        light.lighting.direction =
                            hruit::three::Vec3::new(direction.x, direction.y, direction.z);
                        light.lighting.color = hruit::three::Vec3::new(
                            component.color.r,
                            component.color.g,
                            component.color.b,
                        );
                        light.lighting.intensity = component.intensity;
                        light.shadows = component.shadows;
                        light.bias = component.shadow_bias;
                        light.slope_bias = component.shadow_slope_bias;
                    }
                }
            }
        }
        light
    }
    fn runtime_game_camera(&self) -> Camera3d {
        let mut camera = self.game_camera;
        if let Some(transform) = self
            .editor
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.world_transform(self.camera_object))
        {
            camera.position = transform.position;
            let forward = transform.rotation.rotate_vec3(Vec3::new(0.0, 0.0, -1.0));
            camera.target = transform.position.add(forward);
        }
        if let Some(component) = self
            .editor
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.get(self.camera_object))
            .and_then(|object| object.get_component::<CameraComponent>())
        {
            camera.fov_degrees = component.field_of_view;
            camera.near = component.near_clip;
            camera.far = component.far_clip;
        }
        camera
    }
}
impl eframe::App for EditorClient {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        apply_editor_theme(ctx);
        self.frames += 1;
        if self.last_fps.elapsed() >= Duration::from_secs(1) {
            self.fps = self.frames as f32 / self.last_fps.elapsed().as_secs_f32();
            self.frames = 0;
            self.last_fps = Instant::now();
        }
        if self.scene_hovered && !ctx.wants_keyboard_input() && !self.playing {
            ctx.input(|input| {
                if input.key_pressed(egui::Key::W) {
                    self.gizmo = GizmoMode::Translate;
                } else if input.key_pressed(egui::Key::E) {
                    self.gizmo = GizmoMode::Rotate;
                } else if input.key_pressed(egui::Key::R) {
                    self.gizmo = GizmoMode::Scale;
                }
            });
        }
        self.scene_hovered = false;
        ctx.request_repaint_after(Duration::from_millis(16));
        draw_toolbar(ctx, self);
        self.update_physics();
        draw_hierarchy(ctx, self);
        draw_inspector(ctx, self);
        draw_project(ctx, self);
        egui::CentralPanel::default().show(ctx, |ui| {
            draw_viewport(ui, self);
        });
        self.draw_build_panel(ctx);
    }
}
fn apply_editor_theme(ctx: &egui::Context) {
    hruit::gui::theme::apply_flat(ctx);
}
fn draw_toolbar(ctx: &egui::Context, client: &mut EditorClient) {
    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            let (logo, _) = ui.allocate_exact_size(egui::vec2(22., 22.), egui::Sense::hover());
            ui.painter().text(
                logo.center(),
                egui::Align2::CENTER_CENTER,
                "H",
                egui::FontId::proportional(16.0),
                egui::Color32::from_rgb(143, 211, 187),
            );
            ui.label(
                egui::RichText::new("HRUIT")
                    .strong()
                    .color(egui::Color32::from_rgb(229, 233, 237)),
            );
            ui.label(
                egui::RichText::new("ENGINE")
                    .small()
                    .color(egui::Color32::from_rgb(121, 133, 142)),
            );
            ui.separator();
            ui.menu_button("File", |ui| {
                if ui.button("Build Application...").clicked() {
                    client.build_panel.open = true;
                    ui.close_menu();
                }
                if icons::button(ui, Icon::Folder, "Open source folder", false).clicked() {
                    client.resources.open_source();
                    client.console_open = false;
                    ui.close_menu();
                }
                if icons::button(ui, Icon::Folder, "Open assets folder", false).clicked() {
                    client.resources.open_assets();
                    client.console_open = false;
                    ui.close_menu();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui
                    .add_enabled(
                        !client.playing && client.editor.can_undo(),
                        egui::Button::new("Undo"),
                    )
                    .clicked()
                {
                    client.editor.undo();
                    ui.close_menu();
                }
                if ui
                    .add_enabled(
                        !client.playing && client.editor.can_redo(),
                        egui::Button::new("Redo"),
                    )
                    .clicked()
                {
                    client.editor.redo();
                    ui.close_menu();
                }
            });
            ui.menu_button("Assets", |ui| {
                if ui.button("Browse project resources").clicked() {
                    client.console_open = false;
                    ui.close_menu();
                }
                if ui.button("Open assets in Explorer").clicked() {
                    client.resources.open_assets();
                    client.console_open = false;
                    ui.close_menu();
                }
            });
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.separator();
            ui.checkbox(&mut client.split_views, "2 Views");
            ui.separator();
            if icons::button(
                ui,
                if client.playing {
                    Icon::Stop
                } else {
                    Icon::Play
                },
                if client.playing { "Stop" } else { "Play" },
                client.playing,
            )
            .clicked()
            {
                client.playing = !client.playing;
            }
            ui.add_enabled_ui(client.playing, |ui| {
                if icons::button(
                    ui,
                    if client.paused {
                        Icon::Play
                    } else {
                        Icon::Pause
                    },
                    if client.paused { "Resume" } else { "Pause" },
                    client.paused,
                )
                .clicked()
                {
                    client.paused = !client.paused;
                }
            });
            if let Some(error) = &client.physics_error {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            }
            ui.separator();
            ui.label(format!("FPS {:.0}", client.fps));
            ui.label(format!(
                "Runtime {:.1}s",
                client.started.elapsed().as_secs_f32()
            ));
            if let Some(renderer) = &client.renderer {
                ui.small(renderer.status());
            }
        });
    });
}
fn draw_scene_tools(ui: &mut egui::Ui, client: &mut EditorClient) {
    ui.horizontal_wrapped(|ui| {
        if client.playing {
            ui.label("Impulse (N s)");
            for value in [
                &mut client.impulse.x,
                &mut client.impulse.y,
                &mut client.impulse.z,
            ] {
                ui.add(egui::DragValue::new(value).speed(0.1));
            }
            if ui
                .add_enabled_ui(client.simulation.is_some(), |ui| {
                    icons::compact(ui, Icon::Impulse, "Apply impulse (N s)", false)
                })
                .inner
                .clicked()
            {
                if let Some(id) = client.editor.selection.selected {
                    if let Some(sim) = &mut client.simulation {
                        client.physics_error = sim.apply_impulse(id, client.impulse).err();
                    }
                }
            }
        }
    });
    ui.scope(|ui| {
        ui.horizontal_wrapped(|ui| {
            for (mode, icon, _label, hint) in [
                (
                    GizmoMode::Translate,
                    Icon::Move,
                    "Move",
                    "W - Move; Ctrl snaps to 0.5 m",
                ),
                (
                    GizmoMode::Rotate,
                    Icon::Rotate,
                    "Rotate",
                    "E - Rotate selected object",
                ),
                (
                    GizmoMode::Scale,
                    Icon::Scale,
                    "Scale",
                    "R - Scale selected object",
                ),
            ] {
                ui.add_enabled_ui(!client.playing, |ui| {
                    if icons::compact(ui, icon, hint, client.gizmo == mode)
                        .on_hover_text(hint)
                        .clicked()
                    {
                        client.gizmo = mode;
                    }
                });
            }
            ui.separator();
            if client.playing {
                ui.disable();
            }
            if icons::compact(ui, Icon::Object, "Create empty object", false).clicked() {
                let id = client
                    .editor
                    .scenes
                    .get_mut(client.scene)
                    .unwrap()
                    .spawn("GameObject");
                client.objects.push(("GameObject", id));
                client.editor.select(client.scene, id);
            }

            if icons::compact(ui, Icon::Cube, "Create cube", false).clicked() {
                client.create_cube();
            }
            if icons::compact(ui, Icon::Camera, "Create camera", false).clicked() {
                let id = client
                    .editor
                    .scenes
                    .get_mut(client.scene)
                    .unwrap()
                    .spawn("Camera");
                let object = client
                    .editor
                    .scenes
                    .get_mut(client.scene)
                    .unwrap()
                    .get_mut(id)
                    .unwrap();
                object.add_component(CameraComponent::default());
                object.set_position(Vec3::new(0., 3., 7.));
                object.set_rotation(Quat::from_axis_angle(Vec3::new(1., 0., 0.), -0.34));
                client.camera_object = id;
                client.objects.push(("Camera", id));
                client.editor.select(client.scene, id);
            }
            if icons::compact(ui, Icon::Light, "Create light", false).clicked() {
                let id = client
                    .editor
                    .scenes
                    .get_mut(client.scene)
                    .unwrap()
                    .spawn("Light");
                client
                    .editor
                    .scenes
                    .get_mut(client.scene)
                    .unwrap()
                    .get_mut(id)
                    .unwrap()
                    .add_component(LightComponent::default());
                client.light_object = id;
                client.objects.push(("Light", id));
                client.editor.select(client.scene, id);
            }
            ui.add_enabled_ui(client.editor.selection.selected.is_some(), |ui| {
                if icons::compact(ui, Icon::Delete, "Delete selected object", false).clicked() {
                    if let Some(id) = client.editor.selection.selected.take() {
                        client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .destroy(id);
                        client.objects.retain(|(_, object)| *object != id);
                    }
                }
            });
        });
    });
}
fn draw_hierarchy(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::left("hierarchy")
        .default_width(230.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Hierarchy");
            ui.label("SampleScene");
            ui.separator();
            for &(name, id) in &client.objects {
                let selected = client.editor.selection.selected == Some(id);
                let object = client
                    .editor
                    .scenes
                    .get(client.scene)
                    .and_then(|scene| scene.get(id));
                let icon = if object.is_some_and(|o| o.has_component::<CameraComponent>()) {
                    Icon::Camera
                } else if object.is_some_and(|o| o.has_component::<LightComponent>()) {
                    Icon::Light
                } else if object.is_some_and(|o| o.has_component::<MeshRendererComponent>()) {
                    Icon::Cube
                } else {
                    Icon::Object
                };
                if icons::button(ui, icon, name, selected).clicked() {
                    client.editor.select(client.scene, id);
                }
            }
        });
}
fn draw_inspector(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::right("inspector")
        .default_width(300.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Inspector");
            egui::ScrollArea::vertical()
                .id_salt("inspector_scroll")
                .show(ui, |ui| {
                    if client.playing {
                        ui.label("Play Mode - read only");
                        ui.disable();
                    }
                    let Some(id) = client.editor.selection.selected else {
                        ui.label("No selection");
                        return;
                    };
                    let Some((name, active, position, component_count)) = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.get(id))
                        .map(|object| {
                            (
                                object.name().to_owned(),
                                object.active(),
                                object.transform().translation,
                                object.component_count(),
                            )
                        })
                    else {
                        ui.label("Object was removed");
                        return;
                    };
                    ui.horizontal(|ui| {
                        ui.label(format!("GameObject: {name}"));
                        let mut enabled = active;
                        if ui.checkbox(&mut enabled, "Active").changed() {
                            if let Some(object) = client
                                .editor
                                .scenes
                                .get_mut(client.scene)
                                .and_then(|scene| scene.get_mut(id))
                            {
                                object.set_active(enabled);
                            }
                        }
                    });
                    ui.small(format!("{component_count} components"));
                    ui.separator();
                    component_section(ui, "Transform", |ui| {
                        if let Some(pose) = client
                            .editor
                            .scenes
                            .get(client.scene)
                            .and_then(|s| s.get(id))
                            .map(|o| o.transform())
                        {
                            let mut p = [position.x, position.y, position.z];
                            let q = hruit::three::Quat::from_xyzw(
                                pose.rotation.x,
                                pose.rotation.y,
                                pose.rotation.z,
                                pose.rotation.w,
                            );
                            let (x, y, z) = q.to_euler(hruit::three::EulerRot::XYZ);
                            let mut r = [x.to_degrees(), y.to_degrees(), z.to_degrees()];
                            let mut scale = [pose.scale.x, pose.scale.y, pose.scale.z];
                            egui::Grid::new("transform_fields")
                                .num_columns(2)
                                .spacing([8., 6.])
                                .show(ui, |ui| {
                                    ui.label("Position");
                                    let moved = vector_fields(ui, &mut p, false);
                                    ui.end_row();
                                    ui.label("Rotation");
                                    let rotated = vector_fields(ui, &mut r, false);
                                    ui.end_row();
                                    ui.label("Scale");
                                    let scaled = vector_fields(ui, &mut scale, true);
                                    ui.end_row();
                                    if moved {
                                        client.editor.move_selected(Vec3::new(p[0], p[1], p[2]));
                                    }
                                    if rotated {
                                        let q = hruit::three::Quat::from_euler(
                                            hruit::three::EulerRot::XYZ,
                                            r[0].to_radians(),
                                            r[1].to_radians(),
                                            r[2].to_radians(),
                                        );
                                        client.editor.rotate_selected(Quat {
                                            x: q.x,
                                            y: q.y,
                                            z: q.z,
                                            w: q.w,
                                        });
                                    }
                                    if scaled {
                                        client.editor.scale_selected(Vec3::new(
                                            scale[0], scale[1], scale[2],
                                        ));
                                    }
                                });
                        }
                    });
                    if let Some(object) = client
                        .editor
                        .scenes
                        .get_mut(client.scene)
                        .and_then(|scene| scene.get_mut(id))
                    {
                        if let Some(renderer) = object.get_component_mut::<MeshRendererComponent>()
                        {
                            component_section(ui, "Mesh Renderer", |ui| {
                                egui::Grid::new("mesh_renderer_fields").num_columns(2).show(
                                    ui,
                                    |ui| {
                                        ui.label("Enabled");
                                        ui.checkbox(&mut renderer.enabled, "");
                                        ui.end_row();
                                        ui.label("Material");
                                        ui.label(format!("{}", renderer.material.0));
                                        ui.end_row();
                                        ui.label("Texture");
                                        ui.label(format!("{:?}", renderer.texture));
                                        ui.end_row();
                                    },
                                );
                            });
                        }
                        if let Some(camera) = object.get_component_mut::<CameraComponent>() {
                            component_section(ui, "Camera", |ui| {
                                ui.checkbox(&mut camera.enabled, "Enabled");
                                ui.checkbox(&mut camera.show_frustum, "Show frustum");
                                ui.add(
                                    egui::Slider::new(&mut camera.field_of_view, 1.0..=170.0)
                                        .text("FOV"),
                                );
                                ui.add(
                                    egui::DragValue::new(&mut camera.near_clip)
                                        .range(0.001..=100.0)
                                        .prefix("Near "),
                                );
                                ui.add(
                                    egui::DragValue::new(&mut camera.far_clip)
                                        .range(camera.near_clip + 0.001..=100000.)
                                        .prefix("Far "),
                                );
                            });
                        }
                        if let Some(body) =
                            object.get_component_mut::<hruit::engine::RigidbodyComponent>()
                        {
                            component_section(ui, "Rigidbody", |ui| {
                                ui.add(
                                    egui::DragValue::new(&mut body.mass)
                                        .range(0.001..=100000.)
                                        .prefix("Mass (kg) "),
                                );
                                ui.checkbox(&mut body.use_gravity, "Use gravity");
                                ui.add(
                                    egui::Slider::new(&mut body.friction, 0.0..=2.0)
                                        .text("Friction"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut body.restitution, 0.0..=1.0)
                                        .text("Restitution"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut body.linear_damping, 0.0..=2.0)
                                        .text("Linear damping"),
                                );
                                ui.checkbox(&mut body.ccd, "Continuous collision detection");
                                ui.add(
                                    egui::Slider::new(&mut body.angular_damping, 0.0..=2.0)
                                        .text("Angular damping"),
                                );
                                ui.horizontal(|ui| {
                                    for (kind, label) in [
                                        (hruit::physics::BodyType::Dynamic, "Dynamic"),
                                        (hruit::physics::BodyType::Static, "Static"),
                                        (hruit::physics::BodyType::Kinematic, "Kinematic"),
                                    ] {
                                        ui.selectable_value(&mut body.body_type, kind, label);
                                    }
                                });
                            });
                        }
                        if let Some(collider) =
                            object.get_component_mut::<hruit::engine::BoxColliderComponent>()
                        {
                            component_section(ui, "Box Collider", |ui| {
                                ui.checkbox(&mut collider.enabled, "Enabled");
                                ui.checkbox(&mut collider.is_trigger, "Trigger");
                                ui.horizontal(|ui| {
                                    ui.label("Layer bits");
                                    ui.add(egui::DragValue::new(&mut collider.collision_layer));
                                    ui.label("Mask bits");
                                    ui.add(egui::DragValue::new(&mut collider.collision_mask));
                                });
                                ui.horizontal(|ui| {
                                    for axis in 0..3 {
                                        ui.add(
                                            egui::DragValue::new(&mut collider.size[axis])
                                                .range(0.001..=100000.)
                                                .speed(0.01),
                                        );
                                    }
                                });
                            });
                        }
                        if let Some(collider) =
                            object.get_component_mut::<hruit::engine::ObjectColliderComponent>()
                        {
                            component_section(ui, "Object Collider", |ui| {
                                ui.checkbox(&mut collider.bounds.enabled, "Enabled");
                                ui.checkbox(&mut collider.bounds.is_trigger, "Trigger");
                                ui.horizontal(|ui| {
                                    ui.label("Layer bits");
                                    ui.add(egui::DragValue::new(
                                        &mut collider.bounds.collision_layer,
                                    ));
                                    ui.label("Mask bits");
                                    ui.add(egui::DragValue::new(
                                        &mut collider.bounds.collision_mask,
                                    ));
                                });
                                ui.checkbox(
                                    &mut collider.convex,
                                    "Convex (required for moving bodies)",
                                );
                                ui.label(format!("Mesh resource {}", collider.mesh));
                            });
                        }
                    }
                    if let Some(mut light) = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.get(id))
                        .and_then(|object| object.get_component::<LightComponent>())
                        .copied()
                    {
                        component_section(ui, "Light / Directional", |ui| {
                            ui.checkbox(&mut light.enabled, "Enabled");
                            let mut color = [light.color.r, light.color.g, light.color.b];
                            ui.horizontal(|ui| {
                                ui.label("Color");
                                ui.color_edit_button_rgb(&mut color);
                            });
                            light.color = hruit::graphics::Color::rgb(color[0], color[1], color[2]);
                            ui.add(
                                egui::Slider::new(&mut light.intensity, 0.0..=8.0)
                                    .text("Intensity"),
                            );
                            ui.label("Local direction toward sun");
                            ui.horizontal(|ui| {
                                for (label, value) in [
                                    ("X", &mut light.direction.x),
                                    ("Y", &mut light.direction.y),
                                    ("Z", &mut light.direction.z),
                                ] {
                                    ui.add(
                                        egui::DragValue::new(value)
                                            .prefix(label)
                                            .speed(0.02)
                                            .range(-1.0..=1.0),
                                    );
                                }
                            });
                            ui.checkbox(&mut light.shadows, "Soft shadows (2048)");
                            ui.add(
                                egui::Slider::new(&mut light.shadow_bias, 0.0..=0.003)
                                    .text("Depth bias"),
                            );
                            ui.add(
                                egui::Slider::new(&mut light.shadow_slope_bias, 0.0..=0.005)
                                    .text("Slope bias"),
                            );
                            if client.light_object == id {
                                ui.colored_label(
                                    egui::Color32::from_rgb(143, 211, 187),
                                    "Primary sun",
                                );
                            } else if ui.button("Use as primary sun").clicked() {
                                client.light_object = id;
                            }
                        });
                        if let Some(component) = client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .and_then(|scene| scene.get_mut(id))
                            .and_then(|object| object.get_component_mut::<LightComponent>())
                        {
                            *component = light;
                        }
                    }
                    ui.vertical(|ui| {
                        ui.menu_button("+ Add Component", |ui| {
                    if ui.button("Box Collider").clicked() {
                        let object = client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .get_mut(id)
                            .unwrap();
                        if !object.has_component::<hruit::engine::BoxColliderComponent>() {
                            object.add_component(hruit::engine::BoxColliderComponent::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Object Collider").clicked() {
                        let object = client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .get_mut(id)
                            .unwrap();
                        if !object.has_component::<hruit::engine::ObjectColliderComponent>() {
                            object.add_component(hruit::engine::ObjectColliderComponent {
                                mesh: 0,
                                bounds: Default::default(),
                                convex: false,
                            });
                        }
                        ui.close_menu();
                    }
                    if ui.button("Rigidbody").clicked() {
                        let object = client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .get_mut(id)
                            .unwrap();
                        if !object.has_component::<hruit::engine::RigidbodyComponent>() {
                            object.add_component(hruit::engine::RigidbodyComponent::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Camera").clicked() {
                        let object = client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .get_mut(id)
                            .unwrap();
                        if !object.has_component::<CameraComponent>() {
                            object.add_component(CameraComponent::default());
                        }
                        ui.close_menu();
                    }
                    let has_light = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.get(id))
                        .is_some_and(|object| object.has_component::<LightComponent>());
                    if ui
                        .add_enabled(!has_light, egui::Button::new("Directional Light"))
                        .clicked()
                    {
                        client
                            .editor
                            .scenes
                            .get_mut(client.scene)
                            .unwrap()
                            .get_mut(id)
                            .unwrap()
                            .add_component(LightComponent::default());
                        client.light_object = id;
                        ui.close_menu();
                    }
                });
                    });
                });
        });
}
fn draw_project(ctx: &egui::Context, client: &mut EditorClient) {
    egui::TopBottomPanel::bottom("project")
        .resizable(true)
        .default_height(230.)
        .height_range(160.0..=500.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut client.console_open, false, "Project");
                ui.selectable_value(&mut client.console_open, true, "Console");
                if client.console_open && ui.button("Clear").clicked() {
                    client.console.clear();
                }
            });
            ui.separator();
            if client.console_open {
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for message in &client.console {
                            ui.monospace(message);
                        }
                    });
            } else {
                client.resources.ui(ui);
            }
        });
}
fn draw_viewport(ui: &mut egui::Ui, client: &mut EditorClient) {
    if client.split_views {
        egui::SidePanel::left("scene_view_split")
            .resizable(true)
            .default_width(ui.available_width() * 0.5)
            .width_range(180.0..=1800.0)
            .show_inside(ui, |ui| {
                draw_viewport_panel(ui, client, ViewTab::Scene);
            });
        egui::CentralPanel::default().show_inside(ui, |ui| {
            draw_viewport_panel(ui, client, ViewTab::Game);
        });
    } else {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut client.tab, ViewTab::Scene, "Scene");
            ui.selectable_value(&mut client.tab, ViewTab::Game, "Game");
        });
        draw_viewport_panel(ui, client, client.tab);
    }
}
fn draw_viewport_panel(ui: &mut egui::Ui, client: &mut EditorClient, panel_tab: ViewTab) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(if panel_tab == ViewTab::Scene {
            "Scene"
        } else {
            "Game"
        });
        ui.separator();
        if panel_tab == ViewTab::Scene {
            ui.checkbox(&mut client.show_grid, "Grid");
            ui.label("Scene Camera");
            ui.menu_button("Sky", |ui| {
                ui.add(egui::Slider::new(&mut client.sky.exposure, 0.2..=3.0).text("Exposure"));
                ui.add(
                    egui::Slider::new(&mut client.sky.sun_intensity, 0.0..=8.0).text("Sun glow"),
                );
                if ui.button("Reset daylight").clicked() {
                    client.sky = Default::default();
                }
            });
            if icons::button(ui, Icon::Focus, "Focus", false).clicked() {
                if let Some(id) = client.editor.selection.selected {
                    if let Some(position) = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.world_transform(id))
                        .map(|transform| transform.position)
                    {
                        client.editor.camera.target = position;
                    }
                }
            }
        } else {
            ui.label("Game Camera");
            ui.label("Display 1");
            ui.label("Fit to view");
        }
    });
    let (rect, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let overlay_hit = if panel_tab == ViewTab::Scene {
        let mut offset = client.tool_offset;
        let overlay = hruit::gui::overlay::floating_tools(
            ui.ctx(),
            "scene_tools_overlay",
            rect,
            &mut offset,
            260.,
            |ui| {
                draw_scene_tools(ui, client);
            },
        );
        client.tool_offset = offset;
        ui.input(|input| {
            input
                .pointer
                .hover_pos()
                .is_some_and(|p| overlay.response.rect.contains(p))
        })
    } else {
        false
    };
    if panel_tab == ViewTab::Scene {
        client.scene_hovered = response.hovered() && !overlay_hit;
    }
    if response.clicked() && panel_tab == ViewTab::Scene && !overlay_hit {
        if let Some(pointer) = response.interact_pointer_pos() {
            let mut camera = client.editor.camera.camera();
            camera.viewport.width = rect.width().max(1.0) as u32;
            camera.viewport.height = rect.height().max(1.0) as u32;
            let ray = camera.screen_ray(pointer.x - rect.left(), pointer.y - rect.top());
            let mut nearest = None;
            let mut nearest_distance = f32::INFINITY;
            if let Some(ray) = ray {
                for &(_, id) in &client.objects {
                    let Some(object) = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.get(id))
                    else {
                        continue;
                    };
                    if !object.active()
                        || !object
                            .get_component::<MeshRendererComponent>()
                            .is_some_and(|mesh| mesh.enabled)
                    {
                        continue;
                    }
                    let matrix = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.world_matrix(id));
                    let Some(bounds) = matrix.and_then(cube_bounds) else {
                        continue;
                    };
                    if let Some(distance) = ray.intersect_bounds(bounds) {
                        if distance < nearest_distance {
                            nearest = Some(id);
                            nearest_distance = distance;
                        }
                    }
                }
            }
            if let Some(id) = nearest {
                client.editor.select(client.scene, id);
            } else {
                client.editor.selection.clear();
            }
        }
    }
    if response.drag_started_by(egui::PointerButton::Primary)
        && panel_tab == ViewTab::Scene
        && client.gizmo == GizmoMode::Translate
        && !client.playing
        && !overlay_hit
    {
        if let Some(pointer) = response.interact_pointer_pos() {
            if let Some(id) = client.editor.selection.selected {
                if let Some(scene) = client.editor.scenes.get(client.scene) {
                    if let (Some(world), Some(object)) = (scene.world_transform(id), scene.get(id))
                    {
                        let mut camera = client.editor.camera.camera();
                        camera.viewport = hruit::renderer::Viewport::new(
                            rect.width().max(1.0) as u32,
                            rect.height().max(1.0) as u32,
                        );
                        let pixel = hruit::graphics::Vec2::new(
                            pointer.x - rect.left(),
                            pointer.y - rect.top(),
                        );
                        if let (Some(axis), Some(ray)) = (
                            hruit::editor::interaction::pick_axis(
                                camera,
                                world.position,
                                1.0,
                                pixel,
                            ),
                            camera.screen_ray(pixel.x, pixel.y),
                        ) {
                            if let Some(drag) = hruit::editor::interaction::AxisDrag::begin(
                                camera,
                                ray,
                                world.position,
                                axis,
                            ) {
                                client.axis_drag = Some((drag, id, object.transform().translation));
                            }
                        }
                    }
                }
            }
        }
    }
    if response.dragged_by(egui::PointerButton::Primary) && panel_tab == ViewTab::Scene {
        if let (Some((drag, id, _)), Some(pointer)) =
            (client.axis_drag, response.interact_pointer_pos())
        {
            if let Some(ray) = editor_screen_ray(client, rect, pointer) {
                let snap = if ui.input(|input| input.modifiers.ctrl) {
                    0.5
                } else {
                    0.0
                };
                if let Some(mut position) = drag.update(ray, snap) {
                    if let Some(scene) = client.editor.scenes.get(client.scene) {
                        if let Some(parent) = scene.get(id).and_then(|object| object.parent()) {
                            if let Some(world) = scene.world_matrix(parent) {
                                let converted = world.inverse().transform_point3(
                                    hruit::three::Vec3::new(position.x, position.y, position.z),
                                );
                                position = Vec3::new(converted.x, converted.y, converted.z);
                            }
                        }
                    }
                    if let Some(object) = client
                        .editor
                        .scenes
                        .get_mut(client.scene)
                        .and_then(|scene| scene.get_mut(id))
                    {
                        object.set_position(position);
                    }
                }
            }
        }
    }
    if response.drag_stopped() && panel_tab == ViewTab::Scene {
        if let Some((_, id, before)) = client.axis_drag.take() {
            if let Some(object) = client
                .editor
                .scenes
                .get_mut(client.scene)
                .and_then(|scene| scene.get_mut(id))
            {
                let after = object.transform().translation;
                object.set_position(before);
                client.editor.select(client.scene, id);
                client.editor.move_selected(after);
            }
        }
    }
    if response.drag_started_by(egui::PointerButton::Primary)
        && panel_tab == ViewTab::Scene
        && client.gizmo != GizmoMode::Translate
        && !client.playing
        && !overlay_hit
    {
        if let (Some(id), Some(pointer)) = (
            client.editor.selection.selected,
            response.interact_pointer_pos(),
        ) {
            if let Some(ray) = editor_screen_ray(client, rect, pointer) {
                if let Some(transform) = client
                    .editor
                    .scenes
                    .get(client.scene)
                    .and_then(|scene| scene.get(id))
                    .map(|object| object.transform())
                {
                    let world_position = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.world_transform(id))
                        .map(|world| world.position)
                        .unwrap_or(transform.translation);
                    if ray
                        .intersect_bounds(
                            client
                                .editor
                                .scenes
                                .get(client.scene)
                                .and_then(|scene| scene.world_matrix(id))
                                .and_then(cube_bounds)
                                .unwrap_or(Bounds {
                                    center: world_position,
                                    extents: Vec3::new(0.5, 0.5, 0.5),
                                }),
                        )
                        .is_some()
                    {
                        client.drag_start_position = transform.translation;
                        client.drag_start_rotation = transform.rotation;
                        client.drag_start_scale = transform.scale;
                        let marker =
                            project_point(client.editor.camera.camera(), rect, world_position)
                                .unwrap_or(rect.center());
                        let pointer_delta = pointer - marker;
                        client.drag_axis = if pointer_delta.x.abs() >= pointer_delta.y.abs() {
                            1
                        } else if pointer_delta.y < 0.0 {
                            3
                        } else {
                            2
                        };
                        let plane = if client.drag_axis == 3 {
                            let forward = client
                                .editor
                                .camera
                                .camera()
                                .target
                                .sub(client.editor.camera.camera().position)
                                .normalized();
                            Plane {
                                normal: forward,
                                distance: -forward.dot(world_position),
                            }
                        } else {
                            Plane {
                                normal: Vec3::new(0.0, 1.0, 0.0),
                                distance: -world_position.y,
                            }
                        };
                        if let Some(distance) = ray.intersect_plane(plane) {
                            client.drag_object = Some(id);
                            client.drag_plane_y = transform.translation.y;
                            client.drag_offset = transform.translation.sub(ray.at(distance));
                        }
                    }
                }
            }
        }
    }
    if response.dragged_by(egui::PointerButton::Primary)
        && panel_tab == ViewTab::Scene
        && client.axis_drag.is_none()
    {
        if let Some(id) = client.drag_object {
            client.editor.select(client.scene, id);
            match client.gizmo {
                GizmoMode::Translate => {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        if let Some(ray) = editor_screen_ray(client, rect, pointer) {
                            let plane = if client.drag_axis == 3 {
                                let forward = client
                                    .editor
                                    .camera
                                    .camera()
                                    .target
                                    .sub(client.editor.camera.camera().position)
                                    .normalized();
                                Plane {
                                    normal: forward,
                                    distance: -forward.dot(client.drag_start_position),
                                }
                            } else {
                                Plane {
                                    normal: Vec3::new(0.0, 1.0, 0.0),
                                    distance: -client.drag_plane_y,
                                }
                            };
                            if let Some(distance) = ray.intersect_plane(plane) {
                                let point = ray.at(distance).add(client.drag_offset);
                                let mut position = client.drag_start_position;
                                if client.drag_axis == 1 {
                                    position.x = point.x;
                                } else if client.drag_axis == 2 {
                                    position.z = point.z;
                                } else {
                                    position.y = point.y;
                                }
                                client.editor.move_selected(position);
                            }
                        }
                    }
                }
                GizmoMode::Rotate => {
                    let angle = response.drag_delta().x * 0.01;
                    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), angle)
                        .mul(client.drag_start_rotation);
                    client.editor.rotate_selected(rotation);
                }
                GizmoMode::Scale => {
                    let factor = (1.0 + response.drag_delta().y * -0.01).clamp(0.1, 10.0);
                    let scale = client.drag_start_scale.scaled(factor);
                    client.editor.scale_selected(scale);
                }
            }
        }
    }
    if panel_tab == ViewTab::Scene && !overlay_hit {
        let delta = ui.input(|input| input.pointer.delta());
        if response.dragged_by(egui::PointerButton::Secondary) {
            client.editor.camera.orbit(-delta.x * 0.01, -delta.y * 0.01);
        } else if response.dragged_by(egui::PointerButton::Middle) {
            let camera = &mut client.editor.camera;
            let scale = camera.distance * 0.002;
            let (s, c) = camera.yaw.sin_cos();
            camera.target.x -= delta.x * c * scale;
            camera.target.z += delta.x * s * scale;
            camera.target.y += delta.y * scale;
        }
    }
    if response.drag_stopped() {
        client.drag_object = None;
    }
    let scroll = ui.input(|input| input.raw_scroll_delta.y);
    if scroll != 0.0 && panel_tab == ViewTab::Scene && response.hovered() && !overlay_hit {
        client.editor.camera.zoom(scroll.signum());
    }
    let painter = ui.painter();
    let view_camera = if panel_tab == ViewTab::Scene {
        client.editor.camera.camera()
    } else {
        client.runtime_game_camera()
    };
    if panel_tab == ViewTab::Game
        && !client
            .editor
            .scenes
            .get(client.scene)
            .and_then(|scene| scene.get(client.camera_object))
            .is_some_and(|object| {
                object.active()
                    && object
                        .get_component::<CameraComponent>()
                        .is_some_and(|camera| camera.enabled)
            })
    {
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(20, 25, 30));
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "No active Camera",
            egui::FontId::proportional(16.),
            egui::Color32::WHITE,
        );
        return;
    }
    if let Some(renderer) = &client.renderer {
        let mut instances = Vec::new();
        if let Some(scene) = client.editor.scenes.get(client.scene) {
            for object in scene.objects() {
                if !object.active()
                    || !object
                        .get_component::<MeshRendererComponent>()
                        .is_some_and(|component| component.enabled)
                {
                    continue;
                }
                if let Some(world) = scene.world_matrix(object.id()) {
                    instances.push(hruit::three::Instance {
                        mesh: 0,
                        material: 0,
                        world,
                    });
                }
            }
        }
        let light = client.scene_light();
        let mut sky = client.sky;
        sky.sun_direction = light.lighting.direction;
        if light.lighting.intensity == 0.0 {
            sky.sun_intensity = 0.;
        }
        renderer.submit(
            painter,
            rect,
            view_camera,
            instances,
            sky,
            light,
            client.show_grid && panel_tab == ViewTab::Scene,
        );
    }
    if client.editor.selection.selected.is_some() && panel_tab == ViewTab::Scene {
        draw_component_gizmos(painter, rect, client);
        draw_gizmo(painter, rect, client);
    }
    ui.allocate_space(egui::vec2(0.0, 0.0));
}
fn draw_component_gizmos(painter: &egui::Painter, rect: egui::Rect, client: &EditorClient) {
    let Some(scene) = client.editor.scenes.get(client.scene) else {
        return;
    };
    let Some(id) = client.editor.selection.selected else {
        return;
    };
    let Some(object) = scene.get(id) else {
        return;
    };
    let Some(world) = scene.world_matrix(id) else {
        return;
    };
    let mut outlines = Vec::new();
    let collider = object
        .get_component::<hruit::engine::BoxColliderComponent>()
        .copied()
        .or_else(|| {
            object
                .get_component::<hruit::engine::ObjectColliderComponent>()
                .map(|c| c.bounds)
        });
    if let Some(collider) = collider.filter(|c| c.enabled) {
        let min = collider.center - collider.size * 0.5;
        let max = collider.center + collider.size * 0.5;
        outlines.push((
            [
                [min.x, min.y, min.z],
                [max.x, min.y, min.z],
                [max.x, max.y, min.z],
                [min.x, max.y, min.z],
                [min.x, min.y, max.z],
                [max.x, min.y, max.z],
                [max.x, max.y, max.z],
                [min.x, max.y, max.z],
            ]
            .map(|p| world.transform_point3(hruit::three::Vec3::from(p))),
            egui::Color32::from_rgb(80, 240, 120),
        ));
    }
    if let Some(camera) = object
        .get_component::<CameraComponent>()
        .filter(|camera| camera.show_frustum)
    {
        if let Some(corners) = camera.frustum_corners(world, 16. / 9.) {
            outlines.push((corners, egui::Color32::from_rgb(240, 210, 100)));
        }
    }
    for (points, color) in outlines {
        for (a, b) in [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ] {
            let project = |p: hruit::three::Vec3| {
                project_point(
                    client.editor.camera.camera(),
                    rect,
                    Vec3::new(p.x, p.y, p.z),
                )
            };
            if let (Some(a), Some(b)) = (project(points[a]), project(points[b])) {
                painter.line_segment([a, b], egui::Stroke::new(1.5_f32, color));
            }
        }
    }
}
fn cube_bounds(world: hruit::three::Mat4) -> Option<Bounds> {
    let bounds = hruit::three::Aabb {
        min: hruit::three::Vec3::splat(-0.5),
        max: hruit::three::Vec3::splat(0.5),
    }
    .transformed(world)?;
    let center = (bounds.min + bounds.max) * 0.5;
    let extents = (bounds.max - bounds.min) * 0.5;
    Some(Bounds {
        center: Vec3::new(center.x, center.y, center.z),
        extents: Vec3::new(extents.x, extents.y, extents.z),
    })
}
fn editor_screen_ray(client: &EditorClient, rect: egui::Rect, pointer: egui::Pos2) -> Option<Ray> {
    let mut camera = client.editor.camera.camera();
    camera.viewport.width = rect.width().max(1.0) as u32;
    camera.viewport.height = rect.height().max(1.0) as u32;
    camera.screen_ray(pointer.x - rect.left(), pointer.y - rect.top())
}
fn project_point(mut camera: Camera3d, rect: egui::Rect, point: Vec3) -> Option<egui::Pos2> {
    camera.viewport =
        hruit::renderer::Viewport::new(rect.width().max(1.0) as u32, rect.height().max(1.0) as u32);
    camera
        .project(point)
        .map(|pixel| egui::pos2(rect.left() + pixel.x, rect.top() + pixel.y))
}

fn draw_gizmo(painter: &egui::Painter, rect: egui::Rect, client: &EditorClient) {
    use hruit::editor::interaction::Axis;
    let Some(origin) = client
        .editor
        .selection
        .selected
        .and_then(|id| client.editor.scenes.get(client.scene)?.world_transform(id))
        .map(|transform| transform.position)
    else {
        return;
    };
    let camera = client.editor.camera.camera();
    let Some(center) = project_point(camera, rect, origin) else {
        return;
    };
    for (axis, label, color) in [
        (Axis::X, "X", egui::Color32::from_rgb(232, 148, 133)),
        (Axis::Y, "Y", egui::Color32::from_rgb(168, 232, 168)),
        (Axis::Z, "Z", egui::Color32::from_rgb(143, 200, 237)),
    ] {
        if let Some(end) = project_point(camera, rect, origin.add(axis.direction())) {
            painter.arrow(center, end - center, egui::Stroke::new(2.0_f32, color));
            painter.text(
                end,
                egui::Align2::CENTER_BOTTOM,
                label,
                egui::FontId::proportional(12.0),
                color,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    let mut options = eframe::NativeOptions::default();
    options.renderer = eframe::Renderer::Glow;
    options.depth_buffer = 24;
    options.viewport = egui::ViewportBuilder::default()
        .with_inner_size([1600.0, 900.0])
        .with_min_inner_size([1100.0, 650.0])
        .with_icon(Arc::new(icons::app_icon()))
        .with_title("Hruit Editor");
    eframe::run_native(
        "Hruit Editor",
        options,
        Box::new(|cc| {
            platform::install_system_font(&cc.egui_ctx);
            let gl = cc.gl.clone().ok_or("OpenGL context unavailable")?;
            let renderer =
                unsafe { gpu::EditorRenderer::new(gl) }.map_err(std::io::Error::other)?;
            let mut client = EditorClient::default();
            client.renderer = Some(Arc::new(renderer));
            Ok(Box::new(client))
        }),
    )
}

#[cfg(test)]
mod lighting_tests {
    use super::*;
    #[test]
    fn floating_tools_drag_without_changing_scene_selection_or_camera() {
        let ctx = egui::Context::default();
        let mut client = EditorClient::default();
        client.create_cube();
        let selected = client.editor.selection.selected;
        let camera = client.editor.camera;
        let initial = client.tool_offset;
        let handle = egui::pos2(90., 56.);
        let end = handle + egui::vec2(80., 40.);
        for events in [
            vec![],
            vec![],
            vec![
                egui::Event::PointerMoved(handle),
                egui::Event::PointerButton {
                    pos: handle,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            vec![egui::Event::PointerMoved(end)],
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900., 700.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        draw_viewport_panel(ui, &mut client, ViewTab::Scene)
                    });
                },
            );
        }
        assert!(client.tool_offset.x > initial.x && client.tool_offset.y > initial.y);
        assert_eq!(client.editor.selection.selected, selected);
        assert_eq!(client.editor.camera, camera);
    }
    #[test]
    fn editor_panels_layout_at_minimum_and_default_window_sizes() {
        for size in [egui::vec2(1100., 650.), egui::vec2(1600., 900.)] {
            let ctx = egui::Context::default();
            let mut client = EditorClient::default();
            let selection = client.editor.selection.selected;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ctx| {
                    apply_editor_theme(ctx);
                    draw_toolbar(ctx, &mut client);
                    draw_hierarchy(ctx, &mut client);
                    draw_inspector(ctx, &mut client);
                    draw_project(ctx, &mut client);
                    egui::CentralPanel::default().show(ctx, |ui| {
                        assert!(ui.available_width() > 200. && ui.available_height() > 100.);
                        draw_viewport(ui, &mut client);
                    });
                },
            );
            assert!(!output.shapes.is_empty());
            assert_eq!(client.editor.selection.selected, selection);
        }
    }

    #[test]
    fn right_mouse_drag_orbits_camera_without_transforming_selected_object() {
        let ctx = egui::Context::default();
        let mut client = EditorClient::default();
        client.create_cube();
        let id = client.editor.selection.selected.unwrap();
        let before = client
            .editor
            .scenes
            .get(client.scene)
            .unwrap()
            .get(id)
            .unwrap()
            .transform();
        let yaw = client.editor.camera.yaw;
        let pos = egui::pos2(400., 400.);
        let frames = vec![
            vec![],
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            vec![egui::Event::PointerMoved(pos + egui::vec2(35., 20.))],
        ];
        for events in frames {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900., 700.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        draw_viewport_panel(ui, &mut client, ViewTab::Scene)
                    });
                },
            );
        }
        assert_ne!(client.editor.camera.yaw, yaw);
        assert_eq!(
            client
                .editor
                .scenes
                .get(client.scene)
                .unwrap()
                .get(id)
                .unwrap()
                .transform(),
            before
        );
    }
    #[test]
    fn play_pause_resume_and_stop_restore_authoring_state() {
        let mut client = EditorClient::default();
        client.create_cube();
        let id = client.editor.selection.selected.unwrap();
        let object = client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .get_mut(id)
            .unwrap();
        object.set_position(Vec3::new(0., 5., 0.));
        object.add_component(hruit::engine::RigidbodyComponent::default());
        object.add_component(hruit::engine::BoxColliderComponent::default());
        client.playing = true;
        client.physics_tick = Instant::now() - Duration::from_millis(50);
        client.update_physics();
        let y = client
            .editor
            .scenes
            .get(client.scene)
            .unwrap()
            .get(id)
            .unwrap()
            .transform()
            .translation
            .y;
        assert!(y < 5.);
        client.paused = true;
        client.physics_tick = Instant::now() - Duration::from_millis(50);
        client.update_physics();
        assert_eq!(
            client
                .editor
                .scenes
                .get(client.scene)
                .unwrap()
                .get(id)
                .unwrap()
                .transform()
                .translation
                .y,
            y
        );
        client.paused = false;
        client.physics_tick = Instant::now() - Duration::from_millis(50);
        client.update_physics();
        assert!(
            client
                .editor
                .scenes
                .get(client.scene)
                .unwrap()
                .get(id)
                .unwrap()
                .transform()
                .translation
                .y
                < y
        );
        client.playing = false;
        client.update_physics();
        assert_eq!(
            client
                .editor
                .scenes
                .get(client.scene)
                .unwrap()
                .get(id)
                .unwrap()
                .transform()
                .translation
                .y,
            5.
        );
        assert!(client.simulation.is_none());
    }
    #[test]
    fn scene_starts_without_geometry_and_cube_is_added_explicitly() {
        let mut client = EditorClient::default();
        assert_eq!(
            client
                .editor
                .scenes
                .get(client.scene)
                .unwrap()
                .objects()
                .filter(|object| object.has_component::<MeshRendererComponent>())
                .count(),
            0
        );
        client.create_cube();
        let selected = client.editor.selection.selected.unwrap();
        assert!(client
            .editor
            .scenes
            .get(client.scene)
            .unwrap()
            .get(selected)
            .unwrap()
            .has_component::<MeshRendererComponent>());
    }
    #[test]
    fn disabling_scene_light_disables_direct_light_and_shadows() {
        let mut client = EditorClient::default();
        assert!(client.scene_light().shadows);
        client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .get_mut(client.light_object)
            .unwrap()
            .get_component_mut::<LightComponent>()
            .unwrap()
            .enabled = false;
        assert_eq!(client.scene_light().lighting.intensity, 0.);
        assert!(!client.scene_light().shadows);
    }
    #[test]
    fn object_light_component_drives_primary_sun() {
        let mut client = EditorClient::default();
        let object = client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .spawn("Custom light");
        client
            .editor
            .scenes
            .get_mut(client.scene)
            .unwrap()
            .get_mut(object)
            .unwrap()
            .add_component(LightComponent {
                direction: Vec3::new(0., 1., 0.),
                intensity: 3.,
                ..Default::default()
            });
        client.light_object = object;
        let light = client.scene_light();
        assert_eq!(light.lighting.direction, hruit::three::Vec3::Y);
        assert_eq!(light.lighting.intensity, 3.);
    }
}
