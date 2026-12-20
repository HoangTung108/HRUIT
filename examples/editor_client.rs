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
use std::time::{Duration, Instant};

struct EditorClient {
    editor: EditorSession,
    scene: SceneId,
    camera_object: ObjectId,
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
        let volume = editor.scenes.get_mut(scene).unwrap().spawn("Global Volume");
        editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(volume)
            .unwrap()
            .add_component(MeshRendererComponent::default());
        editor.select(scene, camera);
        Self {
            editor,
            scene,
            camera_object: camera,
            objects: vec![
                ("Main Camera", camera),
                ("Directional Light", light),
                ("Global Volume", volume),
            ],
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
    fn runtime_game_camera(&self) -> Camera3d {
        let mut camera = self.game_camera;
        if let Some(transform) = self
            .editor
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.world_transform(self.camera_object))
        {
            camera.position = transform.position;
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
    ctx.set_visuals(visuals);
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
            ui.horizontal(|ui| {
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
#[allow(dead_code)]
fn draw_inspector_legacy(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::right("inspector")
        .default_width(290.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Inspector");
                let _ = ui.selectable_label(false, "Lighting");
            });
            let selected = client.editor.selection.selected;
            if let Some(id) = selected {
                if let Some(object) = client
                    .editor
                    .scenes
                    .get(client.scene)
                    .and_then(|scene| scene.get(id))
                {
                    ui.label(format!("GameObject: {}", object.name()));
                    ui.separator();
                    ui.collapsing("Transform", |ui| {
                        let t = object.transform();
                        ui.label(format!(
                            "Position  {:.2}  {:.2}  {:.2}",
                            t.translation.x, t.translation.y, t.translation.z
                        ));
                        ui.label("Rotation  0.00  0.00  0.00");
                        ui.label("Scale     1.00  1.00  1.00");
                    });
                    ui.collapsing("Components", |ui| {
                        ui.label("Transform");
                        ui.label("No custom components");
                    });
                    if ui.button("Move selected +X").clicked() {
                        let p = object.transform().translation;
                        client.editor.move_selected(Vec3::new(p.x + 1.0, p.y, p.z));
                    }
                }
            } else {
                ui.label("No selection");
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
                ui.label("Scale     1.00  1.00  1.00");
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
                if ui.button("Add Component").clicked() {
                    ui.close_menu();
                }
            });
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
                    let position = client
                        .editor
                        .scenes
                        .get(client.scene)
                        .and_then(|scene| scene.world_transform(id))
                        .map(|transform| transform.position)
                        .unwrap_or(Vec3::ZERO);
                    let bounds = Bounds {
                        center: position,
                        extents: Vec3::new(0.35, 0.35, 0.35),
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
                            if let Some(world) = scene.world_transform(parent) {
                                position = world.inverse_transform_point(position);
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
                        .intersect_bounds(Bounds {
                            center: world_position,
                            extents: Vec3::new(0.35, 0.35, 0.35),
                        })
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
    draw_skybox(painter, rect, panel_tab);
    if client.show_grid && panel_tab == ViewTab::Scene {
        draw_grid_3d(painter, rect, client.editor.camera.camera());
    }
    draw_horizon(painter, rect, panel_tab);
    let view_camera = if panel_tab == ViewTab::Scene {
        client.editor.camera.camera()
    } else {
        client.runtime_game_camera()
    };
    draw_scene_objects(painter, rect, client, panel_tab, view_camera);
    if client.editor.selection.selected.is_some() && panel_tab == ViewTab::Scene {
        draw_gizmo(painter, rect, client);
    }
    ui.allocate_space(egui::vec2(0.0, 0.0));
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

fn draw_scene_objects(
    painter: &egui::Painter,
    rect: egui::Rect,
    client: &EditorClient,
    panel_tab: ViewTab,
    camera: Camera3d,
) {
    const EDGES: [(usize, usize); 12] = [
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
    ];
    for &(name, id) in &client.objects {
        let Some(_object) = client
            .editor
            .scenes
            .get(client.scene)
            .and_then(|scene| scene.get(id))
        else {
            continue;
        };
        let transform = client
            .editor
            .scenes
            .get(client.scene)
            .and_then(|scene| scene.world_transform(id))
            .unwrap_or_default();
        let half = 0.35;
        let local_vertices = [
            Vec3::new(-half, 0.0, -half),
            Vec3::new(half, 0.0, -half),
            Vec3::new(half, 0.0, half),
            Vec3::new(-half, 0.0, half),
            Vec3::new(-half, 0.7, -half),
            Vec3::new(half, 0.7, -half),
            Vec3::new(half, 0.7, half),
            Vec3::new(-half, 0.7, half),
        ];
        let vertices: Vec<_> = local_vertices
            .iter()
            .map(|vertex| transform.transform_point(*vertex))
            .collect();
        let selected = client.editor.selection.selected == Some(id);
        let color = if selected {
            egui::Color32::YELLOW
        } else if panel_tab == ViewTab::Game {
            egui::Color32::from_rgb(180, 205, 225)
        } else {
            egui::Color32::LIGHT_BLUE
        };
        let projected: Vec<_> = vertices
            .iter()
            .map(|vertex| project_point(camera, rect, *vertex))
            .collect();
        const FACES: [(usize, usize, usize, usize); 6] = [
            (0, 1, 2, 3),
            (4, 7, 6, 5),
            (0, 4, 5, 1),
            (1, 5, 6, 2),
            (2, 6, 7, 3),
            (3, 7, 4, 0),
        ];
        for (face_index, (a, b, c, d)) in FACES.into_iter().enumerate() {
            if let (Some(a), Some(b), Some(c), Some(d)) =
                (projected[a], projected[b], projected[c], projected[d])
            {
                let shade = 34_u8.saturating_add((face_index as u8) * 8);
                painter.add(egui::Shape::convex_polygon(
                    vec![a, b, c, d],
                    egui::Color32::from_rgba_unmultiplied(
                        shade,
                        145,
                        190,
                        if selected { 90 } else { 45 },
                    ),
                    egui::Stroke::NONE,
                ));
            }
        }
        for (from, to) in EDGES {
            if let (Some(from), Some(to)) = (projected[from], projected[to]) {
                painter.line_segment(
                    [from, to],
                    egui::Stroke::new(if selected { 2.0_f32 } else { 1.0_f32 }, color),
                );
            }
        }
        if let Some(marker) = project_point(
            camera,
            rect,
            transform.transform_point(Vec3::new(0.0, 0.7, 0.0)),
        ) {
            painter.text(
                marker + egui::vec2(8.0, -8.0),
                egui::Align2::LEFT_CENTER,
                name,
                egui::FontId::proportional(12.0),
                color,
            );
        }
    }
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

fn draw_grid_3d(painter: &egui::Painter, rect: egui::Rect, camera: hruit::renderer::Camera3d) {
    for i in -12..=12 {
        let line = [
            project_point(camera, rect, Vec3::new(i as f32, 0.0, -12.0)),
            project_point(camera, rect, Vec3::new(i as f32, 0.0, 12.0)),
        ];
        if let (Some(from), Some(to)) = (line[0], line[1]) {
            let color = if i == 0 {
                egui::Color32::from_rgb(210, 90, 90)
            } else {
                egui::Color32::from_rgba_unmultiplied(125, 155, 180, 95)
            };
            painter.line_segment(
                [from, to],
                egui::Stroke::new(if i == 0 { 2.0_f32 } else { 1.0_f32 }, color),
            );
        }
        let line = [
            project_point(camera, rect, Vec3::new(-12.0, 0.0, i as f32)),
            project_point(camera, rect, Vec3::new(12.0, 0.0, i as f32)),
        ];
        if let (Some(from), Some(to)) = (line[0], line[1]) {
            let color = if i == 0 {
                egui::Color32::from_rgb(90, 140, 225)
            } else {
                egui::Color32::from_rgba_unmultiplied(125, 155, 180, 95)
            };
            painter.line_segment(
                [from, to],
                egui::Stroke::new(if i == 0 { 2.0_f32 } else { 1.0_f32 }, color),
            );
        }
    }
}
fn draw_skybox(painter: &egui::Painter, rect: egui::Rect, tab: ViewTab) {
    if tab == ViewTab::Game {
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 48, 78));
        return;
    }
    let bands = 24;
    for index in 0..bands {
        let t = index as f32 / (bands - 1) as f32;
        let red = (108.0 - 65.0 * t) as u8;
        let green = (172.0 - 75.0 * t) as u8;
        let blue = (220.0 - 50.0 * t) as u8;
        let top = rect.top() + rect.height() * t;
        let bottom = rect.top() + rect.height() * ((index + 1) as f32 / bands as f32);
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), top),
                egui::pos2(rect.right(), bottom + 1.0),
            ),
            0.0,
            egui::Color32::from_rgb(red, green, blue),
        );
    }
    let horizon = rect.top() + rect.height() * 0.56;
    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(rect.left(), horizon), rect.right_bottom()),
        0.0,
        egui::Color32::from_rgb(83, 91, 96),
    );
}
fn draw_horizon(painter: &egui::Painter, rect: egui::Rect, tab: ViewTab) {
    let horizon = rect.center().y - 30.0;
    painter.line_segment(
        [
            egui::pos2(rect.left(), horizon),
            egui::pos2(rect.right(), horizon),
        ],
        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(110, 150, 180)),
    );
    painter.text(
        rect.left_top() + egui::vec2(16.0, 16.0),
        egui::Align2::LEFT_TOP,
        if tab == ViewTab::Scene {
            "Scene View • 3D Editor"
        } else {
            "Game View • Camera Output"
        },
        egui::FontId::proportional(16.0),
        egui::Color32::WHITE,
    );
}
fn main() -> eframe::Result<()> {
    let mut options = eframe::NativeOptions::default();
    options.viewport = egui::ViewportBuilder::default()
        .with_inner_size([1600.0, 900.0])
        .with_min_inner_size([1100.0, 650.0])
        .with_title("Hruit Editor");
    eframe::run_native(
        "Hruit Editor",
        options,
        Box::new(|_| Ok(Box::new(EditorClient::default()))),
    )
}
