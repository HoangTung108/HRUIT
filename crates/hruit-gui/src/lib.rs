//! Reusable GUI for Hruit editors and applications.
pub use egui;
pub mod actions;
pub mod feedback;
pub mod icons;
pub mod inspector;
pub mod overlay;
pub mod panels;
pub mod tabs;
pub mod theme;

/// Common APIs for application and editor screens.
pub mod prelude {
    pub use crate::{
        actions::Action,
        egui,
        feedback::{NoticeKind, Notifications},
        icons::{self, Icon},
        inspector::{component_section, PropertyGrid},
        panels::{empty_state, panel_header, search_field},
        tabs::{tab_bar, Tab},
        theme::{GuiTheme, Metrics, Motion, Palette},
    };
}
#[cfg(feature = "desktop")]
pub use eframe as desktop;
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub border: Color32,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            surface: Color32::from_rgb(24, 26, 32),
            text: Color32::WHITE,
            muted: Color32::from_gray(160),
            accent: Color32::from_rgb(85, 160, 255),
            border: Color32::from_gray(55),
        }
    }
}
impl Theme {
    pub fn light() -> Self {
        Self {
            surface: Color32::from_gray(245),
            text: Color32::from_gray(20),
            muted: Color32::from_gray(100),
            accent: Color32::from_rgb(35, 110, 220),
            border: Color32::from_gray(210),
        }
    }
    pub fn apply(self, ctx: &egui::Context) {
        theme::GuiTheme::invalidate(ctx);
        let mut v = if self.surface.r() > 128 {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        v.panel_fill = self.surface;
        v.override_text_color = Some(self.text);
        v.selection.bg_fill = self.accent;
        ctx.set_visuals(v);
    }
    pub fn card<R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        Frame::new()
            .fill(self.surface)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(0)
            .inner_margin(Margin::same(14))
            .show(ui, content)
    }
    pub fn button(self, ui: &mut Ui, label: &str) -> egui::Response {
        ui.add(
            egui::Button::new(RichText::new(label).color(Color32::WHITE))
                .fill(self.accent)
                .corner_radius(0)
                .min_size(Vec2::new(80.0, 34.0)),
        )
    }
    pub fn toggle(self, ui: &mut Ui, label: &str, value: &mut bool) -> egui::Response {
        ui.horizontal(|ui| {
            ui.label(label);
            let (rect, mut response) =
                ui.allocate_exact_size(Vec2::new(42.0, 24.0), Sense::click());
            if response.clicked() {
                *value = !*value;
                response.mark_changed();
            }
            let t = ui.ctx().animate_bool(response.id, *value);
            ui.painter()
                .rect_filled(rect, 12, if *value { self.accent } else { self.border });
            ui.painter().circle_filled(
                egui::pos2(
                    egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t),
                    rect.center().y,
                ),
                9.0,
                Color32::WHITE,
            );
            response
        })
        .inner
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandMode {
    Micro,
    Mini,
    Expanded,
}
impl IslandMode {
    fn size(self) -> Vec2 {
        match self {
            Self::Micro => Vec2::new(100.0, 32.0),
            Self::Mini => Vec2::new(230.0, 42.0),
            Self::Expanded => Vec2::new(360.0, 100.0),
        }
    }
}
pub struct Island {
    pub mode: IslandMode,
    pub title: String,
    pub subtitle: String,
    notice: Option<(String, f64)>,
    size: Vec2,
}
impl Default for Island {
    fn default() -> Self {
        Self {
            mode: IslandMode::Mini,
            title: "Hruit".into(),
            subtitle: "Ready".into(),
            notice: None,
            size: IslandMode::Mini.size(),
        }
    }
}
impl Island {
    pub fn notify(&mut self, ctx: &egui::Context, message: impl Into<String>) {
        self.notice = Some((message.into(), ctx.input(|i| i.time) + 3.0));
        ctx.request_repaint();
    }
    pub fn show(&mut self, ctx: &egui::Context, theme: Theme) {
        let (now, dt) = ctx.input(|i| (i.time, i.stable_dt));
        if let Some((_, end)) = &self.notice {
            if now >= *end {
                self.notice = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(*end - now));
            }
        }
        let target = self.mode.size();
        let delta = target - self.size;
        if delta.length() > 0.25 {
            self.size += delta * (1.0 - (-18.0 * dt.clamp(0.0, 0.1)).exp());
            ctx.request_repaint();
        } else {
            self.size = target;
        }
        egui::Area::new(egui::Id::new("hruit_island"))
            .anchor(egui::Align2::CENTER_TOP, Vec2::ZERO)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 18,
                        se: 18,
                    },
                    theme.surface,
                );
                let painter = ui.painter().with_clip_rect(rect.shrink(4.0));
                let title = self
                    .notice
                    .as_ref()
                    .map(|n| n.0.as_str())
                    .unwrap_or(&self.title);
                painter.text(
                    rect.center()
                        + Vec2::new(
                            0.0,
                            if self.mode == IslandMode::Expanded {
                                -12.0
                            } else {
                                0.0
                            },
                        ),
                    egui::Align2::CENTER_CENTER,
                    title,
                    egui::FontId::proportional(14.0),
                    theme.text,
                );
                if self.mode == IslandMode::Expanded && self.notice.is_none() {
                    painter.text(
                        rect.center() + Vec2::new(0.0, 12.0),
                        egui::Align2::CENTER_CENTER,
                        &self.subtitle,
                        egui::FontId::proportional(12.0),
                        theme.muted,
                    );
                }
                if response.clicked() {
                    self.mode = match self.mode {
                        IslandMode::Micro => IslandMode::Mini,
                        IslandMode::Mini => IslandMode::Expanded,
                        IslandMode::Expanded => IslandMode::Micro,
                    };
                    ctx.request_repaint();
                }
            });
    }
}
