//! Standalone GUI gallery; no engine, physics or graphics-model dependency.
#![cfg_attr(windows, windows_subsystem = "windows")]
use hruit_gui::{
    desktop as eframe, egui,
    icons::{self, Icon},
    inspector::{component_section, vector_fields},
};
struct Gallery {
    position: [f32; 3],
    scale: [f32; 3],
    enabled: bool,
    opacity: f32,
    offset: egui::Vec2,
    selected: bool,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            position: [0.; 3],
            scale: [1.; 3],
            enabled: true,
            opacity: 1.,
            offset: egui::vec2(12., 12.),
            selected: false,
        }
    }
}
impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        hruit_gui::theme::apply_flat(ctx);
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.strong("HRUIT GUI");
                ui.menu_button("File", |ui| {
                    if ui.button("Close").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
        egui::SidePanel::right("properties")
            .default_width(300.)
            .show(ctx, |ui| {
                ui.heading("Properties");
                component_section(ui, "Transform", |ui| {
                    egui::Grid::new("transform").num_columns(2).show(ui, |ui| {
                        ui.label("Position");
                        vector_fields(ui, &mut self.position, false);
                        ui.end_row();
                        ui.label("Scale");
                        vector_fields(ui, &mut self.scale, true);
                        ui.end_row();
                    });
                });
                component_section(ui, "Appearance", |ui| {
                    ui.checkbox(&mut self.enabled, "Enabled");
                    ui.add(egui::Slider::new(&mut self.opacity, 0.0..=1.).text("Opacity"));
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Reusable GUI components");
            ui.label("Flat actions, property sections, file rows and movable overlays.");
            icons::entry(ui, Icon::Folder, "Assets", self.selected)
                .clicked()
                .then(|| self.selected = !self.selected);
            let viewport = ui.available_rect_before_wrap();
            hruit_gui::overlay::floating_tools(
                ctx,
                "gallery_tools",
                viewport,
                &mut self.offset,
                180.,
                |ui| {
                    ui.horizontal(|ui| {
                        icons::compact(ui, Icon::Move, "Move", false);
                        icons::compact(ui, Icon::Rotate, "Rotate", false);
                        icons::compact(ui, Icon::Scale, "Scale", false);
                    });
                },
            );
        });
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hruit GUI Gallery",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(Gallery::default()))),
    )
}
