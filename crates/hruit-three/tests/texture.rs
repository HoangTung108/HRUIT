use std::io::Cursor;

#[test]
fn embedded_color_texture_and_uv_survive_glb_import() {
    let image = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255]).unwrap();
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    let texture = hruit_three::Texture::decode(&png).unwrap();
    assert_eq!((texture.width, texture.height), (2, 1));
    assert_eq!(&texture.rgba[..4], &[255, 0, 0, 255]);
    let mut bin: Vec<u8> = [
        0_f32, 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 1.,
    ]
    .into_iter()
    .flat_map(f32::to_le_bytes)
    .collect();
    let image_offset = bin.len();
    bin.extend(&png);
    let mut json=format!(r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":{}}}],"bufferViews":[{{"buffer":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":24}},{{"buffer":0,"byteOffset":{},"byteLength":{}}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},{{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}}],"images":[{{"bufferView":2,"mimeType":"image/png"}}],"textures":[{{"source":0}}],"materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},"material":0}}]}}],"nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}],"scene":0}}"#,bin.len(),image_offset,png.len()).into_bytes();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
    let mut glb = Vec::new();
    for value in [
        0x46546c67_u32,
        2,
        (28 + json.len() + bin.len()) as u32,
        json.len() as u32,
        0x4e4f534a,
    ] {
        glb.extend(value.to_le_bytes());
    }
    glb.extend(json);
    glb.extend((bin.len() as u32).to_le_bytes());
    glb.extend(0x004e4942_u32.to_le_bytes());
    glb.extend(bin);
    let model = hruit_three::load_glb(&glb).unwrap();
    assert_eq!(model.textures[0].rgba, texture.rgba);
    assert_eq!(model.materials[0].base_texture, Some(0));
    assert_eq!(model.meshes[0].vertices[1].uv, [1.0, 0.0]);
    assert!(hruit_three::Texture::decode(b"invalid").is_err());
}
