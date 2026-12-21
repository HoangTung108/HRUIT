use hruit::hra::{HraError, HraOptions, HraPackage};

#[test]
fn hra_roundtrip_encrypts_and_validates_paths() {
    let key = [42u8; 32];
    let mut package = HraPackage::new();
    package.add("assets/data.bin", vec![1, 2, 3, 4]).unwrap();
    let encoded = package
        .encode(HraOptions { encrypt: true }, Some(&key))
        .unwrap();
    assert_ne!(&encoded[38..], &[1, 2, 3, 4]);
    let decoded = HraPackage::decode(&encoded, Some(&key)).unwrap();
    assert_eq!(decoded.entries[0].bytes, vec![1, 2, 3, 4]);
    assert!(matches!(
        package.add("../escape", vec![]),
        Err(HraError::InvalidPath)
    ));
}
