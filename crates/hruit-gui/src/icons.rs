//! Resolution-independent editor icons; no external fonts or textures.
use crate::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy)]
pub enum Icon {
    Move,
    Rotate,
    Scale,
    Folder,
    File,
    Cube,
    Camera,
    Light,
    Object,
    Delete,
    Focus,
    Play,
    Pause,
    Stop,
    Source,
    Refresh,
    Up,
    Reveal,
    NewFolder,
    Impulse,
}

pub fn compact(ui: &mut egui::Ui, icon: Icon, hint: &str, selected: bool) -> egui::Response {
    let theme = crate::theme::GuiTheme::current(ui.ctx());
    let size = theme.metrics.icon_size;
    let response = ui.add_sized(
        [size, size],
        egui::Button::new("")
            .selected(selected)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    );
    let duration = if theme.motion.reduced {
        0.
    } else {
        theme.motion.seconds
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), duration);
    let base = ui.visuals().widgets.hovered.weak_bg_fill;
    let fill = if selected {
        ui.visuals().selection.bg_fill
    } else {
        Color32::from_rgba_unmultiplied(
            base.r(),
            base.g(),
            base.b(),
            (f32::from(base.a()) * hover).round() as u8,
        )
    };
    ui.painter().rect_filled(response.rect, 0., fill);
    paint(
        ui.painter(),
        Rect::from_center_size(response.rect.center(), Vec2::splat(size * 0.625)),
        icon,
        ui.style().interact(&response).fg_stroke.color,
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), hint));
    response.on_hover_text(hint)
}

pub fn entry(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::SelectableLabel, ui.is_enabled(), label)
    });
    if selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            0.,
            if selected {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().widgets.hovered.weak_bg_fill
            },
        );
    }
    let color = ui.style().interact(&response).fg_stroke.color;
    paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 10., rect.center().y),
            Vec2::splat(14.),
        ),
        icon,
        color,
    );
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.text(
        Pos2::new(rect.left() + 23., rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.),
        color,
    );
    response
}

pub fn app_icon() -> egui::IconData {
    let mut rgba = vec![0; 32 * 32 * 4];
    for y in 0..32 {
        for x in 0..32 {
            let inside = (2..30).contains(&x) && (2..30).contains(&y);
            let letter = (8..24).contains(&y)
                && ((8..11).contains(&x)
                    || (21..24).contains(&x)
                    || ((14..18).contains(&y) && (8..24).contains(&x)));
            let color = if letter {
                [176, 240, 215, 255]
            } else if inside {
                [28, 48, 45, 255]
            } else {
                [0, 0, 0, 0]
            };
            rgba[(y * 32 + x) * 4..(y * 32 + x + 1) * 4].copy_from_slice(&color);
        }
    }
    egui::IconData {
        rgba,
        width: 32,
        height: 32,
    }
}

pub fn button(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let response = ui.add(egui::Button::new(format!("     {label}")).selected(selected));
    let rect = Rect::from_center_size(
        Pos2::new(response.rect.left() + 14., response.rect.center().y),
        Vec2::splat(16.),
    );
    paint(
        ui.painter(),
        rect,
        icon,
        ui.style().interact(&response).fg_stroke.color,
    );
    response
}

