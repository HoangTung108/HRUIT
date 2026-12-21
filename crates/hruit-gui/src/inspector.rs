//! Component sections and axis-aligned numeric property rows.
use crate::egui;
pub fn component_section(ui: &mut egui::Ui, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(8.)
        .fill(egui::Color32::from_rgb(38, 41, 45))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(egui::RichText::new(title).strong())
                .default_open(true)
                .show(ui, content);
        });
    ui.add_space(4.);
}
pub fn vector_fields(ui: &mut egui::Ui, values: &mut [f32; 3], positive: bool) -> bool {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        let width = ((ui.available_width() - 12.) / 3.).max(36.);
        let mut changed = false;
        for (axis, value) in ["X ", "Y ", "Z "].into_iter().zip(values.iter_mut()) {
            let mut widget = egui::DragValue::new(value)
                .prefix(axis)
                .speed(0.05)
                .min_decimals(2);
            if positive {
                widget = widget.range(0.0001..=1_000_000.);
            }
            changed |= ui.add_sized([width, 22.], widget).changed();
        }
        changed
    })
    .inner
}
