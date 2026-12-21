//! Shared headers, search fields and empty states for docked panels.
use crate::{
    egui,
    icons::{self, Icon},
};
pub fn panel_header(ui: &mut egui::Ui, title: &str, count: Option<usize>) {
    ui.horizontal(|ui| {
        ui.strong(title);
        if let Some(count) = count {
            ui.colored_label(
                crate::theme::GuiTheme::current(ui.ctx()).palette.muted,
                count.to_string(),
            );
        }
    });
    ui.separator();
}
pub fn empty_state(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.add_space(12.);
    ui.strong(title);
    ui.add_space(4.);
    ui.colored_label(
        crate::theme::GuiTheme::current(ui.ctx()).palette.muted,
        description,
    );
}
pub fn search_field(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    value: &mut String,
    hint: &str,
) -> egui::Response {
    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            let mut response = ui.add(
                egui::TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width((ui.available_width() - 28.).max(40.)),
            );
            if ui
                .add_enabled_ui(!value.is_empty(), |ui| {
                    icons::compact(ui, Icon::Delete, "Clear search", false)
                })
                .inner
                .clicked()
            {
                value.clear();
                response.mark_changed();
            }
            response
        })
        .inner
    })
    .inner
}
pub fn status_bar<R>(
    ctx: &egui::Context,
    id: impl Into<egui::Id>,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    egui::TopBottomPanel::bottom(id)
        .exact_height(24.)
        .show(ctx, |ui| ui.horizontal(content).inner)
}
