use glam::{Mat4, Vec3};

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
pub struct Material {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub base_texture: Option<usize>,
}
pub struct Instance {
    pub mesh: usize,
    pub material: usize,
    pub world: Mat4,
}
pub struct Model {
    pub textures: Vec<crate::three::Texture>,
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub instances: Vec<Instance>,
}

/// Imports embedded binary glTF triangle geometry and the default scene.
/// No external URI is read. Unsupported appearance features fail explicitly.
pub fn load_glb(bytes: &[u8]) -> Result<Model, String> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("GLB exceeds 64 MiB limit".into());
    }
    let file = gltf::Gltf::from_slice(bytes).map_err(|error| error.to_string())?;
    if file
        .buffers()
        .any(|buffer| !matches!(buffer.source(), gltf::buffer::Source::Bin))
    {
        return Err("Export a GLB with embedded buffers".into());
    }
    if file.skins().next().is_some() || file.animations().next().is_some() {
        return Err("Skins/animation are not supported yet; export a static model".into());
    }
    let blob = file
        .blob
        .as_deref()
        .ok_or("GLB contains no binary buffer")?;
    let mut materials = Vec::new();
    let mut textures = Vec::new();
    let mut texture_bytes = 0usize;
    for texture in file.textures() {
        let image = texture.source();
        let gltf::image::Source::View { view, .. } = image.source() else {
            return Err("Texture must be embedded in GLB".into());
        };
        let end = view
            .offset()
            .checked_add(view.length())
            .ok_or("Image range overflow")?;
        let decoded = crate::three::Texture::decode(
            blob.get(view.offset()..end).ok_or("Image exceeds buffer")?,
        )?;
        texture_bytes = texture_bytes
            .checked_add(decoded.rgba.len())
            .ok_or("Texture budget overflow")?;
        if texture_bytes > 128 * 1024 * 1024 {
            return Err("Model texture budget exceeds 128 MiB".into());
        }
        let sampler = texture.sampler();
        if !matches!(
            sampler.mag_filter(),
            None | Some(gltf::texture::MagFilter::Linear)
        ) || !matches!(
            sampler.min_filter(),
            None | Some(gltf::texture::MinFilter::LinearMipmapLinear)
        ) {
            return Err("Only linear/trilinear texture sampling is currently supported".into());
        }
        if sampler.wrap_s() != gltf::texture::WrappingMode::Repeat
            || sampler.wrap_t() != gltf::texture::WrappingMode::Repeat
        {
            return Err("Only repeat samplers are currently supported".into());
        }
        textures.push(decoded);
    }
    for material in file.materials() {
        let pbr = material.pbr_metallic_roughness();
        if material.alpha_mode() != gltf::material::AlphaMode::Opaque
            || material.double_sided()
            || pbr.metallic_roughness_texture().is_some()
            || material.normal_texture().is_some()
            || material.emissive_texture().is_some()
            || material.occlusion_texture().is_some()
        {
            return Err(
                "Current GL preview supports opaque single-sided materials with base-color textures only"
                    .into(),
            );
        }
        materials.push(Material {
            base_texture: match pbr.base_color_texture() {
                Some(info) => {
                    if info.tex_coord() != 0 {
                        return Err("Only TEXCOORD_0 is supported".into());
                    }
                    Some(info.texture().index())
                }
                None => None,
            },
            base_color: pbr.base_color_factor(),
            metallic: pbr.metallic_factor(),
            roughness: pbr.roughness_factor(),
        });
    }
    let default_material = materials.len();
    materials.push(Material {
        base_texture: None,
        base_color: [0.7, 0.8, 0.75, 1.0],
        metallic: 0.0,
        roughness: 0.7,
    });
    let mut model = Model {
        textures,
        meshes: Vec::new(),
        materials,
        instances: Vec::new(),
    };
    let mut mapping = std::collections::HashMap::new();
    let mut elements = 0usize;
    for mesh in file.meshes() {
        for primitive in mesh.primitives() {
            if primitive.mode() != gltf::mesh::Mode::Triangles
                || primitive.morph_targets().next().is_some()
            {
                return Err("Only static triangle primitives are supported".into());
            }
            let reader = primitive.reader(|_| Some(blob));
            let positions = reader.read_positions().ok_or("Missing positions")?;
            elements = elements
                .checked_add(positions.len())
                .ok_or("Model size overflow")?;
            if elements > 2_000_000 {
                return Err("Model exceeds element budget".into());
            }
            let positions: Vec<_> = positions.collect();
            let uv = match reader.read_tex_coords(0) {
                Some(coords) => coords.into_f32().collect::<Vec<_>>(),
                None => {
                    if primitive
                        .material()
                        .pbr_metallic_roughness()
                        .base_color_texture()
                        .is_some()
                    {
                        return Err("Textured mesh is missing TEXCOORD_0".into());
                    }
                    vec![[0.0; 2]; positions.len()]
                }
            };
            if uv.len() != positions.len() || uv.iter().flatten().any(|value| !value.is_finite()) {
                return Err("Invalid texture coordinates".into());
            }
            if positions.iter().flatten().any(|value| !value.is_finite()) {
                return Err("Non-finite position".into());
            }
            let indices: Vec<u32> = match reader.read_indices() {
                Some(indices) => indices.into_u32().collect(),
                None => (0..positions.len() as u32).collect(),
            };
            elements = elements
                .checked_add(indices.len())
                .ok_or("Model size overflow")?;
            if elements > 2_000_000
                || indices.len() % 3 != 0
                || indices
                    .iter()
                    .any(|&index| index as usize >= positions.len())
            {
                return Err("Invalid or oversized triangle indices".into());
            }
            let normals = if let Some(normals) = reader.read_normals() {
                normals.collect::<Vec<_>>()
            } else {
                let mut normals = vec![Vec3::ZERO; positions.len()];
                for face in indices.chunks_exact(3) {
                    let [a, b, c] = [face[0] as usize, face[1] as usize, face[2] as usize];
                    let normal = (Vec3::from(positions[b]) - Vec3::from(positions[a]))
                        .cross(Vec3::from(positions[c]) - Vec3::from(positions[a]));
                    for index in [a, b, c] {
                        normals[index] += normal;
                    }
                }
                normals
                    .into_iter()
                    .map(|normal| normal.normalize_or_zero().to_array())
                    .collect()
            };
            if normals.len() != positions.len()
                || normals.iter().flatten().any(|value| !value.is_finite())
            {
                return Err("Invalid normals".into());
            }
            let index = model.meshes.len();
            mapping.insert(
                (mesh.index(), primitive.index()),
                (
                    index,
                    primitive.material().index().unwrap_or(default_material),
                ),
            );
            model.meshes.push(Mesh {
                vertices: positions
                    .into_iter()
                    .zip(normals)
                    .zip(uv)
                    .map(|((position, normal), uv)| Vertex {
                        position,
                        normal,
                        uv,
                    })
                    .collect(),
                indices,
            });
        }
    }
    fn visit(
        node: gltf::Node<'_>,
        parent: Mat4,
        depth: usize,
        map: &std::collections::HashMap<(usize, usize), (usize, usize)>,
        out: &mut Vec<Instance>,
    ) -> Result<(), String> {
        if depth > 128 || out.len() >= 100_000 {
            return Err("Scene hierarchy exceeds budget".into());
        }
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        if !world.is_finite() || world.determinant().abs() < 1e-10 {
            return Err("Invalid or singular node transform".into());
        }
        if let Some(mesh) = node.mesh() {
            for primitive in mesh.primitives() {
                let &(mesh, material) = map
                    .get(&(mesh.index(), primitive.index()))
                    .ok_or("Missing mesh")?;
                out.push(Instance {
                    mesh,
                    material,
                    world,
                });
            }
        }
        for child in node.children() {
            visit(child, world, depth + 1, map, out)?;
        }
        Ok(())
    }
    let scene = file
        .default_scene()
        .or_else(|| file.scenes().next())
        .ok_or("Missing scene")?;
    for node in scene.nodes() {
        visit(node, Mat4::IDENTITY, 0, &mapping, &mut model.instances)?;
    }
    crate::three::import_space::normalize_model(
        &mut model,
        crate::three::import_space::SourceSpace::engine(),
    )?;
    Ok(model)
}
