use hruit::engine::Mathf;
#[test]
fn unity_math_api_is_deterministic() {
    assert_eq!(Mathf::clamp01(2.0), 1.0);
    assert_eq!(Mathf::lerp(0.0, 10.0, 0.5), 5.0);
    assert!(Mathf::approximately(1.0, 1.000001));
}
