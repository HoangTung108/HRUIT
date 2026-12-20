use hruit::engine::{ResourceError, ResourceKind, ResourceRegistry};

#[test]
fn resource_registry_is_bounded_and_path_safe() {
    let mut registry = ResourceRegistry::default();
    let id = registry
        .insert("models/cube.fbx", ResourceKind::Fbx, vec![1, 2, 3])
        .unwrap();
    assert_eq!(registry.get(id).unwrap().kind, ResourceKind::Fbx);
    assert!(matches!(
        registry.insert("../escape", ResourceKind::Binary, vec![]),
        Err(ResourceError::InvalidPath)
    ));
}
