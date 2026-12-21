use hruit::graphics::{Color, Frame, Mat4, MeshBuilder, RenderQueue, Scene, Vec2};

fn build_frame() -> Frame {
    let mesh = MeshBuilder::new()
        .vertex(0u8)
        .vertex(1u8)
        .vertex(2u8)
        .triangle(0, 1, 2)
        .build()
        .expect("valid triangle");
    let mut scene = Scene::new();
    let root = scene.root();
    scene.set_visible(root, true);
    let mut queue = RenderQueue::new();
    queue.mesh_2d(
        Default::default(),
        mesh.vertices.len(),
        mesh.indices.len(),
        0,
    );
    queue.sprite(
        None,
        Mat4::IDENTITY,
        Vec2::new(128.0, 128.0),
        Color::WHITE,
        1,
    );
    queue.finish()
}

fn main() {
    let frame = build_frame();
    println!(
        "draw_calls={}, triangles={}",
        frame.stats.draw_calls, frame.stats.triangles
    );
    std::thread::sleep(std::time::Duration::from_secs(5));
}
