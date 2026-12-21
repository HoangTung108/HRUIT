//! Procedural sky environment; one fullscreen triangle, no cubemap asset required.
use super::*;
use crate::three::{PerspectiveCamera, Vec3};
#[derive(Clone, Copy, Debug)]
pub struct SkySettings {
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub ground: Vec3,
    pub sun_direction: Vec3,
    pub sun_intensity: f32,
    pub exposure: f32,
}
impl Default for SkySettings {
    fn default() -> Self {
        Self {
            zenith: Vec3::new(0.08, 0.28, 0.65),
            horizon: Vec3::new(0.65, 0.82, 0.95),
            ground: Vec3::new(0.12, 0.16, 0.19),
            sun_direction: Vec3::new(0.4, 0.8, 0.5).normalize(),
            sun_intensity: 3.,
            exposure: 1.,
        }
    }
}
impl SkySettings {
    pub fn validate(self) -> Result<(), &'static str> {
        if [self.zenith, self.horizon, self.ground]
            .iter()
            .any(|v| !v.is_finite() || v.min_element() < 0.)
            || !self.sun_direction.is_finite()
            || self.sun_direction.length_squared() < 1e-10
            || !self.sun_intensity.is_finite()
            || self.sun_intensity < 0.
            || !self.exposure.is_finite()
            || self.exposure <= 0.
        {
            return Err("Invalid sky settings");
        }
        Ok(())
    }
}
pub struct SkyRenderer {
    gl: Arc<glow::Context>,
    program: glow::Program,
    vao: glow::VertexArray,
}
impl SkyRenderer {
    /// # Safety
    /// Context must be current during construction, drawing and drop.
    pub unsafe fn new(gl: Arc<glow::Context>) -> Result<Self, String> {
        let program = super::program_sources(&gl, VERTEX, FRAGMENT)?;
        let vao = match gl.create_vertex_array() {
            Ok(v) => v,
            Err(e) => {
                gl.delete_program(program);
                return Err(e);
            }
        };
        Ok(Self { gl, program, vao })
    }
    /// Draw into the caller's current framebuffer/viewport, respecting scissor.
    /// # Safety
    /// Original context must be current. Mutates GL state; draw opaque geometry
    /// afterwards or restore depth/blend/cull state for other backends.
    pub unsafe fn draw(&self, camera: PerspectiveCamera, sky: SkySettings) -> Result<(), String> {
        sky.validate()?;
        camera.view_projection()?;
        // Remove translation before inversion: sky remains at infinite distance.
        let mut rotation_camera = camera;
        rotation_camera.world.w_axis = glam::Vec4::W;
        let inverse = rotation_camera.view_projection()?.inverse();
        let gl = &self.gl;
        gl.disable(glow::DEPTH_TEST);
        gl.depth_mask(false);
        gl.disable(glow::BLEND);
        gl.disable(glow::CULL_FACE);
        gl.use_program(Some(self.program));
        gl.bind_vertex_array(Some(self.vao));
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.program, "inverse_vp").as_ref(),
            false,
            &inverse.to_cols_array(),
        );
        for (name, value) in [
            ("zenith", sky.zenith),
            ("horizon", sky.horizon),
            ("ground", sky.ground),
            ("sun_direction", sky.sun_direction.normalize()),
        ] {
            gl.uniform_3_f32_slice(
                gl.get_uniform_location(self.program, name).as_ref(),
                &value.to_array(),
            );
        }
        gl.uniform_1_f32(
            gl.get_uniform_location(self.program, "sun_intensity")
                .as_ref(),
            sky.sun_intensity,
        );
        gl.uniform_1_f32(
            gl.get_uniform_location(self.program, "exposure").as_ref(),
            sky.exposure,
        );
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.bind_vertex_array(None);
        gl.depth_mask(true);
        Ok(())
    }
}
impl Drop for SkyRenderer {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_program(self.program);
        }
    }
}
const VERTEX: &str = r#"#version 330 core
out vec2 ndc;
void main(){vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));ndc=p*2.0-1.0;gl_Position=vec4(ndc,0.0,1.0);}
"#;
const FRAGMENT: &str = r#"#version 330 core
in vec2 ndc;out vec4 color;
uniform mat4 inverse_vp;
uniform vec3 zenith,horizon,ground,sun_direction;
uniform float sun_intensity,exposure;
void main(){
    vec4 p=inverse_vp*vec4(ndc,1.0,1.0);
    vec3 ray=normalize(p.xyz/p.w);
    vec3 linear=mix(horizon,ray.y>=0.0?zenith:ground,pow(abs(ray.y),0.45));
    float alignment=dot(ray,sun_direction);
    float disk=smoothstep(cos(0.009),cos(0.0045),alignment);
    float glow=pow(max(alignment,0.0),64.0)*0.08;
    linear+=(disk+glow)*vec3(1.0,0.85,0.6)*sun_intensity;
    linear*=exposure;
    vec3 mapped=clamp((linear*(2.51*linear+0.03))/(linear*(2.43*linear+0.59)+0.14),0.0,1.0);
    color=vec4(pow(mapped,vec3(1.0/2.2)),1.0);
}
"#;
