use hruit::{
    editor::interaction::{pick_axis, Axis, AxisDrag},
    graphics::{Vec2, Vec3},
    renderer::Camera3d,
};

#[test]
fn projection_and_ray_agree_at_off_center_point() {
    let camera = Camera3d::default();
    let point = Vec3::new(1.0, 0.7, 0.0);
    let pixel = camera.project(point).unwrap();
    let ray = camera.screen_ray(pixel.x, pixel.y).unwrap();
    assert!(ray.direction.cross(point.sub(ray.origin)).length() < 0.0001);
    assert!(camera.project(Vec3::new(0.0, 0.0, 6.0)).is_none());
}

#[test]
fn axis_pick_and_drag_preserve_other_coordinates() {
    let camera = Camera3d::default();
    let start = camera.project(Vec3::new(0.7, 0.0, 0.0)).unwrap();
    assert_eq!(pick_axis(camera, Vec3::ZERO, 1.0, start), Some(Axis::X));
    let ray = camera.screen_ray(start.x, start.y).unwrap();
    let drag = AxisDrag::begin(camera, ray, Vec3::ZERO, Axis::X).unwrap();
    let end = camera.project(Vec3::new(1.43, 0.0, 0.0)).unwrap();
    let position = drag
        .update(camera.screen_ray(end.x, end.y).unwrap(), 0.5)
        .unwrap();
    assert!((position.x - 0.5).abs() < 0.0001);
    assert_eq!(position.y, 0.0);
    assert_eq!(position.z, 0.0);
    assert!(pick_axis(camera, Vec3::ZERO, 1.0, Vec2::new(0.0, 0.0)).is_none());
}
