use hruit_gui::{
    actions::{consume_shortcut, Action},
    egui,
    feedback::{NoticeKind, Notifications},
    tabs::{self, Tab},
    theme::GuiTheme,
};

#[test]
fn theme_is_cached_and_reduced_motion_is_applied_without_invalid_metrics() {
    let ctx = egui::Context::default();
    let mut theme = GuiTheme::default();
    assert_eq!(theme.apply(&ctx), Ok(true));
    assert_eq!(theme.apply(&ctx), Ok(false));
    theme.motion.reduced = true;
    assert_eq!(theme.apply(&ctx), Ok(true));
    assert_eq!(ctx.style().animation_time, 0.);
    theme.metrics.icon_size = f32::NAN;
    assert!(theme.apply(&ctx).is_err());
    assert!(GuiTheme::current(&ctx).motion.reduced);
}

fn render(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    selected: &mut usize,
    clicks: &mut usize,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800., 400.),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            let _ = GuiTheme::default().apply(ctx);
            egui::CentralPanel::default().show(ctx, |ui| {
                tabs::tab_bar(
                    ui,
                    "tabs",
                    selected,
                    &[
                        Tab::new(0, "Scene"),
                        Tab::new(1, "Game"),
                        Tab::new(2, "Unavailable").enabled(false),
                    ],
                );
                if Action::new("disabled", "Disabled action")
                    .enabled(false)
                    .show(ui)
                    .clicked()
                {
                    *clicks += 1;
                }
            });
        },
    )
}
fn text_center(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            _ => None,
        })
        .expect("widget text must be painted")
}
fn click(ctx: &egui::Context, pos: egui::Pos2, selected: &mut usize, clicks: &mut usize) {
    for pressed in [true, false] {
        let _ = render(
            ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            selected,
            clicks,
        );
    }
}
#[test]
fn typed_tabs_and_disabled_actions_obey_pointer_input() {
    let ctx = egui::Context::default();
    let mut selected = 0;
    let mut clicks = 0;
    let out = render(&ctx, vec![], &mut selected, &mut clicks);
    click(
        &ctx,
        text_center(&out, "Unavailable"),
        &mut selected,
        &mut clicks,
    );
    assert_eq!(selected, 0);
    click(&ctx, text_center(&out, "Game"), &mut selected, &mut clicks);
    assert_eq!(selected, 1);
    click(
        &ctx,
        text_center(&out, "Disabled action"),
        &mut selected,
        &mut clicks,
    );
    assert_eq!(clicks, 0);
}
#[test]
fn shortcut_does_not_steal_keyboard_input_from_text_fields() {
    let ctx = egui::Context::default();
    let mut text = String::new();
    let focus = egui::Id::new("text_field");
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(egui::TextEdit::singleline(&mut text).id(focus))
                .request_focus();
        });
    });
    let shortcut = egui::KeyboardShortcut::new(egui::Modifiers::CTRL, egui::Key::Z);
    let mut consumed = true;
    let _ = ctx.run(
        egui::RawInput {
            modifiers: egui::Modifiers::CTRL,
            events: vec![egui::Event::Key {
                key: egui::Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::CTRL,
            }],
            ..Default::default()
        },
        |ctx| {
            consumed = consume_shortcut(ctx, shortcut);
        },
    );
    assert!(!consumed);
}
#[test]
fn notifications_are_bounded_and_expired_items_are_removed() {
    let mut notifications = Notifications::default();
    for i in 0..30 {
        notifications.push(NoticeKind::Info, format!("notice {i}"));
    }
    assert_eq!(notifications.len(), 6);
    let mut expired = Notifications::default();
    expired.push_for(NoticeKind::Success, "done", std::time::Duration::ZERO);
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| expired.show(ctx));
    assert!(expired.is_empty());
}
