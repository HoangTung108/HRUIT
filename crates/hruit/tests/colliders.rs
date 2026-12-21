use hruit::engine::{BoxColliderComponent, CameraComponent, ObjectColliderComponent};
use hruit::three::{Mat4, Mesh, Vec3, Vertex};
#[test]
fn imported_bounds_keep_offset_and_world_scale() {
    let mesh = Mesh {
        vertices: [[2., 1., -1.], [4., 3., 1.]]
            .into_iter()
            .map(|position| Vertex {
                position,
                normal: [0., 1., 0.],
                uv: [0., 0.],
            })
            .collect(),
        indices: vec![],
    };
    let collider = BoxColliderComponent::from_mesh(&mesh).unwrap();
    assert_eq!(collider.center, Vec3::new(3., 2., 0.));
    assert_eq!(collider.size, Vec3::splat(2.));
    let bounds = collider
        .world_bounds(Mat4::from_scale(Vec3::splat(2.)))
        .unwrap();
    assert_eq!(bounds.min, Vec3::new(4., 2., -2.));
    assert_eq!(
        ObjectColliderComponent::from_mesh(7, &mesh).unwrap().mesh,
        7
    );
}
#[test]
fn camera_frustum_uses_fov_clipping_and_pose() {
    let camera = CameraComponent::default();
    let corners = camera.frustum_corners(Mat4::IDENTITY, 1.).unwrap();
    assert!((corners[0].z + camera.near_clip).abs() < 0.0001);
    assert!((corners[4].z + camera.far_clip).abs() < 1.);
}
