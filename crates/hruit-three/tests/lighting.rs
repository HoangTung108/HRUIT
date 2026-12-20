use hruit_three::{
    lighting::{Lighting, ShadowSettings},
    Aabb, Vec3,
};

#[test]
fn sun_camera_contains_scene_and_handles_vertical_sun() {
    let light = Lighting {
        direction: Vec3::Y,
        ..Default::default()
    };
    let bounds = Aabb {
        min: Vec3::splat(-2.),
        max: Vec3::splat(2.),
    };
    let matrix = light.shadow_matrix(bounds).unwrap();
    for x in [-2., 2.] {
        for y in [-2., 2.] {
            for z in [-2., 2.] {
                assert!(
                    matrix
                        .project_point3(Vec3::new(x, y, z))
                        .abs()
                        .max_element()
                        <= 1.
                );
            }
        }
    }
    assert!(Lighting {
        direction: Vec3::ZERO,
        ..light
    }
    .validate()
    .is_err());
    assert!(ShadowSettings {
        resolution: 1000,
        ..Default::default()
    }
    .validate()
    .is_err());
    assert!(ShadowSettings {
        bias: f32::NAN,
        ..Default::default()
    }
    .validate()
    .is_err());
}
