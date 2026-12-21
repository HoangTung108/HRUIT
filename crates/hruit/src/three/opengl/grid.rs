//! Editor-only infinite XZ grid: ray-plane shader, derivative AA, depth-tested.
use super::*;
use crate::three::PerspectiveCamera;
pub struct GridRenderer {
    gl: Arc<glow::Context>,
    program: glow::Program,
    vao: glow::VertexArray,
}
impl GridRenderer {
    /// # Safety
    /// Context must be current through construction, draw and drop.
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
    /// # Safety
    /// Current context and a populated depth buffer required. Draw after geometry.
    /// Mutates blend/depth/cull/program state; never writes depth or shadows.
    pub unsafe fn draw(&self, camera: PerspectiveCamera) -> Result<(), String> {
        let vp = camera.view_projection()?;
        let gl = &self.gl;
        gl.use_program(Some(self.program));
        gl.bind_vertex_array(Some(self.vao));
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.program, "vp").as_ref(),
            false,
            &vp.to_cols_array(),
        );
        gl.uniform_matrix_4_f32_slice(
            gl.get_uniform_location(self.program, "inverse_vp").as_ref(),
            false,
            &vp.inverse().to_cols_array(),
        );
        let spacing = 10_f32.powf((camera.world.w_axis.y.abs().max(1.) * 0.2).log10().floor());
        gl.uniform_1_f32(
            gl.get_uniform_location(self.program, "spacing").as_ref(),
            spacing,
        );
        gl.enable(glow::DEPTH_TEST);
        gl.depth_func(glow::LEQUAL);
        gl.depth_mask(false);
        gl.disable(glow::CULL_FACE);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.depth_mask(true);
        gl.disable(glow::BLEND);
        gl.bind_vertex_array(None);
        Ok(())
    }
}
impl Drop for GridRenderer {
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
uniform mat4 vp,inverse_vp;
uniform float spacing;
float lines(vec2 coord){vec2 width=max(fwidth(coord),vec2(0.00001));vec2 d=abs(fract(coord-0.5)-0.5)/width;return 1.0-clamp(min(d.x,d.y),0.0,1.0);}
void main(){
    vec4 n=inverse_vp*vec4(ndc,-1.0,1.0),f=inverse_vp*vec4(ndc,1.0,1.0);
    vec3 a=n.xyz/n.w,b=f.xyz/f.w;
    float denominator=b.y-a.y;
    if(abs(denominator)<0.000001)discard;
    float t=-a.y/denominator;
    if(t<0.0||t>1.0)discard;
    vec3 p=mix(a,b,t);
    vec4 clip=vp*vec4(p,1.0);
    gl_FragDepth=clip.z/clip.w*0.5+0.5;
    float minor=lines(p.xz/spacing),major=lines(p.xz/(spacing*10.0));
    vec2 derivative=max(fwidth(p.xz),vec2(0.00001));
    float xaxis=1.0-clamp(abs(p.z)/derivative.y,0.0,1.0);
    float zaxis=1.0-clamp(abs(p.x)/derivative.x,0.0,1.0);
    vec3 tint=mix(vec3(0.55,0.65,0.67),vec3(0.9,0.3,0.25),xaxis);
    tint=mix(tint,vec3(0.3,0.55,0.95),zaxis);
    float fade=exp(-length(p-a)/(spacing*180.0));
    float alpha=max(max(minor*0.3,major*0.55),max(xaxis,zaxis)*0.8)*fade;
    if(alpha<0.005)discard;
    color=vec4(tint,alpha);
}
"#;
