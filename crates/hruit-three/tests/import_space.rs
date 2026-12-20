use hruit_three::{
    import_space::{normalize_model, SourceSpace},
    Instance, Mat4, Mesh, Model, Vec3, Vertex,
};
fn model() -> Model {
    Model {
        textures: vec![],
        materials: vec![],
        meshes: vec![Mesh {
            vertices: [[0., 0., 0.], [100., 0., 0.], [0., 100., 0.]]
                .into_iter()
                .map(|position| Vertex {
                    position,
                    normal: [0., 0., 1.],
                    uv: [0., 0.],
                })
                .collect(),
            indices: vec![0, 1, 2],
        }],
        instances: vec![Instance {
            mesh: 0,
            material: 0,
            world: Mat4::from_translation(Vec3::new(100., 200., 300.))
                * Mat4::from_scale(Vec3::new(-2., 1., 1.)),
        }],
    }
}
#[test]
fn centimetres_and_blender_axes_preserve_world_placement_without_negative_scale() {
    let mut model = model();
    let original = model.instances[0].world;
    let points: Vec<_> = model.meshes[0]
        .vertices
        .iter()
        .map(|v| original.transform_point3(Vec3::from(v.position)))
        .collect();
    normalize_model(&mut model, SourceSpace::blender(0.01)).unwrap();
    assert!(model.instances[0].world.determinant() > 0.);
    for (vertex, expected) in model.meshes[0].vertices.iter().zip(points) {
        let actual = model.instances[0]
            .world
            .transform_point3(Vec3::from(vertex.position));
        assert!(
            (actual - Vec3::new(expected.x, expected.z, -expected.y) * 0.01).length() < 0.00001
        );
    }
    assert_eq!(model.meshes[0].indices, vec![0, 2, 1]);
    let mesh = &model.meshes[0];
    let indices = &mesh.indices;
    let a = Vec3::from(mesh.vertices[indices[0] as usize].position);
    let b = Vec3::from(mesh.vertices[indices[1] as usize].position);
    let c = Vec3::from(mesh.vertices[indices[2] as usize].position);
    assert!(
        (b - a)
            .cross(c - a)
            .normalize()
            .dot(Vec3::from(mesh.vertices[0].normal))
            > 0.99
    );
}
#[test]
fn fbx_units_convert_once_and_identical_reflections_share_geometry() {
    let mut model = model();
    model.instances.push(Instance {
        mesh: 0,
        material: 0,
        world: model.instances[0].world,
    });
    normalize_model(
        &mut model,
        SourceSpace::fbx(1.0, hruit_three::Mat3::IDENTITY),
    )
    .unwrap();
    assert_eq!(model.meshes.len(), 1);
    assert_eq!(
        model.instances[0].world.transform_point3(Vec3::ZERO),
        Vec3::new(1., 2., 3.)
    );
    assert_eq!(model.instances[0].mesh, model.instances[1].mesh);
    assert!(normalize_model(&mut model, SourceSpace::blender(-1.)).is_err());
}
