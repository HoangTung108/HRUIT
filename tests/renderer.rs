use hruit::{
    graphics::{Color, DrawCommand, Mat4, RenderQueue, Vec2},
    renderer::{Camera2d, NullRenderer, RenderPipeline, View, Viewport},
};

#[test]
fn pipeline_creates_ordered_2d_view_passes() {
    let mut queue = RenderQueue::new();
    queue.sprite(None, Mat4::IDENTITY, Vec2::new(10.0, 10.0), Color::WHITE, 0);
    let source = queue.finish();
    let mut pipeline = RenderPipeline::new(NullRenderer::default());
    let frame = pipeline.render(
        View::TwoD(Camera2d {
            viewport: Viewport::new(800, 600),
            ..Default::default()
        }),
        &source,
    );
    assert_eq!(frame.command_count(), 1);
    assert_eq!(pipeline.backend.frames, 1);
    assert!(frame.passes.iter().any(|pass| pass
        .commands
        .iter()
        .any(|command| matches!(command, DrawCommand::Sprite { .. }))));
}

#[test]
fn viewport_has_safe_aspect_for_zero_height() {
    assert_eq!(Viewport::new(100, 0).aspect(), 1.0);
}
