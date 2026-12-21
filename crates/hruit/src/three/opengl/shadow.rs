use super::*;
use crate::three::lighting::ShadowSettings;

pub struct ShadowMap {
    pub(super) gl: Arc<glow::Context>,
    pub(super) texture: glow::Texture,
    framebuffer: glow::Framebuffer,
    program: glow::Program,
    pub settings: ShadowSettings,
    pub(super) matrix: Mat4,
    revision: Option<u64>,
    allocated_resolution: u32,
}
impl ShadowMap {
    /// # Safety
    /// A current OpenGL 3.3 context is required through construction/use/drop.
    pub unsafe fn new(gl: Arc<glow::Context>, settings: ShadowSettings) -> Result<Self, String> {
        settings.validate()?;
        if settings.resolution > gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as u32 {
            return Err("Shadow size exceeds GPU limit".into());
        }
        let program = super::program_sources(&gl, DEPTH_VERTEX, DEPTH_FRAGMENT)?;
        let texture = match gl.create_texture() {
            Ok(v) => v,
            Err(e) => {
                gl.delete_program(program);
                return Err(e);
            }
        };
        let framebuffer = match gl.create_framebuffer() {
            Ok(v) => v,
            Err(e) => {
                gl.delete_texture(texture);
                gl.delete_program(program);
                return Err(e);
            }
        };
        let map = Self {
            gl,
            texture,
            framebuffer,
            program,
            settings,
            matrix: Mat4::IDENTITY,
            revision: None,
            allocated_resolution: settings.resolution,
        };
        let old = map
            .gl
            .get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        map.gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        map.gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, None);
        map.gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::DEPTH_COMPONENT24 as i32,
            settings.resolution as i32,
            settings.resolution as i32,
            0,
            glow::DEPTH_COMPONENT,
            glow::UNSIGNED_INT,
            glow::PixelUnpackData::Slice(None),
        );
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            map.gl
                .tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
        }
        map.gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_COMPARE_MODE,
            glow::COMPARE_REF_TO_TEXTURE as i32,
        );
        map.gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_COMPARE_FUNC,
            glow::LEQUAL as i32,
        );
        map.gl
            .bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(framebuffer));
        map.gl.framebuffer_texture_2d(
            glow::DRAW_FRAMEBUFFER,
            glow::DEPTH_ATTACHMENT,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        map.gl.draw_buffer(glow::NONE);
        let old_read = map
            .gl
            .get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        map.gl
            .bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer));
        map.gl.read_buffer(glow::NONE);
        map.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, old_read);
        let status = map.gl.check_framebuffer_status(glow::DRAW_FRAMEBUFFER);
        map.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, old);
        if status != glow::FRAMEBUFFER_COMPLETE {
            return Err(format!("Shadow framebuffer incomplete: {status:x}"));
        }
        Ok(map)
    }
    pub fn ready(&self) -> bool {
        self.revision.is_some()
    }
    pub fn invalidate(&mut self) {
        self.revision = None;
    }
    /// Returns the number of shadow draw calls. Cache hits return zero.
    /// Increment scene_revision after changing transforms/geometry/casters.
    /// # Safety
    /// Original context must be current. Restores draw framebuffer/viewport/scissor
    /// but mutates program, buffers and other GL state as documented for GlModel.
    pub unsafe fn update(
        &mut self,
        gpu: &GlModel,
        model: &Model,
        matrix: Mat4,
        scene_revision: u64,
    ) -> Result<usize, String> {
        self.settings.validate()?;
        if !Arc::ptr_eq(&self.gl, &gpu.gl) {
            return Err("Shadow and model must share a GL context".into());
        }
        if self.settings.resolution != self.allocated_resolution {
            return Err("Recreate shadow map to change resolution".into());
        }
        if !self.settings.enabled {
            return Ok(0);
        }
        let frustum = Frustum::from_matrix(matrix).ok_or("Invalid shadow matrix")?;
        if self.revision == Some(scene_revision) && self.matrix == matrix {
            return Ok(0);
        }
        self.revision = None;
        let gl = &self.gl;
        let old_fbo = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let mut viewport = [0; 4];
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
        let scissor = gl.is_enabled(glow::SCISSOR_TEST);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(self.framebuffer));
        gl.viewport(
            0,
            0,
            self.settings.resolution as i32,
            self.settings.resolution as i32,
        );
        gl.disable(glow::SCISSOR_TEST);
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LESS);
        gl.depth_mask(true);
        gl.enable(glow::CULL_FACE);
        gl.cull_face(glow::BACK);
        gl.disable(glow::BLEND);
        gl.clear_depth_f32(1.0);
        gl.clear(glow::DEPTH_BUFFER_BIT);
        gl.use_program(Some(self.program));
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.program, "light_matrix")
                .as_ref(),
            false,
            &matrix.to_cols_array(),
        );
        let result = (|| -> Result<usize, String> {
            let mut calls = 0;
            // Depth-only pass groups by mesh, independent of material.
            let mut groups = std::collections::BTreeMap::<(usize, bool), Vec<[f32; 16]>>::new();
            for instance in &model.instances {
                let mesh = gpu.meshes.get(instance.mesh).ok_or("Invalid shadow mesh")?;
                if mesh
                    .bounds
                    .and_then(|b| b.transformed(instance.world))
                    .map_or(true, |b| frustum.intersects(b))
                {
                    groups
                        .entry((instance.mesh, instance.world.determinant() < 0.))
                        .or_default()
                        .push(instance.world.to_cols_array());
                }
            }
            for ((id, mirrored), transforms) in groups {
                gl.front_face(if mirrored { glow::CW } else { glow::CCW });
                let mesh = &gpu.meshes[id];
                if transforms.len() > i32::MAX as usize {
                    return Err("Shadow instance limit exceeded".into());
                }
                gl.bind_vertex_array(Some(mesh.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(mesh.instances));
                gl.buffer_data_u8_slice(
                    glow::ARRAY_BUFFER,
                    bytemuck::cast_slice(&transforms),
                    glow::STREAM_DRAW,
                );
                gl.draw_elements_instanced(
                    glow::TRIANGLES,
                    mesh.count,
                    glow::UNSIGNED_INT,
                    0,
                    transforms.len() as i32,
                );
                calls += 1;
            }
            Ok(calls)
        })();
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, old_fbo);
        gl.viewport(viewport[0], viewport[1], viewport[2], viewport[3]);
        if scissor {
            gl.enable(glow::SCISSOR_TEST);
        }
        if result.is_ok() {
            self.matrix = matrix;
            self.revision = Some(scene_revision);
        }
        result
    }
}
impl Drop for ShadowMap {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_framebuffer(self.framebuffer);
            self.gl.delete_texture(self.texture);
            self.gl.delete_program(self.program);
        }
    }
}
const DEPTH_VERTEX: &str = r#"#version 330 core
layout(location=0) in vec3 position;
layout(location=2) in mat4 world;
uniform mat4 light_matrix;
void main(){gl_Position=light_matrix*world*vec4(position,1.0);}
"#;
const DEPTH_FRAGMENT: &str = r#"#version 330 core
void main(){}
"#;
