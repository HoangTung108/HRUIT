//! Import boundary: metres, right-handed Y-up, no recentering or auto-fit scaling.
use crate::three::{Mat4, Mesh, Model, Vec3, Vertex};
use glam::Mat3;

pub struct SourceSpace {
    pub meters_per_unit: f32,
    pub basis_to_engine: Mat3,
}
impl SourceSpace {
    pub fn engine() -> Self {
        Self {
            meters_per_unit: 1.,
            basis_to_engine: Mat3::IDENTITY,
        }
    }
    /// Blender raw Z-up data: (x,y,z) -> (x,z,-y). Not for already exported glTF.
    pub fn blender(unit_scale: f32) -> Self {
        Self {
            meters_per_unit: unit_scale,
            basis_to_engine: Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y),
        }
    }
    /// FBX UnitScaleFactor is centimetres per source unit. The parser/adapter must
    /// resolve its actual axis metadata/pivots, not guess from the exporting app.
    pub fn fbx(unit_scale_factor_cm: f32, basis_to_engine: Mat3) -> Self {
        Self {
            meters_per_unit: unit_scale_factor_cm * 0.01,
            basis_to_engine,
        }
    }
    fn matrix(&self) -> Result<Mat4, String> {
        if !self.meters_per_unit.is_finite()
            || self.meters_per_unit <= 0.
            || !self.basis_to_engine.is_finite()
            || !(self.basis_to_engine.transpose() * self.basis_to_engine)
                .abs_diff_eq(Mat3::IDENTITY, 1e-5)
        {
            return Err("Invalid source units/orthonormal basis".into());
        }
        Ok(Mat4::from_mat3(self.basis_to_engine)
            * Mat4::from_scale(Vec3::splat(self.meters_per_unit)))
    }
}

/// Converts coordinates once and bakes reflection into shared mesh variants.
/// Keeps full affine matrices (including shear), pivots/origin and world placement.
/// Resulting instance determinants are positive; authoring scale can stay positive.
pub fn normalize_model(model: &mut Model, source: SourceSpace) -> Result<(), String> {
    let conversion = source.matrix()?;
    let inverse = conversion.inverse();
    let reflection = Mat4::from_scale(Vec3::new(-1., 1., 1.));
    let mut meshes = Vec::new();
    let mut mapping = std::collections::HashMap::new();
    let mut instances = Vec::new();
    let mut elements = 0usize;
    for instance in &model.instances {
        let determinant = instance.world.determinant();
        if !instance.world.is_finite() || !determinant.is_finite() || determinant.abs() < 1e-10 {
            return Err("Invalid import transform".into());
        }
        let mirrored = determinant < 0.;
        let mesh_index = if let Some(&id) = mapping.get(&(instance.mesh, mirrored)) {
            id
        } else {
            let mesh = model
                .meshes
                .get(instance.mesh)
                .ok_or("Invalid imported mesh handle")?;
            elements += mesh.vertices.len() + mesh.indices.len();
            if elements > 4_000_000 {
                return Err("Normalized geometry exceeds budget".into());
            }
            let bake = conversion * if mirrored { reflection } else { Mat4::IDENTITY };
            let normal_matrix = bake.inverse().transpose();
            let mut vertices = Vec::with_capacity(mesh.vertices.len());
            for vertex in &mesh.vertices {
                let position = bake.transform_point3(Vec3::from(vertex.position));
                let normal = normal_matrix
                    .transform_vector3(Vec3::from(vertex.normal))
                    .normalize_or_zero();
                if !position.is_finite() || !normal.is_finite() {
                    return Err("Non-finite converted geometry".into());
                }
                vertices.push(Vertex {
                    position: position.to_array(),
                    normal: normal.to_array(),
                    uv: vertex.uv,
                });
            }
            let mut indices = mesh.indices.clone();
            if indices.len() % 3 != 0
                || indices
                    .iter()
                    .any(|&index| index as usize >= vertices.len())
            {
                return Err("Invalid triangle indices".into());
            }
            if bake.determinant() < 0. {
                for triangle in indices.chunks_exact_mut(3) {
                    triangle.swap(1, 2);
                }
            }
            let id = meshes.len();
            meshes.push(Mesh { vertices, indices });
            mapping.insert((instance.mesh, mirrored), id);
            id
        };
        let world = conversion
            * instance.world
            * if mirrored { reflection } else { Mat4::IDENTITY }
            * inverse;
        if !world.is_finite() || world.determinant() <= 0. {
            return Err("Normalization failed".into());
        }
        instances.push(crate::three::Instance {
            mesh: mesh_index,
            material: instance.material,
            world,
        });
    }
    model.meshes = meshes;
    model.instances = instances;
    Ok(())
}
