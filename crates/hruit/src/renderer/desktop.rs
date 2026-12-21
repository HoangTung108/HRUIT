use crate::desktop as eframe;
use crate::{egui, three};
use eframe::glow::HasContext;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};
use three::{Instance, Mat4, Material, Mesh, Model, Vec3, Vertex};

/// Shared GPU mesh resources; both editor viewports submit their own camera/instances.
pub struct EditorRenderer {
    sky: three::opengl::SkyRenderer,
    grid: three::opengl::GridRenderer,
    meshes: three::opengl::GlModel,
    shadow: Mutex<three::opengl::ShadowMap>,
    report: Mutex<String>,
}
#[derive(Clone, Copy)]
pub struct SceneLight {
    pub lighting: three::lighting::Lighting,
    pub shadows: bool,
    pub bias: f32,
    pub slope_bias: f32,
}
impl EditorRenderer {
    pub unsafe fn new(gl: Arc<eframe::glow::Context>) -> Result<Self, String> {
        let sky = three::opengl::SkyRenderer::new(gl.clone())?;
        let grid = three::opengl::GridRenderer::new(gl.clone())?;
        let model = Model {
            meshes: vec![cube()],
            materials: materials(),
            textures: vec![],
            instances: vec![],
        };
        let meshes = three::opengl::GlModel::upload(gl.clone(), &model)?;
        let shadow = three::opengl::ShadowMap::new(gl, Default::default())?;
        Ok(Self {
            sky,
            grid,
            meshes,
            shadow: Mutex::new(shadow),
            report: Mutex::new(String::new()),
        })
    }
    pub fn status(&self) -> String {
        self.report.lock().unwrap().clone()
    }
    pub fn submit(
        self: &Arc<Self>,
        painter: &egui::Painter,
        rect: egui::Rect,
        camera: crate::renderer::Camera3d,
        instances: Vec<Instance>,
        sky: three::opengl::SkySettings,
        scene_light: SceneLight,
        show_grid: bool,
    ) {
        self.submit_materials(painter,rect,camera,instances,materials(),sky,scene_light,show_grid);
    }
    pub fn submit_materials(
        self: &Arc<Self>, painter:&egui::Painter, rect:egui::Rect,
        camera:crate::renderer::Camera3d, instances:Vec<Instance>,
        scene_materials:Vec<Material>, sky:three::opengl::SkySettings,
        scene_light:SceneLight, show_grid:bool,
    ) {
        let mut bounds = three::Aabb {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        };
        let mut revision = std::collections::hash_map::DefaultHasher::new();
        for instance in &instances {
            instance.mesh.hash(&mut revision);
            for value in instance.world.to_cols_array() {
                value.to_bits().hash(&mut revision);
            }
            if let Some(b) = (three::Aabb {
                min: Vec3::splat(-0.5),
                max: Vec3::splat(0.5),
            })
            .transformed(instance.world)
            {
                bounds.min = bounds.min.min(b.min);
                bounds.max = bounds.max.max(b.max);
            }
        }
        if !bounds.min.is_finite() {
            bounds = three::Aabb {
                min: Vec3::splat(-2.),
                max: Vec3::splat(2.),
            };
        }
        bounds.min -= Vec3::splat(2.);
        bounds.max += Vec3::splat(2.);
        let revision = revision.finish();
        let light_matrix = scene_light
            .lighting
            .shadow_matrix(bounds)
            .unwrap_or(Mat4::IDENTITY);
        let model = Model {
            meshes: vec![],
            textures: vec![],
            materials: scene_materials,
            instances,
        };
        let mut view = three::PerspectiveCamera {
            fov_y_radians: camera.fov_degrees.to_radians(),
            aspect: rect.width().max(1.0) / rect.height().max(1.0),
            near: camera.near,
            far: camera.far,
            ..Default::default()
        };
        let vec3 = |v: crate::graphics::Vec3| Vec3::new(v.x, v.y, v.z);
        if view
            .look_at(vec3(camera.position), vec3(camera.target), Vec3::Y)
            .is_err()
        {
            return;
        }
        let Ok(vp) = view.view_projection() else {
            return;
        };
        let renderer = self.clone();
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(eframe::egui_glow::CallbackFn::new(
                move |_, painter| unsafe {
                    let gl = painter.gl();
                    gl.depth_mask(true);
                    gl.clear_depth_f32(1.0);
                    gl.clear(eframe::glow::DEPTH_BUFFER_BIT);
                    let mut shadow = renderer.shadow.lock().unwrap();
                    shadow.settings.enabled = scene_light.shadows && !model.instances.is_empty();
                    shadow.settings.bias = scene_light.bias;
                    shadow.settings.slope_bias = scene_light.slope_bias;
                    let result = renderer
                        .sky
                        .draw(view, sky)
                        .and_then(|_| {
                            shadow.update(&renderer.meshes, &model, light_matrix, revision)
                        })
                        .and_then(|calls| {
                            renderer
                                .meshes
                                .draw_pbr(&model, vp, vec3(camera.position), scene_light.lighting, Some(&shadow))
                                .and_then(|stats| {
                                    if show_grid {
                                        renderer.grid.draw(view)?;
                                    }
                                    Ok((calls, stats))
                                })
                        });
                    *renderer.report.lock().unwrap() = match result {
                        Ok((calls, stats)) => format!(
                            "Draw {} | Shadow {} | Culled {}",
                            stats.draw_calls, calls, stats.culled
                        ),
                        Err(error) => format!("Render error: {error}"),
                    };
                },
            )),
        });
    }
}
fn materials() -> Vec<Material> {
    vec![
        Material {
            base_color: [0.3, 0.65, 0.48, 1.],
            metallic: 0.,
            roughness: 0.7,
            base_texture: None,
        },
        Material {
            base_color: [0.22, 0.26, 0.23, 1.],
            metallic: 0.,
            roughness: 1.,
            base_texture: None,
        },
    ]
}
pub fn cube() -> Mesh {
    let p = [
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
    ];
    let indices = [
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 1, 2, 6, 1, 6, 5,
        0, 4, 7, 0, 7, 3,
    ];
    let mut vertices = Vec::new();
    for face in indices.chunks_exact(3) {
        let normal = (Vec3::from(p[face[1]]) - Vec3::from(p[face[0]]))
            .cross(Vec3::from(p[face[2]]) - Vec3::from(p[face[0]]))
            .normalize()
            .to_array();
        for &index in face {
            vertices.push(Vertex {
                position: p[index],
                normal,
                uv: [0., 0.],
            });
        }
    }
    Mesh {
        indices: (0..vertices.len() as u32).collect(),
        vertices,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_cube_is_one_metre_on_each_axis() {
        let mesh = super::cube();
        let bounds = crate::three::Aabb::from_mesh(&mesh).unwrap();
        assert_eq!(bounds.max - bounds.min, crate::three::Vec3::ONE);
    }
}
