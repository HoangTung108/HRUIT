//! Owns GPU resources. The supplied OpenGL context must be current on this thread
//! during construction, drawing and drop. Caller owns framebuffer/viewport/state.
use crate::three::{Aabb, Frustum, Mat4, Model, Vec3};
use glow::HasContext;
use std::sync::Arc;
mod grid;
mod shadow;
mod sky;
use crate::three::lighting::Lighting;
pub use grid::GridRenderer;
pub use shadow::ShadowMap;
pub use sky::{SkyRenderer, SkySettings};

struct GpuMesh {
    vao: glow::VertexArray,
    vertices: glow::Buffer,
    indices: glow::Buffer,
    instances: glow::Buffer,
    count: i32,
    bounds: Option<Aabb>,
}
pub struct GlModel {
    gl: Arc<glow::Context>,
    program: glow::Program,
    meshes: Vec<GpuMesh>,
    textures: Vec<glow::Texture>,
}
#[derive(Default, Debug)]
pub struct RenderStats {
    pub culled: usize,
    pub draw_calls: usize,
    pub instances: usize,
    pub triangles: usize,
}

impl GlModel {
    /// # Safety
    /// `gl` must represent a current, valid desktop OpenGL 3.3+ context.
    pub unsafe fn upload(gl: Arc<glow::Context>, model: &Model) -> Result<Self, String> {
        let program = program(&gl)?;
        let mut result = Self {
            gl,
            program,
            meshes: Vec::new(),
            textures: Vec::new(),
        };
        let max_size = result.gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as u32;
        result.gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, None);
        for texture in &model.textures {
            if texture.width == 0
                || texture.height == 0
                || texture.width > max_size
                || texture.height > max_size
                || texture.rgba.len() != texture.width as usize * texture.height as usize * 4
            {
                return Err("Invalid texture size/data".into());
            }
            let handle = result.gl.create_texture()?;
            result.textures.push(handle);
            let gl = &result.gl;
            gl.bind_texture(glow::TEXTURE_2D, Some(handle));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::SRGB8_ALPHA8 as i32,
                texture.width as i32,
                texture.height as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&texture.rgba)),
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);
            gl.generate_mipmap(glow::TEXTURE_2D);
        }
        for mesh in &model.meshes {
            if mesh.indices.len() > i32::MAX as usize {
                return Err("Mesh exceeds GL index limit".into());
            }
            let vao = result.gl.create_vertex_array()?;
            // Register each successful allocation immediately for cleanup on failure.
            let vertices = match result.gl.create_buffer() {
                Ok(v) => v,
                Err(e) => {
                    result.gl.delete_vertex_array(vao);
                    return Err(e);
                }
            };
            let indices = match result.gl.create_buffer() {
                Ok(v) => v,
                Err(e) => {
                    result.gl.delete_buffer(vertices);
                    result.gl.delete_vertex_array(vao);
                    return Err(e);
                }
            };
            let instances = match result.gl.create_buffer() {
                Ok(v) => v,
                Err(e) => {
                    result.gl.delete_buffer(indices);
                    result.gl.delete_buffer(vertices);
                    result.gl.delete_vertex_array(vao);
                    return Err(e);
                }
            };
            result.meshes.push(GpuMesh {
                vao,
                vertices,
                indices,
                instances,
                count: mesh.indices.len() as i32,
                bounds: Aabb::from_mesh(mesh),
            });
            let gl = &result.gl;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vertices));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&mesh.vertices),
                glow::STATIC_DRAW,
            );
            for location in 0..2 {
                gl.enable_vertex_attrib_array(location);
                gl.vertex_attrib_pointer_f32(
                    location,
                    3,
                    glow::FLOAT,
                    false,
                    32,
                    (location * 12) as i32,
                );
            }
            gl.enable_vertex_attrib_array(6);
            gl.vertex_attrib_pointer_f32(6, 2, glow::FLOAT, false, 32, 24);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(indices));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                bytemuck::cast_slice(&mesh.indices),
                glow::STATIC_DRAW,
            );
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(instances));
            for column in 0..4 {
                gl.enable_vertex_attrib_array(2 + column);
                gl.vertex_attrib_pointer_f32(
                    2 + column,
                    4,
                    glow::FLOAT,
                    false,
                    64,
                    (column * 16) as i32,
                );
                gl.vertex_attrib_divisor(2 + column, 1);
            }
        }
        result.gl.bind_vertex_array(None);
        Ok(result)
    }

    /// # Safety
    /// Original GL context must be current. Target framebuffer must have depth.
    /// Mutates GL state; restore state before drawing another UI/backend.
    pub unsafe fn draw(&self, model: &Model, view_projection: Mat4) -> Result<RenderStats, String> {
        self.draw_lit(model, view_projection, Lighting::default(), None)
    }
    /// Draws with configurable sun/hemisphere light and an optional prepared shadow map.
    /// # Safety
    /// Same current-context and framebuffer requirements as `draw`.
    pub unsafe fn draw_lit(
        &self,
        model: &Model,
        view_projection: Mat4,
        light: Lighting,
        shadow: Option<&ShadowMap>,
    ) -> Result<RenderStats, String> {
        self.draw_pbr(model, view_projection, Vec3::ZERO, light, shadow)
    }
    /// Forward PBR rendering with the actual world-space camera position.
    /// Metallic/roughness are linear factors; textures use the existing sRGB upload path.
    pub unsafe fn draw_pbr(
        &self,
        model: &Model,
        view_projection: Mat4,
        camera_position: Vec3,
        light: Lighting,
        shadow: Option<&ShadowMap>,
    ) -> Result<RenderStats, String> {
        light.validate()?;
        if !camera_position.is_finite() { return Err("Invalid camera position".into()); }
        let gl = &self.gl;
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LESS);
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
        gl.enable(glow::CULL_FACE);
        gl.cull_face(glow::BACK);
        gl.use_program(Some(self.program));
        gl.uniform_3_f32_slice(
            gl.get_uniform_location(self.program, "camera_position").as_ref(),
            &camera_position.to_array(),
        );
        for (name, value) in [
            ("sun_direction", light.direction.normalize()),
            ("sun_color", light.color * light.intensity),
            ("sky_color", light.sky),
            ("ground_color", light.ground),
        ] {
            gl.uniform_3_f32_slice(
                gl.get_uniform_location(self.program, name).as_ref(),
                &value.to_array(),
            );
        }
        gl.uniform_1_f32(
            gl.get_uniform_location(self.program, "exposure").as_ref(),
            light.exposure,
        );
        let shadow = shadow.filter(|map| map.settings.enabled && map.ready());
        if shadow.is_some_and(|map| !Arc::ptr_eq(&self.gl, &map.gl)) {
            return Err("Shadow context mismatch".into());
        }
        gl.uniform_1_i32(
            gl.get_uniform_location(self.program, "has_shadow").as_ref(),
            i32::from(shadow.is_some()),
        );
        if let Some(map) = shadow {
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(map.texture));
            gl.bind_sampler(1, None);
            gl.uniform_1_i32(
                gl.get_uniform_location(self.program, "shadow_map").as_ref(),
                1,
            );
            gl.uniform_matrix_4_f32_slice(
                gl.get_uniform_location(self.program, "light_matrix")
                    .as_ref(),
                false,
                &map.matrix.to_cols_array(),
            );
            gl.uniform_2_f32(
                gl.get_uniform_location(self.program, "shadow_bias")
                    .as_ref(),
                map.settings.bias,
                map.settings.slope_bias,
            );
        }
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.program, "view_projection")
                .as_ref(),
            false,
            &view_projection.to_cols_array(),
        );
        let mut stats = RenderStats::default();
        let frustum = Frustum::from_matrix(view_projection).ok_or("Invalid view projection")?;
        for ((mesh, material, mirrored), mut matrices) in
            crate::three::winding_batches(&model.instances)
        {
            gl.front_face(if mirrored { glow::CW } else { glow::CCW });
            let mesh = self.meshes.get(mesh).ok_or("Invalid mesh handle")?;
            let submitted = matrices.len();
            matrices.retain(|matrix| {
                mesh.bounds
                    .and_then(|bounds| bounds.transformed(*matrix))
                    .map_or(true, |bounds| frustum.intersects(bounds))
            });
            stats.culled += submitted - matrices.len();
            if matrices.is_empty() {
                continue;
            }
            let material = model
                .materials
                .get(material)
                .ok_or("Invalid material handle")?;
            if !material.metallic.is_finite() || !material.roughness.is_finite() {
                return Err("Invalid material factors".into());
            }
            gl.uniform_2_f32(
                gl.get_uniform_location(self.program, "material_factors").as_ref(),
                material.metallic.clamp(0.0, 1.0),
                material.roughness.clamp(0.045, 1.0),
            );
            gl.active_texture(glow::TEXTURE0);
            let texture = material
                .base_texture
                .map(|index| {
                    self.textures
                        .get(index)
                        .copied()
                        .ok_or("Invalid texture handle")
                })
                .transpose()?;
            gl.bind_texture(glow::TEXTURE_2D, texture);
            gl.uniform_1_i32(
                gl.get_uniform_location(self.program, "color_map").as_ref(),
                0,
            );
            gl.uniform_1_i32(
                gl.get_uniform_location(self.program, "has_texture")
                    .as_ref(),
                i32::from(texture.is_some()),
            );
            if matrices.len() > i32::MAX as usize {
                return Err("Too many instances".into());
            }
            let transforms: Vec<[f32; 16]> = matrices
                .iter()
                .map(|matrix| matrix.to_cols_array())
                .collect();
            gl.bind_vertex_array(Some(mesh.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(mesh.instances));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                bytemuck::cast_slice(&transforms),
                glow::STREAM_DRAW,
            );
            gl.uniform_4_f32_slice(
                gl.get_uniform_location(self.program, "base_color").as_ref(),
                &material.base_color,
            );
            gl.draw_elements_instanced(
                glow::TRIANGLES,
                mesh.count,
                glow::UNSIGNED_INT,
                0,
                matrices.len() as i32,
            );
            stats.draw_calls += 1;
            stats.instances += matrices.len();
            stats.triangles += mesh.count as usize / 3 * matrices.len();
        }
        gl.bind_vertex_array(None);
        Ok(stats)
    }
}
impl Drop for GlModel {
    fn drop(&mut self) {
        unsafe {
            for mesh in &self.meshes {
                self.gl.delete_vertex_array(mesh.vao);
                for buffer in [mesh.vertices, mesh.indices, mesh.instances] {
                    self.gl.delete_buffer(buffer);
                }
            }
            self.gl.delete_program(self.program);
            for texture in &self.textures {
                self.gl.delete_texture(*texture);
            }
        }
    }
}

