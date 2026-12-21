//! Movable, viewport-constrained toolbars with a translucent background.
use crate::egui;
pub fn floating_tools<R>(
    ctx: &egui::Context,
    id: impl std::hash::Hash,
    viewport: egui::Rect,
    offset: &mut egui::Vec2,
    max_width: f32,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let result = egui::Area::new(egui::Id::new(id))
        .default_size(egui::vec2(max_width, 68.))
        .order(egui::Order::Foreground)
        .movable(false)
        .fixed_pos(viewport.min + *offset)
        .constrain_to(viewport)
        .show(ctx, |ui| {
            ui.set_max_width((viewport.width() - 24.).max(80.).min(max_width.max(80.)));
            ui.spacing_mut().item_spacing = egui::vec2(2., 2.);
            egui::Frame::NONE
                .fill(egui::Color32::from_rgba_unmultiplied(22, 25, 29, 120))
                .inner_margin(4.)
                .show(ui, |ui| {
                    let (grip, handle) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 12.),
                        egui::Sense::drag(),
                    );
                    let handle = handle
                        .on_hover_text("Drag to move Tools")
                        .on_hover_cursor(egui::CursorIcon::Grab);
                    for x in 0..6 {
                        ui.painter().circle_filled(
                            egui::pos2(grip.center().x - 10. + x as f32 * 4., grip.center().y),
                            1.,
                            egui::Color32::GRAY,
                        );
                    }
                    if handle.dragged() {
                        *offset += ui.input(|input| input.pointer.delta());
                    }
                    content(ui)
                })
                .inner
        });
    let size = result.response.rect.size();
    offset.x = offset.x.clamp(0., (viewport.width() - size.x).max(0.));
    offset.y = offset.y.clamp(0., (viewport.height() - size.y).max(0.));
    result
}
