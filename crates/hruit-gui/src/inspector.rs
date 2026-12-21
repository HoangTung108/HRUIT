//! Component sections and axis-aligned numeric property rows.
use crate::egui;
pub fn component_section(ui: &mut egui::Ui, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(8.)
        .fill(crate::theme::GuiTheme::current(ui.ctx()).palette.raised)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(egui::RichText::new(title).strong())
                .default_open(true)
                .show(ui, content);
        });
    ui.add_space(4.);
}

/// A scoped two-column property editor. Each field returns whether it changed.
pub struct PropertyGrid<'a> {
    ui: &'a mut egui::Ui,
}
impl PropertyGrid<'_> {
    pub fn show<R>(
        ui: &mut egui::Ui,
        id: impl std::hash::Hash,
        content: impl FnOnce(&mut PropertyGrid<'_>) -> R,
    ) -> R {
        egui::Grid::new(id)
            .num_columns(2)
            .spacing([8., 6.])
            .show(ui, |ui| content(&mut PropertyGrid { ui }))
            .inner
    }
    pub fn vector3(&mut self, label: &str, values: &mut [f32; 3], positive: bool) -> bool {
        self.ui.label(label);
        let changed = vector_fields(self.ui, values, positive);
        self.ui.end_row();
        changed
    }
    pub fn number(
        &mut self,
        label: &str,
        value: &mut f32,
        range: std::ops::RangeInclusive<f32>,
        speed: f64,
    ) -> bool {
        self.ui.label(label);
        let changed = self
            .ui
            .add(egui::DragValue::new(value).range(range).speed(speed))
            .changed();
        self.ui.end_row();
        changed
    }
    pub fn toggle(&mut self, label: &str, value: &mut bool) -> bool {
        self.ui.label(label);
        let changed = self.ui.checkbox(value, "").changed();
        self.ui.end_row();
        changed
    }
    pub fn text(&mut self, label: &str, value: &mut String) -> bool {
        self.ui.label(label);
        let changed = self.ui.text_edit_singleline(value).changed();
        self.ui.end_row();
        changed
    }
    pub fn read_only(&mut self, label: &str, value: impl Into<egui::WidgetText>) {
        self.ui.label(label);
        self.ui.label(value);
        self.ui.end_row();
    }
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
