//! Stateless action widgets; the caller owns application commands.
use crate::{
    egui,
    icons::{self, Icon},
};
pub struct Action<'a> {
    id: egui::Id,
    label: &'a str,
    icon: Option<Icon>,
    hint: &'a str,
    shortcut: Option<&'a str>,
    enabled: bool,
    selected: bool,
}
impl<'a> Action<'a> {
    pub fn new(id: impl std::hash::Hash, label: &'a str) -> Self {
        Self {
            id: egui::Id::new(id),
            label,
            icon: None,
            hint: label,
            shortcut: None,
            enabled: true,
            selected: false,
        }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        ui.push_id(self.id, |ui| {
            ui.add_enabled_ui(self.enabled, |ui| {
                if let Some(icon) = self.icon {
                    icons::button(ui, icon, self.label, self.selected)
                } else {
                    ui.add(egui::Button::new(self.label).selected(self.selected))
                }
            })
            .inner
            .on_hover_text(self.hint)
        })
        .inner
    }
    pub fn compact(self, ui: &mut egui::Ui) -> egui::Response {
        ui.push_id(self.id, |ui| {
            ui.add_enabled_ui(self.enabled, |ui| {
                icons::compact(
                    ui,
                    self.icon.unwrap_or(Icon::Object),
                    self.hint,
                    self.selected,
                )
            })
            .inner
        })
        .inner
    }
    pub fn menu(self, ui: &mut egui::Ui) -> egui::Response {
        ui.push_id(self.id, |ui| {
            let mut button = egui::Button::new(self.label).selected(self.selected);
            if let Some(shortcut) = self.shortcut {
                button = button.shortcut_text(shortcut);
            }
            ui.add_enabled(self.enabled, button)
                .on_hover_text(self.hint)
        })
        .inner
    }
}
/// Returns false while a text widget owns keyboard focus.
pub fn consume_shortcut(ctx: &egui::Context, shortcut: egui::KeyboardShortcut) -> bool {
    !ctx.wants_keyboard_input() && ctx.input_mut(|input| input.consume_shortcut(&shortcut))
}
