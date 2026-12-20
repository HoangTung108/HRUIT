use hruit::{egui, Island, Theme};
#[derive(Default)]
struct Demo {
    island: Island,
    light: bool,
}
impl eframe::App for Demo {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let theme = if self.light {
            Theme::light()
        } else {
            Theme::default()
        };
        theme.apply(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(120.0);
            theme.card(ui, |ui| {
                ui.heading("Hruit UI");
                theme.toggle(ui, "Light mode", &mut self.light);
                if theme.button(ui, "Test notification").clicked() {
                    self.island.notify(ctx, "New notification");
                }
            });
        });
        self.island.show(ctx, theme);
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hruit UI",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(Demo::default()))),
    )
}
