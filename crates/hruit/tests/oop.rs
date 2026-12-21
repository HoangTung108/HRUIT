use hruit::engine::{GameObjectBuilder, Prefab, SceneManager};
use hruit::engine::component::ComponentHooks;

#[derive(Default)] struct Health { value: i32 }
impl ComponentHooks for Health {}

#[test]
fn builder_and_prefab_create_composed_objects() {
    let mut scenes = SceneManager::default();
    let scene_id = scenes.create("Sample");
    let scene = scenes.get_mut(scene_id).unwrap();
    let first = GameObjectBuilder::new("Player").with_component(scene, Health { value: 100 });
    let second = Prefab::new("Enemy", Health { value: 50 }).instantiate(scene);
    assert_eq!(scene.get(first).unwrap().name(), "Player");
    assert_eq!(scene.get(second).unwrap().component_count(), 1);
    assert_eq!(scene.get(first).unwrap().get_component::<Health>().unwrap().value, 100);
}