pub fn paint(p: &egui::Painter, r: Rect, icon: Icon, color: Color32) {
    let point = |x: f32, y: f32| Pos2::new(r.left() + x * r.width(), r.top() + y * r.height());
    let stroke = Stroke::new(1.4_f32, color);
    let line = |a, b| {
        p.line_segment([a, b], stroke);
    };
    match icon {
        Icon::Source => {
            line(point(0.35, 0.2), point(0.05, 0.5));
            line(point(0.05, 0.5), point(0.35, 0.8));
            line(point(0.65, 0.2), point(0.95, 0.5));
            line(point(0.95, 0.5), point(0.65, 0.8));
            line(point(0.58, 0.1), point(0.42, 0.9));
        }
        Icon::Refresh => {
            p.circle_stroke(r.center(), r.width() * 0.33, stroke);
            p.arrow(point(0.8, 0.1), point(0.8, 0.45) - point(0.8, 0.1), stroke);
        }
        Icon::Up => {
            p.arrow(point(0.5, 0.9), point(0.5, 0.1) - point(0.5, 0.9), stroke);
        }
        Icon::Reveal => {
            p.rect_stroke(
                Rect::from_min_max(point(0.1, 0.35), point(0.65, 0.9)),
                0.,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.arrow(point(0.4, 0.6), point(0.95, 0.05) - point(0.4, 0.6), stroke);
        }
        Icon::NewFolder => {
            paint(p, r, Icon::Folder, color);
            line(point(0.55, 0.5), point(0.55, 0.8));
            line(point(0.4, 0.65), point(0.7, 0.65));
        }
        Icon::Impulse => {
            p.arrow(
                point(0.15, 0.85),
                point(0.85, 0.15) - point(0.15, 0.85),
                stroke,
            );
        }
        Icon::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![point(0.2, 0.1), point(0.9, 0.5), point(0.2, 0.9)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            for x in [0.2, 0.6] {
                p.rect_filled(
                    Rect::from_min_max(point(x, 0.15), point(x + 0.2, 0.85)),
                    0.,
                    color,
                );
            }
        }
        Icon::Stop => {
            p.rect_filled(r.shrink(3.), 1., color);
        }
        Icon::Move => {
            for (x, y) in [(0.1, 0.5), (0.9, 0.5), (0.5, 0.1), (0.5, 0.9)] {
                p.arrow(r.center(), point(x, y) - r.center(), stroke);
            }
        }
        Icon::Rotate => {
            p.circle_stroke(r.center(), r.width() * 0.34, stroke);
            p.arrow(point(0.75, 0.15), egui::vec2(0., r.height() * 0.3), stroke);
        }
        Icon::Scale => {
            p.rect_stroke(r.shrink(4.), 0., stroke, egui::StrokeKind::Inside);
            p.arrow(point(0.5, 0.5), point(0.95, 0.05) - r.center(), stroke);
        }
        Icon::Folder => {
            p.add(egui::Shape::closed_line(
                vec![
                    point(0.05, 0.25),
                    point(0.4, 0.25),
                    point(0.5, 0.4),
                    point(0.95, 0.4),
                    point(0.95, 0.9),
                    point(0.05, 0.9),
                ],
                stroke,
            ));
        }
        Icon::Cube => {
            p.add(egui::Shape::closed_line(
                vec![
                    point(0.5, 0.05),
                    point(0.95, 0.3),
                    point(0.95, 0.75),
                    point(0.5, 0.95),
                    point(0.05, 0.75),
                    point(0.05, 0.3),
                ],
                stroke,
            ));
            line(point(0.05, 0.3), point(0.5, 0.55));
            line(point(0.95, 0.3), point(0.5, 0.55));
            line(point(0.5, 0.55), point(0.5, 0.95));
        }
        Icon::Camera => {
            p.rect_stroke(
                Rect::from_min_max(point(0.05, 0.25), point(0.65, 0.8)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.add(egui::Shape::closed_line(
                vec![
                    point(0.65, 0.4),
                    point(0.95, 0.2),
                    point(0.95, 0.85),
                    point(0.65, 0.65),
                ],
                stroke,
            ));
        }
        Icon::Light => {
            p.circle_stroke(r.center(), r.width() * 0.2, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.;
                let d = egui::vec2(a.cos(), a.sin());
                line(
                    r.center() + d * r.width() * 0.32,
                    r.center() + d * r.width() * 0.48,
                );
            }
        }
        Icon::Delete => {
            line(point(0.1, 0.2), point(0.9, 0.2));
            line(point(0.35, 0.05), point(0.65, 0.05));
            p.rect_stroke(
                Rect::from_min_max(point(0.25, 0.3), point(0.75, 0.95)),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Focus => {
            p.rect_stroke(r.shrink(2.), 2., stroke, egui::StrokeKind::Inside);
            p.circle_stroke(r.center(), 2., stroke);
        }
        Icon::Object | Icon::File => {
            p.rect_stroke(r.shrink(2.), 1., stroke, egui::StrokeKind::Inside);
            line(point(0.3, 0.4), point(0.7, 0.4));
            line(point(0.3, 0.65), point(0.7, 0.65));
        }
    }
}
