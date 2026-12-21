//! Editor panels built from the public hruit::gui APIs.
use super::*;
impl EditorClient {
    pub(super) fn draw_profiler(&mut self, ctx: &egui::Context) {
        egui::Window::new("Profiler").open(&mut self.profiler_open)
            .default_width(420.).show(ctx, |ui| {
            let stats=self.frame_history.statistics();
            ui.label("Frame interval (CPU scheduling + rendering + present wait)");
            ui.horizontal(|ui| {
                ui.label(format!("{:.1} FPS",stats.fps));
                ui.label(format!("Mean {:.2} ms",stats.mean_ms));
                ui.label(format!("P95 {:.2} ms",stats.p95_ms));
            });
            let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),100.),egui::Sense::hover());
            let samples:Vec<_>=self.frame_history.samples_ms().collect();
            let ceiling=stats.max_ms.max(33.333);
            let painter=ui.painter_at(rect);
            painter.rect_filled(rect,0.,egui::Color32::from_gray(22));
            let budget_y=rect.bottom()-rect.height()*(16.667/ceiling) as f32;
            painter.line_segment([egui::pos2(rect.left(),budget_y),egui::pos2(rect.right(),budget_y)],egui::Stroke::new(1.0_f32,egui::Color32::DARK_GRAY));
            if samples.len()>1 {
                let points=samples.iter().enumerate().map(|(i,ms)| egui::pos2(
                    rect.left()+rect.width()*i as f32/(samples.len()-1) as f32,
                    rect.bottom()-rect.height()*(ms/ceiling) as f32)).collect();
                painter.add(egui::Shape::line(points,egui::Stroke::new(1.5_f32,egui::Color32::LIGHT_GREEN)));
            }
            if let Some(renderer)=&self.renderer { ui.label(renderer.status()); }
            if let Some(scene)=self.editor.scenes.get(self.scene) {
                ui.label(format!("Objects: {} | Local active: {}",scene.object_count(),scene.active_objects().count()));
            }
            ui.small("240 samples maximum. GPU timings are not measured.");
            if ui.button("Clear history").clicked() { self.frame_history.clear(); }
        });
    }
}
pub(super) fn draw_toolbar(ctx: &egui::Context, client: &mut EditorClient) {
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
                if Action::new("build_app", "Build Application...")
                    .shortcut("Ctrl+Shift+B")
                    .menu(ui)
                    .clicked()
                {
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
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut client.profiler_open, "Profiler");
                ui.checkbox(&mut client.split_views, "Scene + Game");
                ui.checkbox(&mut client.show_grid, "Scene grid");
                ui.checkbox(&mut client.gui_theme.motion.reduced, "Reduce motion");
                if ui.button("Reset floating tools").clicked() {
                    client.tool_offset = egui::vec2(12., 12.);
                    client
                        .notifications
                        .push(NoticeKind::Info, "Tools position restored");
                    ui.close_menu();
                }
            });
            ui.menu_button("Physics", |ui| {
                ui.label("Gravity (m/s²) — applied live during Play");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut client.gravity.x).speed(0.1));
                    ui.add(egui::DragValue::new(&mut client.gravity.y).speed(0.1));
                    ui.add(egui::DragValue::new(&mut client.gravity.z).speed(0.1));
                });
                if ui.button("Earth gravity").clicked() { client.gravity=Vec3::new(0.,-9.81,0.); }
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
        });
    });
}
pub(super) fn draw_editor_status(ctx: &egui::Context, client: &EditorClient) {
    panels::status_bar(ctx, "editor_status", |ui| {
        ui.small(if client.playing {
            if client.paused {
                "Paused"
            } else {
                "Playing"
            }
        } else {
            "Ready"
        });
        ui.separator();
        ui.small(format!("{} objects", client.objects.len()));
        ui.separator();
        ui.small(format!("{:.0} FPS", client.fps));
        ui.separator();
        ui.small(format!("{}s", client.started.elapsed().as_secs()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(renderer) = &client.renderer {
                ui.small(renderer.status());
            }
        });
    });
}
pub(super) fn draw_scene_tools(ui: &mut egui::Ui, client: &mut EditorClient) {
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
                    if Action::new(("scene_tool", _label), _label)
                        .icon(icon)
                        .hint(hint)
                        .selected(client.gizmo == mode)
                        .compact(ui)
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
pub(super) fn draw_hierarchy(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::left("hierarchy")
        .default_width(230.)
        .resizable(true)
        .show(ctx, |ui| {
            panels::panel_header(ui, "Hierarchy", Some(client.objects.len()));
            panels::search_field(
                ui,
                "hierarchy_search",
                &mut client.hierarchy_filter,
                "Find object...",
            );
            ui.small("SampleScene");
            ui.add_space(4.);
            let filter = client.hierarchy_filter.to_lowercase();
            let matches: Vec<_> = client
                .objects
                .iter()
                .filter_map(|&(_, id)| {
                    if filter.is_empty()
                        || client
                            .editor
                            .scenes
                            .get(client.scene)
                            .and_then(|scene| scene.get(id))
                            .is_some_and(|object| object.name().to_lowercase().contains(&filter))
                    {
                        Some(id)
                    } else {
                        None
                    }
                })
                .collect();
            egui::ScrollArea::vertical()
                .id_salt("hierarchy_objects")
                .show_rows(ui, 22., matches.len(), |ui, range| {
                    for index in range {
                        let id = matches[index];
                        let Some(object) = client
                            .editor
                            .scenes
                            .get(client.scene)
                            .and_then(|scene| scene.get(id))
                        else {
                            continue;
                        };
                        let icon = if object.has_component::<CameraComponent>() {
                            Icon::Camera
                        } else if object.has_component::<LightComponent>() {
                            Icon::Light
                        } else if object.has_component::<MeshRendererComponent>() {
                            Icon::Cube
                        } else {
                            Icon::Object
                        };
                        let clicked = ui
                            .push_id(id, |ui| {
                                icons::entry(
                                    ui,
                                    icon,
                                    object.name(),
                                    client.editor.selection.selected == Some(id),
                                )
                            })
                            .inner
                            .clicked();
                        if clicked {
                            client.editor.select(client.scene, id);
                        }
                    }
                });
            if matches.is_empty() {
                panels::empty_state(
                    ui,
                    "No matching objects",
                    "Clear the filter or add an object in Scene View.",
                );
            }
        });
}
pub(super) fn draw_inspector(ctx: &egui::Context, client: &mut EditorClient) {
    egui::SidePanel::right("inspector")
        .default_width(300.0)
        .resizable(true)
        .show(ctx, |ui| {
            panels::panel_header(ui, "Inspector", None);
            egui::ScrollArea::vertical()
                .id_salt("inspector_scroll")
                .show(ui, |ui| {
                    if client.playing {
                        ui.label("Play Mode - read only");
                        ui.disable();
                    }
                    let Some(id) = client.editor.selection.selected else {
                        panels::empty_state(
                            ui,
                            "No selection",
                            "Choose an object in Hierarchy or Scene View.",
                        );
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
                            let (moved, rotated, scaled) =
                                PropertyGrid::show(ui, ("transform_fields", id), |props| {
                                    (
                                        props.vector3("Position", &mut p, false),
                                        props.vector3("Rotation", &mut r, false),
                                        props.vector3("Scale", &mut scale, true),
                                    )
                                });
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
                                client
                                    .editor
                                    .scale_selected(Vec3::new(scale[0], scale[1], scale[2]));
                            }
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
                        if let Some(material)=object.get_component_mut::<hruit::engine::PbrMaterialComponent>() {
                            component_section(ui,"PBR Material",|ui| {
                                ui.label("Linear base color");
                                ui.color_edit_button_rgba_unmultiplied(&mut material.base_color);
                                ui.add(egui::Slider::new(&mut material.metallic,0.0..=1.0).text("Metallic"));
                                ui.add(egui::Slider::new(&mut material.roughness,0.045..=1.0).text("Roughness"));
                                ui.small("Opaque forward PBR shader");
                            });
                        }
                        if let Some(animator)=object.get_component_mut::<hruit::engine::AnimatorComponent>() {
                            component_section(ui,"Position Animation",|ui| {
                                ui.checkbox(&mut animator.playing,"Playing");
                                ui.checkbox(&mut animator.looping,"Loop");
                                ui.add(egui::Slider::new(&mut animator.speed,0.0..=4.0).text("Speed"));
                                ui.label(format!("Time {:.2} / {:.2}s",animator.elapsed(),animator.clip.duration()));
                                ui.add_enabled_ui(!client.playing,|ui| {
                                    let mut keys=animator.clip.keys().to_vec();
                                    let mut changed=false;
                                    egui::Grid::new(("animation_keys",id)).striped(true).show(ui,|ui| {
                                        ui.label("Time (s)"); ui.label("X"); ui.label("Y"); ui.label("Z");ui.end_row();
                                        for (index,key) in keys.iter_mut().enumerate() {
                                            if index==0 { ui.label("0.0"); }
                                            else { changed|=ui.add(egui::DragValue::new(&mut key.time).speed(0.05)).changed(); }
                                            for value in [&mut key.value.x,&mut key.value.y,&mut key.value.z] {
                                                changed|=ui.add(egui::DragValue::new(value).speed(0.05)).changed();
                                            }
                                            ui.end_row();
                                        }
                                    });
                                    if ui.button("Add key (+1s)").clicked() {
                                        let last=*keys.last().unwrap();
                                        keys.push(hruit::engine::PositionKey{time:last.time+1.,value:last.value});changed=true;
                                    }
                                    if ui.add_enabled(keys.len()>2,egui::Button::new("Remove last key")).clicked() {
                                        keys.pop();changed=true;
                                    }
                                    if changed {
                                        if let Err(error)=animator.clip.replace_keys(keys) { ui.colored_label(egui::Color32::LIGHT_RED,error); }
                                    }
                                });
                                ui.small("Local position keys. Dynamic Rigidbody takes priority.");
                            });
                        }
                        if let Some(camera) = object.get_component_mut::<CameraComponent>() {
                            component_section(ui, "Camera", |ui| {
                                PropertyGrid::show(ui, ("camera_fields", id), |props| {
                                    props.toggle("Enabled", &mut camera.enabled);
                                    props.toggle("Show frustum", &mut camera.show_frustum);
                                    props.number("FOV", &mut camera.field_of_view, 1.0..=170., 0.2);
                                    props.number(
                                        "Near clip",
                                        &mut camera.near_clip,
                                        0.001..=100.,
                                        0.01,
                                    );
                                    let min_far = camera.near_clip + 0.001;
                                    props.number(
                                        "Far clip",
                                        &mut camera.far_clip,
                                        min_far..=100000.,
                                        1.,
                                    );
                                });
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
                    if ui.button("PBR Material").clicked() {
                        let o=client.editor.scenes.get_mut(client.scene).unwrap().get_mut(id).unwrap();
                        if !o.has_component::<hruit::engine::PbrMaterialComponent>() { o.add_component(hruit::engine::PbrMaterialComponent::default()); }
                        ui.close_menu();
                    }
                    if ui.button("Position Animation (sample)").clicked() {
                        use hruit::engine::{AnimationClip,PositionKey,AnimatorComponent};
                        let o=client.editor.scenes.get_mut(client.scene).unwrap().get_mut(id).unwrap();
                        if !o.has_component::<AnimatorComponent>() {
                            let p=o.position();
                            let clip=AnimationClip::new(vec![
                                PositionKey{time:0.,value:p}, PositionKey{time:1.,value:p+Vec3::Y},
                                PositionKey{time:2.,value:p}]).unwrap();
                            o.add_component(AnimatorComponent::new(clip));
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
pub(super) fn draw_project(ctx: &egui::Context, client: &mut EditorClient) {
    egui::TopBottomPanel::bottom("project")
        .resizable(true)
        .default_height(230.)
        .height_range(160.0..=500.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                tabs::tab_bar(
                    ui,
                    "project_tabs",
                    &mut client.console_open,
                    &[Tab::new(false, "Project"), Tab::new(true, "Console")],
                );
                if client.console_open && ui.button("Clear").clicked() {
                    client.console.clear();
                }
            });
            ui.separator();
            if client.console_open {
                panels::search_field(
                    ui,
                    "console_search",
                    &mut client.console_filter,
                    "Filter messages...",
                );
                if client.console.is_empty() {
                    panels::empty_state(
                        ui,
                        "Console is clear",
                        "Physics and runtime messages appear here.",
                    );
                }
                let filter = client.console_filter.to_lowercase();
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for message in &client.console {
                            if message.to_lowercase().contains(&filter) {
                                ui.monospace(message);
                            }
                        }
                    });
            } else {
                client.resources.ui(ui);
            }
        });
}
