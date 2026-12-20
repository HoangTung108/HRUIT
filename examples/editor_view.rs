use hruit::{editor::EditorCamera, egui, graphics::Vec3};

#[derive(Default)]
struct EditorView {
    camera: EditorCamera,
}
impl eframe::App for EditorView {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hruit 3D Editor View");
            ui.label("Drag to orbit • mouse wheel to zoom • Unity-style perspective camera");
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(760.0, 520.0), egui::Sense::drag());
            if response.dragged() {
                let delta = response.drag_delta();
                self.camera.orbit(-delta.x * 0.01, -delta.y * 0.01);
            }
            let scroll = ui.input(|input| input.raw_scroll_delta.y);
            if scroll != 0.0 {
                self.camera.zoom(scroll.signum());
            }
            draw_grid(ui, rect, self.camera);
            draw_cube(ui, rect, self.camera);
            ui.label(format!(
                "camera = ({:.2}, {:.2}, {:.2}) | distance = {:.2}",
                self.camera.position().x,
                self.camera.position().y,
                self.camera.position().z,
                self.camera.distance
            ));
        });
    }
}
fn project(point: Vec3, camera: EditorCamera, rect: egui::Rect) -> egui::Pos2 {
    let pos = camera.position();
    let dx = point.x - pos.x;
    let dy = point.y - pos.y;
    let dz = point.z - pos.z;
    let depth = (dx * dx + dy * dy + dz * dz).sqrt().max(0.1);
    egui::pos2(
        rect.center().x + dx / depth * 220.0,
        rect.center().y - dy / depth * 220.0,
    )
}
fn draw_grid(ui: &mut egui::Ui, rect: egui::Rect, camera: EditorCamera) {
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(14, 18, 28));
    for i in -10..=10 {
        let a = project(Vec3::new(i as f32, 0.0, -10.0), camera, rect);
        let b = project(Vec3::new(i as f32, 0.0, 10.0), camera, rect);
        painter.line_segment(
            [a, b],
            egui::Stroke::new(1.0_f32, egui::Color32::from_gray(45)),
        );
        let c = project(Vec3::new(-10.0, 0.0, i as f32), camera, rect);
        let d = project(Vec3::new(10.0, 0.0, i as f32), camera, rect);
        painter.line_segment(
            [c, d],
            egui::Stroke::new(1.0_f32, egui::Color32::from_gray(45)),
        );
    }
}
fn draw_cube(ui: &mut egui::Ui, rect: egui::Rect, camera: EditorCamera) {
    let painter = ui.painter();
    let points = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let projected: Vec<_> = points
        .iter()
        .map(|p| project(Vec3::new(p[0], p[1] + 1.0, p[2]), camera, rect))
        .collect();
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
        painter.line_segment(
            [projected[a], projected[b]],
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(90, 210, 255)),
        );
    }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hruit 3D Editor View",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(EditorView::default()))),
    )
}
