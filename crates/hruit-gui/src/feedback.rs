//! Bounded transient feedback; schedules repaint only when a notice expires.
use crate::egui;
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Success,
    Error,
}
struct Notice {
    id: u64,
    message: String,
    kind: NoticeKind,
    expires: Instant,
}
#[derive(Default)]
pub struct Notifications {
    items: VecDeque<Notice>,
    next_id: u64,
}
impl Notifications {
    pub fn push(&mut self, kind: NoticeKind, message: impl Into<String>) {
        self.push_for(kind, message, Duration::from_secs(4));
    }
    pub fn push_for(&mut self, kind: NoticeKind, message: impl Into<String>, duration: Duration) {
        if self.items.len() == 6 {
            self.items.pop_front();
        }
        self.next_id = self.next_id.wrapping_add(1);
        self.items.push_back(Notice {
            id: self.next_id,
            message: message.into(),
            kind,
            expires: Instant::now() + duration.min(Duration::from_secs(60)),
        });
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn show(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.items.retain(|item| item.expires > now);
        if self.items.is_empty() {
            return;
        }
        let mut dismiss = None;
        egui::Area::new(egui::Id::new("hruit_notifications"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16., -36.))
            .show(ctx, |ui| {
                ui.set_max_width(320.);
                for item in &self.items {
                    ui.push_id(item.id, |ui| {
                        egui::Frame::group(ui.style())
                            .fill(ui.visuals().window_fill)
                            .show(ui, |ui| {
                                let color = match item.kind {
                                    NoticeKind::Info => egui::Color32::LIGHT_BLUE,
                                    NoticeKind::Success => egui::Color32::LIGHT_GREEN,
                                    NoticeKind::Error => egui::Color32::LIGHT_RED,
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.colored_label(color, &item.message);
                                    if ui.small_button("Dismiss").clicked() {
                                        dismiss = Some(item.id);
                                    }
                                });
                            })
                    });
                }
            });
        if let Some(id) = dismiss {
            self.items.retain(|item| item.id != id);
        }
        if let Some(next) = self.items.iter().map(|item| item.expires).min() {
            ctx.request_repaint_after(next.saturating_duration_since(now));
        }
    }
}
