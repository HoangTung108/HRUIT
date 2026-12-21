//! Shared flat theme for editor and applications.
use crate::egui;
pub fn apply_flat(ctx: &egui::Context) {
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
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(52, 55, 59);
    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(65, 68, 72);
    visuals.selection.bg_fill = egui::Color32::from_rgb(48, 69, 91);
    visuals.selection.stroke.width = 0.;
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::ZERO;
        widget.bg_stroke = egui::Stroke::NONE;
        widget.expansion = 0.;
    }
    visuals.widgets.active.fg_stroke =
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(190, 240, 219));
    ctx.set_visuals(visuals);
    let mut style = (*ctx.style()).clone();
    style.spacing.button_padding = egui::vec2(8., 4.);
    style.spacing.item_spacing = egui::vec2(4., 6.);
    style.spacing.interact_size.y = 26.;
    ctx.set_style(style);
}
