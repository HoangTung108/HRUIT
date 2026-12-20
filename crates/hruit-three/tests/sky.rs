use hruit_three::{opengl::SkySettings, Mat4, PerspectiveCamera, Vec3};

#[test]
fn sky_rejects_invalid_parameters() {
    assert!(SkySettings::default().validate().is_ok());
    assert!(SkySettings {
        sun_direction: Vec3::ZERO,
        ..Default::default()
    }
    .validate()
    .is_err());
    assert!(SkySettings {
        exposure: f32::NAN,
        ..Default::default()
    }
    .validate()
    .is_err());
}

#[test]
fn sky_camera_rotation_survives_translation_removal() {
    let mut first = PerspectiveCamera::default();
    first
        .look_at(Vec3::new(3., 2., 5.), Vec3::ZERO, Vec3::Y)
        .unwrap();
    let mut moved = first;
    moved.world = Mat4::from_translation(Vec3::new(100., 20., -50.)) * moved.world;
    first.world.w_axis = glam::Vec4::W;
    moved.world.w_axis = glam::Vec4::W;
    assert_eq!(
        first.view_projection().unwrap(),
        moved.view_projection().unwrap()
    );
}
