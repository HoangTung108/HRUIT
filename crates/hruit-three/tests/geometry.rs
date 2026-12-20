use hruit_three::{
    raycast, Aabb, Frustum, Instance, Mat4, Material, Mesh, Model, PerspectiveCamera, Ray, Vec3,
    Vertex,
};

#[test]
fn frustum_rejects_behind_far_and_side_but_keeps_intersections() {
    let camera = PerspectiveCamera::default();
    let frustum = Frustum::from_matrix(camera.view_projection().unwrap()).unwrap();
    let bounds = Aabb {
        min: Vec3::splat(-0.5),
        max: Vec3::splat(0.5),
    };
    assert!(frustum.intersects(bounds));
    for point in [
        Vec3::new(100., 0., 0.),
        Vec3::new(0., 0., 10.),
        Vec3::new(0., 0., -2000.),
    ] {
        assert!(!frustum.intersects(bounds.transformed(Mat4::from_translation(point)).unwrap()));
    }
    assert!(frustum.intersects(Aabb {
        min: Vec3::splat(-100.),
        max: Vec3::splat(100.)
    }));
}

#[test]
fn raycast_uses_triangles_and_world_distance_under_scale() {
    let model = Model {
        textures: Vec::new(),
        meshes: vec![Mesh {
            vertices: [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]]
                .into_iter()
                .map(|position| Vertex {
                    uv: [0.0, 0.0],
                    position,
                    normal: [0., 0., 1.],
                })
                .collect(),
            indices: vec![0, 1, 2],
        }],
        materials: vec![Material {
            base_texture: None,
            base_color: [1.; 4],
            metallic: 0.,
            roughness: 1.,
        }],
        instances: vec![Instance {
            mesh: 0,
            material: 0,
            world: Mat4::from_scale(Vec3::new(2., 3., 4.)),
        }],
    };
    let hit = raycast(
        &model,
        Ray {
            origin: Vec3::new(0.4, 0.6, 5.),
            direction: Vec3::new(0., 0., -2.),
        },
        0.,
        10.,
    )
    .unwrap();
    assert!((hit.distance - 5.).abs() < 0.00001);
    assert_eq!(hit.normal, Vec3::Z);
    // Inside the triangle AABB, but outside its actual surface.
    assert!(raycast(
        &model,
        Ray {
            origin: Vec3::new(1.9, 2.9, 5.),
            direction: -Vec3::Z
        },
        0.,
        10.
    )
    .is_none());
    assert!(raycast(
        &model,
        Ray {
            origin: Vec3::new(0.4, 0.6, 5.),
            direction: -Vec3::Z
        },
        0.,
        4.
    )
    .is_none());
}
