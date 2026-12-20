use hruit_three::{Mat4, NodeKind, PerspectiveCamera, Quat, SceneGraph, Vec3};

fn close(a: Mat4, b: Mat4) {
    for (a, b) in a.to_cols_array().into_iter().zip(b.to_cols_array()) {
        assert!((a - b).abs() < 0.0001);
    }
}

#[test]
fn hierarchy_preserves_affine_transform_and_rejects_cycles() {
    let mut scene = SceneGraph::default();
    let parent = scene.add("Group", NodeKind::Group);
    let child = scene.add(
        "Mesh",
        NodeKind::Mesh {
            mesh: 0,
            material: 0,
        },
    );
    let p = Mat4::from_scale_rotation_translation(
        Vec3::new(2., 1., 3.),
        Quat::from_rotation_y(0.6),
        Vec3::X,
    );
    let c = Mat4::from_rotation_z(0.4);
    scene.set_local(parent, p).unwrap();
    scene.set_local(child, c).unwrap();
    scene.reparent(child, Some(parent), false).unwrap();
    close(scene.world_matrix(child).unwrap(), p * c);
    assert!(scene.reparent(parent, Some(child), false).is_err());
    let before = scene.world_matrix(child).unwrap();
    scene.reparent(child, None, true).unwrap();
    close(before, scene.world_matrix(child).unwrap());
}

#[test]
fn hidden_group_hides_mesh_instances() {
    let mut scene = SceneGraph::default();
    let group = scene.add("Group", NodeKind::Group);
    let mesh = scene.add(
        "Mesh",
        NodeKind::Mesh {
            mesh: 2,
            material: 3,
        },
    );
    scene.reparent(mesh, Some(group), false).unwrap();
    let mut out = Vec::new();
    scene.write_instances(&mut out);
    assert_eq!(out.len(), 1);
    scene.set_visible(group, false).unwrap();
    scene.write_instances(&mut out);
    assert!(out.is_empty());
}

#[test]
fn camera_projection_matches_picking_and_invalid_camera_fails() {
    let mut camera = PerspectiveCamera::default();
    camera
        .look_at(Vec3::new(3., 2., 6.), Vec3::ZERO, Vec3::Y)
        .unwrap();
    let point = Vec3::new(0.5, 0.3, 0.);
    let pixel = camera.project(point, 1280, 720).unwrap();
    let ray = camera.screen_ray(pixel, 1280, 720).unwrap();
    assert!(ray.direction.cross(point - ray.origin).length() < 0.0001);
    assert!(camera
        .project(Vec3::new(30000., 0., 0.), 1280, 720)
        .is_none());
    camera.near = 0.;
    assert!(camera.view_projection().is_err());
    assert!(camera.look_at(Vec3::ZERO, Vec3::Y, Vec3::Y).is_err());
}
