use super::ComponentHooks;
/// Opaque PBR parameters. Base color is linear RGB.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct PbrMaterialComponent { pub base_color:[f32;4], pub metallic:f32, pub roughness:f32 }
impl Default for PbrMaterialComponent { fn default()->Self { Self {base_color:[0.3,0.65,0.48,1.],metallic:0.,roughness:0.7} } }
impl ComponentHooks for PbrMaterialComponent {}
impl PbrMaterialComponent {
    pub fn to_material(self)->Result<crate::three::Material,&'static str> {
        if self.base_color.iter().any(|v|!v.is_finite() || *v<0.) || !self.metallic.is_finite() || !self.roughness.is_finite() { return Err("Invalid PBR material"); }
        Ok(crate::three::Material {base_color:self.base_color,metallic:self.metallic.clamp(0.,1.),roughness:self.roughness.clamp(0.045,1.),base_texture:None})
    }
}
