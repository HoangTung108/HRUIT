use hruit_three::{winding_batches, Instance, Mat4, Vec3};
#[test]
fn reflected_instances_have_separate_raster_winding() {
    let instances = vec![
        Instance {
            mesh: 0,
            material: 0,
            world: Mat4::IDENTITY,
        },
        Instance {
            mesh: 0,
            material: 0,
            world: Mat4::from_scale(Vec3::new(-1., 1., 1.)),
        },
    ];
    let groups = winding_batches(&instances);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[&(0, 0, false)].len(), 1);
    assert_eq!(groups[&(0, 0, true)].len(), 1);
}
