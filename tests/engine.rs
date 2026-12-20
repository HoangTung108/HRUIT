use hruit::engine::{Application, ComponentContext, ComponentHooks, Engine, Resources};

struct Counter(u32);
impl ComponentHooks for Counter {
    fn on_update(&mut self, _: &mut ComponentContext) {
        self.0 += 1;
    }
}
struct Game;
impl Application for Game {}

#[test]
fn game_object_owns_and_updates_components() {
    let mut engine = Engine::new();
    let scene = engine.scenes.create("Main");
    let object = engine.scenes.get_mut(scene).unwrap().spawn("Player");
    engine
        .scenes
        .get_mut(scene)
        .unwrap()
        .get_mut(object)
        .unwrap()
        .add_component(Counter(0));
    engine.run(&mut Game, Some(2));
    assert_eq!(
        engine
            .scenes
            .get(scene)
            .unwrap()
            .get(object)
            .unwrap()
            .get_component::<Counter>()
            .unwrap()
            .0,
        2
    );
}

#[test]
fn resources_are_type_safe() {
    let mut resources = Resources::default();
    resources.insert::<u32>(7);
    assert_eq!(resources.get::<u32>(), Some(&7));
    assert!(resources.get::<String>().is_none());
}
