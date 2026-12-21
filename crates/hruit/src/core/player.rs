//! Startup scene data and read-only resource mounting beside the application.
use crate::{
    graphics::Vec3,
    hra::HraPackage,
    renderer::Camera3d,
    three::{opengl::SkySettings, Mat4},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
pub const STARTUP_SCENE: &str = "__hruit/scene.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerScene {
    pub version: u32,
    pub camera_position: [f32; 3],
    pub camera_target: [f32; 3],
    pub fov: f32,
    pub near: f32,
    pub far: f32,
    pub objects: Vec<[f32; 16]>,
    /// Empty means legacy default material; otherwise exactly one per object.
    #[serde(default)]
    pub object_materials: Vec<crate::engine::PbrMaterialComponent>,
    pub light_direction: [f32; 3],
    pub light_color: [f32; 3],
    pub light_intensity: f32,
    pub shadows: bool,
    pub shadow_bias: f32,
    pub shadow_slope_bias: f32,
    pub sky_zenith: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub sky_ground: [f32; 3],
    pub exposure: f32,
    pub sun_glow: f32,
}
impl Default for PlayerScene {
    fn default() -> Self {
        let sky = SkySettings::default();
        Self {
            version: 1,
            camera_position: [0., 3., 7.],
            camera_target: [0., 0., 0.],
            fov: 60.,
            near: 0.1,
            far: 1000.,
            objects: vec![Mat4::IDENTITY.to_cols_array()],
            object_materials: vec![],
            light_direction: [0.4, 0.8, 0.5],
            light_color: [1., 1., 1.],
            light_intensity: 1.,
            shadows: true,
            shadow_bias: 0.0002,
            shadow_slope_bias: 0.001,
            sky_zenith: sky.zenith.to_array(),
            sky_horizon: sky.horizon.to_array(),
            sky_ground: sky.ground.to_array(),
            exposure: sky.exposure,
            sun_glow: sky.sun_intensity,
        }
    }
}
impl PlayerScene {
    pub fn validate(&self) -> Result<(), String> {
        if (!self.object_materials.is_empty() && self.object_materials.len()!=self.objects.len())
            || self.object_materials.iter().any(|m|m.to_material().is_err()) {
            return Err("Invalid object material table".into());
        }
        if self.version != 1 || self.objects.len() > 100_000 {
            return Err("Unsupported scene version or object limit".into());
        }
        let v = |a: [f32; 3]| crate::three::Vec3::from(a);
        if !v(self.camera_position).is_finite()
            || !v(self.camera_target).is_finite()
            || v(self.camera_position).distance_squared(v(self.camera_target)) < 1e-8
            || !self.fov.is_finite()
            || !(1.0..=170.).contains(&self.fov)
            || !self.near.is_finite()
            || !self.far.is_finite()
            || self.near <= 0.
            || self.far <= self.near
            || !v(self.light_color).is_finite()
            || v(self.light_color).min_element() < 0.
            || !self.light_intensity.is_finite()
            || self.light_intensity < 0.
            || !self.sun_glow.is_finite()
            || self.sun_glow < 0.
            || [self.shadow_bias, self.shadow_slope_bias]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
            || self.objects.iter().any(|m| {
                let m = Mat4::from_cols_array(m);
                !m.is_finite()
                    || !m.determinant().is_finite()
                    || m.determinant() <= 0.
                    || m.x_axis.w != 0.
                    || m.y_axis.w != 0.
                    || m.z_axis.w != 0.
                    || m.w_axis.w != 1.
            })
        {
            return Err("Invalid scene camera, transform or light".into());
        }
        self.sky().validate().map_err(str::to_string)
    }
    pub fn camera(&self) -> Camera3d {
        Camera3d {
            position: Vec3::new(
                self.camera_position[0],
                self.camera_position[1],
                self.camera_position[2],
            ),
            target: Vec3::new(
                self.camera_target[0],
                self.camera_target[1],
                self.camera_target[2],
            ),
            fov_degrees: self.fov,
            near: self.near,
            far: self.far,
            ..Default::default()
        }
    }
    /// Produces validated, deduplicated PBR batches for the Player renderer.
    pub fn render_data(&self) -> Result<(Vec<crate::three::Instance>,Vec<crate::three::Material>),String> {
        self.validate()?;
        let mut indices=std::collections::HashMap::new();
        let mut materials=Vec::new();
        let mut instances=Vec::with_capacity(self.objects.len());
        for (index,world) in self.objects.iter().enumerate() {
            let m=self.object_materials.get(index).copied().unwrap_or_default().to_material().map_err(str::to_string)?;
            let key=[m.base_color[0].to_bits(),m.base_color[1].to_bits(),m.base_color[2].to_bits(),m.base_color[3].to_bits(),m.metallic.to_bits(),m.roughness.to_bits()];
            let material=*indices.entry(key).or_insert_with(|| {let i=materials.len();materials.push(m);i});
            instances.push(crate::three::Instance {mesh:0,material,world:Mat4::from_cols_array(world)});
        }
        Ok((instances,materials))
    }
    pub fn sky(&self) -> SkySettings {
        SkySettings {
            zenith: self.sky_zenith.into(),
            horizon: self.sky_horizon.into(),
            ground: self.sky_ground.into(),
            sun_direction: self.light_direction.into(),
            sun_intensity: if self.light_intensity > 0. {
                self.sun_glow
            } else {
                0.
            },
            exposure: self.exposure,
        }
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let scene: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        scene.validate()?;
        Ok(scene)
    }
}
pub struct ResourceBundle {
    entries: BTreeMap<PathBuf, Vec<u8>>,
}
impl ResourceBundle {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        use std::io::Read;
        let mut bytes = Vec::new();
        file.take(512 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 512 * 1024 * 1024 {
            return Err("Resource bundle exceeds 512 MiB".into());
        }
        let archive = HraPackage::decode(&bytes, None).map_err(|e| e.to_string())?;
        let mut entries = BTreeMap::new();
        for entry in archive.entries {
            if entries.insert(entry.path, entry.bytes).is_some() {
                return Err("Duplicate resource path".into());
            }
        }
        Ok(Self { entries })
    }
    pub fn beside_executable() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Self::open(
            exe.parent()
                .ok_or("Executable has no parent")?
                .join("resources.hra"),
        )
    }
    pub fn get(&self, path: impl AsRef<Path>) -> Option<&[u8]> {
        self.entries.get(path.as_ref()).map(Vec::as_slice)
    }
    pub fn startup_scene(&self) -> Result<PlayerScene, String> {
        PlayerScene::decode(
            self.get(STARTUP_SCENE)
                .ok_or("Startup scene missing from resources.hra")?,
        )
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
