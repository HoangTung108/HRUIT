use hruit::engine::{Vector2, Vector3, Quaternion};
#[test]
fn movement_and_rotation() {
    let mut p = Vector3::ZERO;
    p += Vector3::Z * 3.0;
    p -= Vector3::X;
    p *= 2.0;
    p /= 2.0;
    assert_eq!(p, Vector3::new(-1.0,0.0,3.0));
    assert_eq!(-Vector3::Y, Vector3::new(0.0,-1.0,0.0));
    assert_eq!(2.0*Vector2::new(1.0,2.0),Vector2::new(2.0,4.0));
    let q=Quaternion::from_axis_angle(Vector3::Y,std::f32::consts::FRAC_PI_2);
    assert!((q*Vector3::Z-Vector3::X).length()<1e-5);
    assert!(((q*q)*Vector3::Z+Vector3::Z).length()<1e-5);
}