unsafe fn program(gl: &glow::Context) -> Result<glow::Program, String> {
    program_sources(gl, VERTEX, FRAGMENT)
}
unsafe fn program_sources(
    gl: &glow::Context,
    vertex: &str,
    fragment: &str,
) -> Result<glow::Program, String> {
    let program = gl.create_program()?;
    for (kind, source) in [
        (glow::VERTEX_SHADER, vertex),
        (glow::FRAGMENT_SHADER, fragment),
    ] {
        let shader = match gl.create_shader(kind) {
            Ok(shader) => shader,
            Err(error) => {
                gl.delete_program(program);
                return Err(error);
            }
        };
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            gl.delete_program(program);
            return Err(log);
        }
        gl.attach_shader(program, shader);
        gl.delete_shader(shader);
    }
    gl.link_program(program);
    if !gl.get_program_link_status(program) {
        let log = gl.get_program_info_log(program);
        gl.delete_program(program);
        return Err(log);
    }
    Ok(program)
}
const VERTEX: &str = r#"#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in mat4 world;
layout(location=6) in vec2 texcoord;
uniform mat4 view_projection;
out vec3 world_normal;
out vec2 uv;
out vec3 world_position;
void main(){uv=texcoord;world_position=(world*vec4(position,1.0)).xyz;world_normal=transpose(inverse(mat3(world)))*normal;gl_Position=view_projection*vec4(world_position,1.0);}
"#;
const FRAGMENT: &str = r#"#version 330 core
in vec3 world_normal;
uniform vec4 base_color;
in vec2 uv;
uniform sampler2D color_map;
uniform bool has_texture;
in vec3 world_position;
uniform vec3 sun_direction, sun_color, sky_color, ground_color;
uniform float exposure;
uniform vec3 camera_position;
uniform vec2 material_factors;
uniform bool has_shadow;
uniform sampler2DShadow shadow_map;
uniform mat4 light_matrix;
uniform vec2 shadow_bias;
out vec4 color;
float visibility(vec3 n) {
    if(!has_shadow) return 1.0;
    vec4 projected=light_matrix*vec4(world_position,1.0);
    vec3 coord=projected.xyz/projected.w*0.5+0.5;
    if(any(lessThan(coord,vec3(0.0)))||any(greaterThan(coord,vec3(1.0)))) return 1.0;
    float bias=max(shadow_bias.x,shadow_bias.y*(1.0-max(dot(n,sun_direction),0.0)));
    vec2 texel=1.0/vec2(textureSize(shadow_map,0));
    float visible=0.0;
    float weight_sum=0.0;
    for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
        vec2 sample_uv=coord.xy+vec2(x,y)*texel;
        float weight=(x==0?2.0:1.0)*(y==0?2.0:1.0);
        visible+=weight*(any(lessThan(sample_uv,vec2(0.0)))||any(greaterThan(sample_uv,vec2(1.0)))?1.0:texture(shadow_map,vec3(sample_uv,coord.z-bias)));
        weight_sum+=weight;
    }
    return visible/weight_sum;
}
void main(){
    vec3 n=normalize(world_normal);
    float sun=max(dot(n,sun_direction),0.0);
    vec3 sky=mix(ground_color,sky_color,n.y*0.5+0.5);
    vec4 albedo=base_color;
    if(has_texture) albedo*=texture(color_map,uv);
    // Cook-Torrance BRDF: GGX distribution, Schlick Fresnel and Smith geometry.
    vec3 to_eye=camera_position-world_position;
    vec3 v=length(to_eye)>0.00001?normalize(to_eye):n;
    vec3 l=normalize(sun_direction);
    vec3 sum_direction=v+l;
    vec3 h=length(sum_direction)>0.00001?normalize(sum_direction):n;
    float nv=max(dot(n,v),0.0001);
    float nh=max(dot(n,h),0.0);
    float vh=max(dot(v,h),0.0);
    float metal=material_factors.x;
    float rough=material_factors.y;
    float alpha=rough*rough;
    float alpha2=alpha*alpha;
    float denom=nh*nh*(alpha2-1.0)+1.0;
    float distribution=alpha2/(3.14159265*denom*denom);
    float k=(rough+1.0)*(rough+1.0)/8.0;
    float geometry=(nv/(nv*(1.0-k)+k))*(sun/(sun*(1.0-k)+k));
    vec3 f0=mix(vec3(0.04),albedo.rgb,metal);
    vec3 fresnel=f0+(1.0-f0)*pow(1.0-vh,5.0);
    vec3 specular=distribution*geometry*fresnel/max(4.0*nv*sun,0.0001);
    vec3 diffuse=(1.0-fresnel)*(1.0-metal)*albedo.rgb/3.14159265;
    vec3 direct=(diffuse+specular)*sun_color*sun*visibility(n);
    // Low-cost hemisphere environment approximation; no extra render pass.
    vec3 reflected=reflect(-v,n);
    vec3 environment=mix(ground_color,sky_color,reflected.y*0.5+0.5);
    vec3 ambient=sky*albedo.rgb*(1.0-metal)
        +environment*f0*(1.0-0.5*rough);
    vec3 linear=(ambient+direct)*exposure;
    vec3 mapped=clamp((linear*(2.51*linear+0.03))/(linear*(2.43*linear+0.59)+0.14),0.0,1.0);
    color=vec4(pow(mapped,vec3(1.0/2.2)),1.0);
}
"#;
