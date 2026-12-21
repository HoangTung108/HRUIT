//! Typed tabs with stable IDs, disabled states and a compact selection marker.
use crate::egui;
pub struct Tab<'a, T> {
    pub value: T,
    pub label: &'a str,
    pub enabled: bool,
}
impl<'a, T> Tab<'a, T> {
    pub fn new(value: T, label: &'a str) -> Self {
        Self {
            value,
            label,
            enabled: true,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}
pub fn tab_bar<T: Clone + PartialEq>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    selected: &mut T,
    tabs: &[Tab<'_, T>],
) -> bool {
    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            let mut changed = false;
            for (index, tab) in tabs.iter().enumerate() {
                let active = *selected == tab.value;
                let response = ui
                    .push_id(index, |ui| {
                        ui.add_enabled(tab.enabled, egui::Button::new(tab.label))
                    })
                    .inner;
                if active {
                    let y = response.rect.bottom();
                    ui.painter().line_segment(
                        [
                            egui::pos2(response.rect.left() + 4., y),
                            egui::pos2(response.rect.right() - 4., y),
                        ],
                        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(104, 172, 226)),
                    );
                }
                if response.clicked() && !active {
                    *selected = tab.value.clone();
                    changed = true;
                }
            }
            changed
        })
        .inner
    })
    .inner
}
