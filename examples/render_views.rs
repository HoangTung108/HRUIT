use hruit::{
    egui,
    graphics::{Color, Mat4, RenderQueue, Vec2},
    renderer::{Camera2d, Camera3d, NullRenderer, RenderPipeline, View, Viewport},
};
use std::time::Instant;

struct RenderViews {
    pipeline: RenderPipeline<NullRenderer>,
    started: Instant,
    angle: f32,
}
impl Default for RenderViews {
    fn default() -> Self {
        Self {
            pipeline: RenderPipeline::new(NullRenderer::default()),
            started: Instant::now(),
            angle: 0.0,
        }
    }
}
impl eframe::App for RenderViews {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dt = ctx.input(|input| input.stable_dt).max(0.001);
        self.angle += dt;
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        let mut queue = RenderQueue::new();
        queue.sprite(
            None,
            Mat4::IDENTITY,
            Vec2::new(128.0, 128.0),
            Color::WHITE,
            0,
        );
        queue.mesh_2d(Default::default(), 4, 6, 1);
        queue.mesh_3d(Default::default(), 8, 36, Mat4::IDENTITY, 3.0);
        let source = queue.finish();
        let two_d = self.pipeline.render(
            View::TwoD(Camera2d {
                viewport: Viewport::new(640, 360),
                ..Default::default()
            }),
            &source,
        );
        let three_d = self.pipeline.render(
            View::ThreeD(Camera3d {
                viewport: Viewport::new(640, 360),
                ..Default::default()
            }),
            &source,
        );
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hruit Render Views");
            ui.label(format!(
                "runtime {:.1}s | frame {} | 2D commands {} | 3D commands {}",
                self.started.elapsed().as_secs_f32(),
                three_d.number,
                two_d.command_count(),
                three_d.command_count()
            ));
            ui.columns(2, |columns| {
                draw_2d(&mut columns[0], self.angle);
                draw_3d(&mut columns[1], self.angle);
            });
        });
    }
}
fn draw_2d(ui: &mut egui::Ui, time: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(320.0, 240.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(18, 24, 36));
    for x in 0..9 {
        let px = rect.left() + x as f32 * 40.0;
        painter.line_segment(
            [egui::pos2(px, rect.top()), egui::pos2(px, rect.bottom())],
            egui::Stroke::new(1.0_f32, egui::Color32::from_gray(45)),
        );
    }
    for y in 0..7 {
        let py = rect.top() + y as f32 * 40.0;
        painter.line_segment(
            [egui::pos2(rect.left(), py), egui::pos2(rect.right(), py)],
            egui::Stroke::new(1.0_f32, egui::Color32::from_gray(45)),
        );
    }
    painter.circle_filled(
        rect.center() + egui::vec2(time.cos() * 60.0, time.sin() * 40.0),
        22.0,
        egui::Color32::from_rgb(70, 160, 255),
    );
    ui.label("2D orthographic view");
}
fn draw_3d(ui: &mut egui::Ui, time: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(320.0, 240.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(12, 16, 28));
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
        .map(|p| {
            let x = p[0] * time.cos() - p[2] * time.sin();
            let z = p[0] * time.sin() + p[2] * time.cos() + 4.0;
            egui::pos2(
                rect.center().x + x / z * 180.0,
                rect.center().y - p[1] / z * 180.0,
            )
        })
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
            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(100, 230, 160)),
        );
    }
    ui.label("3D perspective view");
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hruit Render Views",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(RenderViews::default()))),
    )
}
