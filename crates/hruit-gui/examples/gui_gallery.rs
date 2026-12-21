//! Standalone showcase of the public Hruit GUI API.
#![cfg_attr(windows, windows_subsystem = "windows")]
use hruit_gui::{desktop as eframe, prelude::*};
struct Gallery {
    theme: GuiTheme,
    notifications: Notifications,
    position: [f32; 3],
    scale: [f32; 3],
    enabled: bool,
    offset: egui::Vec2,
    selected: Option<usize>,
    filter: String,
    tab: u8,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            theme: Default::default(),
            notifications: Default::default(),
            position: [0.; 3],
            scale: [1.; 3],
            enabled: true,
            offset: egui::vec2(12., 12.),
            selected: None,
            filter: String::new(),
            tab: 0,
        }
    }
}
impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let _ = self.theme.apply(ctx);
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.strong("HRUIT GUI");
                ui.menu_button("File", |ui| {
                    if Action::new("close", "Close").menu(ui).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
        egui::SidePanel::right("properties")
            .default_width(300.)
            .show(ctx, |ui| {
                panel_header(ui, "Properties", None);
                component_section(ui, "Transform", |ui| {
                    PropertyGrid::show(ui, "transform", |props| {
                        props.vector3("Position", &mut self.position, false);
                        props.vector3("Scale", &mut self.scale, true);
                    });
                });
                component_section(ui, "Interaction", |ui| {
                    PropertyGrid::show(ui, "interaction", |props| {
                        props.toggle("Actions enabled", &mut self.enabled);
                        props.toggle("Reduce motion", &mut self.theme.motion.reduced);
                        props.read_only(
                            "Selected",
                            self.selected
                                .map(|i| ["Assets", "Scenes", "Materials"][i])
                                .unwrap_or("None"),
                        );
                    });
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            tab_bar(
                ui,
                "gallery_tabs",
                &mut self.tab,
                &[Tab::new(0, "Components"), Tab::new(1, "Feedback")],
            );
            ui.add_space(8.);
            if self.tab == 0 {
                search_field(ui, "gallery_search", &mut self.filter, "Find a folder...");
                for (index, name) in ["Assets", "Scenes", "Materials"].into_iter().enumerate() {
                    if name.to_lowercase().contains(&self.filter.to_lowercase())
                        && icons::entry(ui, Icon::Folder, name, self.selected == Some(index))
                            .clicked()
                    {
                        self.selected = Some(index);
                    }
                }
                ui.separator();
                ui.label(format!(
                    "Position: {:.2}, {:.2}, {:.2}",
                    self.position[0], self.position[1], self.position[2]
                ));
                let viewport = ui.available_rect_before_wrap();
                hruit_gui::overlay::floating_tools(
                    ctx,
                    "gallery_tools",
                    viewport,
                    &mut self.offset,
                    180.,
                    |ui| {
                        ui.horizontal(|ui| {
                            for (id, icon, label) in [
                                ("move", Icon::Move, "Move"),
                                ("rotate", Icon::Rotate, "Rotate"),
                                ("scale", Icon::Scale, "Scale"),
                            ] {
                                if Action::new(id, label)
                                    .icon(icon)
                                    .enabled(self.enabled)
                                    .compact(ui)
                                    .clicked()
                                {
                                    self.notifications.push(NoticeKind::Info, label);
                                }
                            }
                        });
                    },
                );
            } else {
                empty_state(
                    ui,
                    "Transient feedback",
                    "Messages are bounded and expire automatically.",
                );
                for (id, label, kind) in [
                    ("info", "Information", NoticeKind::Info),
                    ("success", "Success", NoticeKind::Success),
                    ("error", "Error", NoticeKind::Error),
                ] {
                    if Action::new(id, label)
                        .enabled(self.enabled)
                        .show(ui)
                        .clicked()
                    {
                        self.notifications.push(kind, label);
                    }
                }
            }
        });
        self.notifications.show(ctx);
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hruit GUI Gallery",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(Gallery::default()))),
    )
}
