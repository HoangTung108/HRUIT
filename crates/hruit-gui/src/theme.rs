//! Shared flat theme for editor and applications.
use crate::egui;
fn apply_base(ctx: &egui::Context) {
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

/// Shared design tokens for an application. Applying an unchanged theme is a no-op.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub surface: egui::Color32,
    pub raised: egui::Color32,
    pub text: egui::Color32,
    pub muted: egui::Color32,
    pub accent: egui::Color32,
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            surface: egui::Color32::from_rgb(28, 32, 37),
            raised: egui::Color32::from_rgb(38, 41, 45),
            text: egui::Color32::from_rgb(229, 233, 237),
            muted: egui::Color32::from_rgb(140, 151, 163),
            accent: egui::Color32::from_rgb(48, 69, 91),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub control_height: f32,
    pub icon_size: f32,
    pub gap: f32,
}
impl Default for Metrics {
    fn default() -> Self {
        Self {
            control_height: 26.,
            icon_size: 24.,
            gap: 4.,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub seconds: f32,
    pub reduced: bool,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            seconds: 0.12,
            reduced: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuiTheme {
    pub palette: Palette,
    pub metrics: Metrics,
    pub motion: Motion,
}
impl GuiTheme {
    fn key() -> egui::Id {
        egui::Id::new("hruit_gui_theme")
    }
    pub fn current(ctx: &egui::Context) -> Self {
        ctx.data_mut(|data| data.get_temp::<Self>(Self::key()))
            .unwrap_or_default()
    }
    pub fn invalidate(ctx: &egui::Context) {
        ctx.data_mut(|data| data.remove::<Self>(Self::key()));
    }
    pub fn apply(self, ctx: &egui::Context) -> Result<bool, &'static str> {
        if !self.metrics.control_height.is_finite()
            || !(18.0..=48.).contains(&self.metrics.control_height)
            || !self.metrics.icon_size.is_finite()
            || !(16.0..=48.).contains(&self.metrics.icon_size)
            || !self.metrics.gap.is_finite()
            || !(0.0..=24.).contains(&self.metrics.gap)
            || !self.motion.seconds.is_finite()
            || !(0.0..=0.5).contains(&self.motion.seconds)
        {
            return Err("Invalid GUI metrics or motion duration");
        }
        if ctx.data_mut(|data| data.get_temp::<Self>(Self::key())) == Some(self) {
            return Ok(false);
        }
        apply_base(ctx);
        ctx.style_mut(|style| {
            style.visuals.panel_fill = self.palette.surface;
            style.visuals.window_fill = self.palette.surface;
            style.visuals.faint_bg_color = self.palette.raised;
            style.visuals.selection.bg_fill = self.palette.accent;
            style.visuals.override_text_color = Some(self.palette.text);
            style.spacing.interact_size.y = self.metrics.control_height;
            style.spacing.item_spacing.x = self.metrics.gap;
            style.animation_time = if self.motion.reduced {
                0.
            } else {
                self.motion.seconds
            };
        });
        ctx.data_mut(|data| data.insert_temp(Self::key(), self));
        Ok(true)
    }
}
pub fn apply_flat(ctx: &egui::Context) {
    let _ = GuiTheme::default().apply(ctx);
}
