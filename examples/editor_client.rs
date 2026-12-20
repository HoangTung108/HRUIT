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
#[path = "editor_client/gpu.rs"]
mod gpu;

struct EditorClient {
    renderer: Option<Arc<gpu::EditorRenderer>>,
    sky: hruit::three::opengl::SkySettings,
    editor: EditorSession,
    scene: SceneId,
    camera_object: ObjectId,
    light_object: ObjectId,
    objects: Vec<(&'static str, ObjectId)>,
    tab: ViewTab,
    playing: bool,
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
            renderer: None,
            sky: Default::default(),
            editor,
            scene,
            camera_object: camera,
            light_object: light,
            objects: vec![("Main Camera", camera), ("Directional Light", light)],
            tab: ViewTab::Scene,
            playing: false,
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
        ctx.input(|input| {
            if input.key_pressed(egui::Key::W) {
                self.gizmo = GizmoMode::Translate;
            } else if input.key_pressed(egui::Key::E) {
                self.gizmo = GizmoMode::Rotate;
            } else if input.key_pressed(egui::Key::R) {
                self.gizmo = GizmoMode::Scale;
            }
        });
        ctx.request_repaint_after(Duration::from_millis(16));
        draw_toolbar(ctx, self);
        draw_hierarchy(ctx, self);
        draw_inspector(ctx, self);
        draw_project(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            draw_viewport(ui, self);
        });
    }
}
fn apply_editor_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::from_rgb(28, 32, 37);
    visuals.window_fill = egui::Color32::from_rgb(28, 32, 37);
    visuals.extreme_bg_color = egui::Color32::from_rgb(17, 20, 24);
    visuals.faint_bg_color = egui::Color32::from_rgb(34, 39, 45);
    visuals.override_text_color = Some(egui::Color32::from_rgb(229, 233, 237));
    visuals.selection.bg_fill = egui::Color32::from_rgb(54, 76, 70);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(56, 74, 69);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(52, 59, 66);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(34, 41, 46);
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(34, 41, 46);
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(61, 72, 77));
    visuals.widgets.active.fg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(190, 240, 219));
    ctx.set_visuals(visuals);
    let mut style = (*ctx.style()).clone();
    style.spacing.button_padding = egui::vec2(10., 6.);
    style.spacing.item_spacing = egui::vec2(8., 7.);
    style.spacing.interact_size.y = 28.;
    ctx.set_style(style);
}
fn draw_toolbar(ctx: &egui::Context, client: &mut EditorClient) {
    egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            let (logo, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
            ui.painter().rect_stroke(
                logo,
                7.0,
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(143, 211, 187)),
                egui::StrokeKind::Outside,
            );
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
                if ui.button("Save Scene").clicked() {
                    ui.close_menu();
                }
                if ui.button("Build Package").clicked() {
                    ui.close_menu();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui.button("Undo").clicked() {
                    client.editor.undo();
                    ui.close_menu();
                }
                if ui.button("Redo").clicked() {
                    client.editor.redo();
                    ui.close_menu();
                }
            });
            ui.menu_button("Assets", |ui| {
                ui.label("Import is handled by HRA packaging");
            });
        });
        ui.add_space(5.);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.separator();
            ui.label("Gizmo");
            ui.selectable_value(&mut client.gizmo, GizmoMode::Translate, "W Move");
            ui.selectable_value(&mut client.gizmo, GizmoMode::Rotate, "E Rotate");
            ui.selectable_value(&mut client.gizmo, GizmoMode::Scale, "R Scale");
            ui.checkbox(&mut client.split_views, "2 Views");
            ui.separator();
            if ui
                .button(if client.playing {
                    "■ Stop"
                } else {
                    "▶ Play"
                })
                .clicked()
            {
                client.playing = !client.playing;
            }
            if ui.button("Ⅱ Pause").clicked() {
                client.playing = false;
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
fn draw_hierarchy(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::left("hierarchy")
        .default_width(230.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Hierarchy");
            ui.horizontal(|ui| {
                if ui.button("+").clicked() {
                    let id = client
                        .editor
                        .scenes
                        .get_mut(client.scene)
                        .unwrap()
                        .spawn("GameObject");
                    client.objects.push(("GameObject", id));
                }
                ui.label("SampleScene");
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Cube").clicked() {
                    client.create_cube();
                }
                if ui.button("Camera").clicked() {
                    let id = client
                        .editor
                        .scenes
                        .get_mut(client.scene)
                        .unwrap()
                        .spawn("Camera");
                    client.objects.push(("Camera", id));
                    client.editor.select(client.scene, id);
                }
                if ui.button("Light").clicked() {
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
                if ui.button("Delete").clicked() {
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
            ui.separator();
            for &(name, id) in &client.objects {
                let selected = client.editor.selection.selected == Some(id);
                if ui.selectable_label(selected, format!("◈ {name}")).clicked() {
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
            ui.separator();
            ui.collapsing("Transform", |ui| {
                ui.label("Position (metres)");
                let mut next = [position.x, position.y, position.z];
                let mut changed = false;
                for (axis, value) in ["X", "Y", "Z"].into_iter().zip(next.iter_mut()) {
                    changed |= ui
                        .add(
                            egui::DragValue::new(value)
                                .prefix(format!("{axis} "))
                                .speed(0.05),
                        )
                        .changed();
                }
                if changed {
                    client
                        .editor
                        .move_selected(Vec3::new(next[0], next[1], next[2]));
                }
                ui.label("Rotation  0.00  0.00  0.00");
                ui.label("Scale (positive)");
                if let Some(scale) = client
                    .editor
                    .scenes
                    .get(client.scene)
                    .and_then(|scene| scene.get(id))
                    .map(|object| object.transform().scale)
                {
                    let mut values = [scale.x, scale.y, scale.z];
                    let mut changed = false;
                    for (axis, value) in ["X", "Y", "Z"].into_iter().zip(values.iter_mut()) {
                        changed |= ui
                            .add(
                                egui::DragValue::new(value)
                                    .prefix(format!("{axis} "))
                                    .range(0.0001..=1_000_000.)
                                    .speed(0.01),
                            )
                            .changed();
                    }
                    if changed {
                        client
                            .editor
                            .scale_selected(Vec3::new(values[0], values[1], values[2]));
                    }
                }
            });
            ui.collapsing("Components", |ui| {
                draw_component_card(ui, "TR", "Transform", egui::Color32::from_rgb(80, 150, 220));
                if component_count == 0 {
                    draw_component_card(
                        ui,
                        "CO",
                        "No custom components",
                        egui::Color32::from_gray(115),
                    );
                }
                ui.menu_button("+ Add Component", |ui| {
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
            if let Some(mut light) = client
                .editor
                .scenes
                .get(client.scene)
                .and_then(|scene| scene.get(id))
                .and_then(|object| object.get_component::<LightComponent>())
                .copied()
            {
                egui::CollapsingHeader::new("Light / Directional")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.checkbox(&mut light.enabled, "Enabled");
                        let mut color = [light.color.r, light.color.g, light.color.b];
                        ui.horizontal(|ui| {
                            ui.label("Color");
                            ui.color_edit_button_rgb(&mut color);
                        });
                        light.color = hruit::graphics::Color::rgb(color[0], color[1], color[2]);
                        ui.add(
                            egui::Slider::new(&mut light.intensity, 0.0..=8.0).text("Intensity"),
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
                            ui.colored_label(egui::Color32::from_rgb(143, 211, 187), "Primary sun");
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
            if ui.button("Move selected +X").clicked() {
                client
                    .editor
                    .move_selected(Vec3::new(position.x + 1.0, position.y, position.z));
            }
        });
}
fn draw_component_card(ui: &mut egui::Ui, icon: &str, name: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 4.0, color);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            egui::FontId::proportional(9.0),
            egui::Color32::WHITE,
        );
        ui.label(name);
    });
}
fn draw_project(ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("project")
        .resizable(true)
        .default_height(150.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Project");
                ui.separator();
                ui.label("Assets");
                ui.label("Scenes");
                ui.label("Settings");
                ui.label("Packages");
                ui.label("HRA Resources");
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                for (label, icon) in [
                    ("Scenes", "▣"),
                    ("Settings", "⚙"),
                    ("TutorialInfo", "▤"),
                    ("Readme", "▱"),
                ] {
                    ui.group(|ui| {
                        ui.label(format!("{icon}\n{label}"));
                    });
                }
            });
        });
}
fn draw_viewport(ui: &mut egui::Ui, client: &mut EditorClient) {
    if client.split_views {
        ui.columns(2, |columns| {
            draw_viewport_panel(&mut columns[0], client, ViewTab::Scene);
            draw_viewport_panel(&mut columns[1], client, ViewTab::Game);
        });
    } else {
        draw_viewport_panel(ui, client, client.tab);
    }
}
fn draw_viewport_panel(ui: &mut egui::Ui, client: &mut EditorClient, panel_tab: ViewTab) {
    ui.horizontal(|ui| {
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
            if ui.button("Focus").clicked() {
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
            ui.label("1280 x 720");
        }
    });
    let (rect, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    if response.clicked() && panel_tab == ViewTab::Scene {
        if let Some(pointer) = response.interact_pointer_pos() {
            let mut camera = client.editor.camera.camera();
            camera.viewport.width = rect.width().max(1.0) as u32;
            camera.viewport.height = rect.height().max(1.0) as u32;
            let ray = camera.screen_ray(pointer.x - rect.left(), pointer.y - rect.top());
            let mut nearest = None;
            let mut nearest_distance = f32::INFINITY;
            if let Some(ray) = ray {
                for &(_, id) in &client.objects {
                    let Some(_object) = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.get(id))
                    else {
                        continue;
                    };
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
            }
        }
    }
    if response.drag_started()
        && panel_tab == ViewTab::Scene
        && client.gizmo == GizmoMode::Translate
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
    if response.dragged() && panel_tab == ViewTab::Scene {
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
    if response.drag_started()
        && panel_tab == ViewTab::Scene
        && client.gizmo != GizmoMode::Translate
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
    if response.dragged() && panel_tab == ViewTab::Scene && client.axis_drag.is_none() {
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
        } else {
            let delta = ui.input(|input| input.pointer.delta());
            client.editor.camera.orbit(-delta.x * 0.01, -delta.y * 0.01);
        }
    }
    if response.drag_stopped() {
        client.drag_object = None;
    }
    let scroll = ui.input(|input| input.raw_scroll_delta.y);
    if scroll != 0.0 && panel_tab == ViewTab::Scene && response.hovered() {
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
        draw_gizmo(painter, rect, client);
    }
    ui.allocate_space(egui::vec2(0.0, 0.0));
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
        .with_title("Hruit Editor");
    eframe::run_native(
        "Hruit Editor",
        options,
        Box::new(|cc| {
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
