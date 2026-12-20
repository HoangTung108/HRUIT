use hruit_three::{batches, load_glb, Instance, Mat4, Vec3};

#[test]
fn repeated_meshes_share_a_batch() {
    let instances: Vec<_> = (0..100)
        .map(|index| Instance {
            mesh: 0,
            material: 0,
            world: Mat4::from_translation(Vec3::X * index as f32),
        })
        .collect();
    let groups = batches(&instances);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[&(0, 0)].len(), 100);
}

#[test]
fn embedded_triangle_import_preserves_node_transform_and_generates_normals() {
    let json = r#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteLength":36}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"nodes":[{"mesh":0,"translation":[2,3,4]}],"scenes":[{"nodes":[0]}],"scene":0}"#;
    let mut json = json.as_bytes().to_vec();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let binary: Vec<u8> = [0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    let size = 12 + 8 + json.len() + 8 + binary.len();
    let mut glb = Vec::new();
    for value in [
        0x46546c67_u32,
        2,
        size as u32,
        json.len() as u32,
        0x4e4f534a,
    ] {
        glb.extend(value.to_le_bytes());
    }
    glb.extend(json);
    glb.extend((binary.len() as u32).to_le_bytes());
    glb.extend(0x004e4942_u32.to_le_bytes());
    glb.extend(binary);
    let model = load_glb(&glb).unwrap();
    assert_eq!(model.meshes[0].indices, vec![0, 1, 2]);
    assert_eq!(model.meshes[0].vertices[0].normal, [0.0, 0.0, 1.0]);
    assert_eq!(
        model.instances[0].world.transform_point3(Vec3::ZERO),
        Vec3::new(2., 3., 4.)
    );
    assert!(load_glb(b"invalid").is_err());
}
