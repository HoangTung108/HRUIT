use hruit::editor::EditorSession;
use hruit::engine::{Application, ComponentContext, ComponentHooks, Engine, Resources};
use hruit::graphics::Vec3;

struct Counter(u32);
impl ComponentHooks for Counter {
    fn on_update(&mut self, _: &mut ComponentContext) {
        self.0 += 1;
    }
}
struct Game;
impl Application for Game {}

struct StopAfter(u32);
impl Application for StopAfter {
    fn update(&mut self, engine: &mut Engine) {
        self.0 += 1;
        if self.0 == 3 {
            engine.request_exit();
        }
    }
}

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

#[test]
fn run_forever_has_explicit_exit_lifecycle() {
    let mut engine = Engine::new();
    engine.time.fixed_delta = 0.0001;
    let mut app = StopAfter(0);
    engine.run_forever(&mut app);
    assert!(engine.exit_requested());
    assert_eq!(app.0, 3);
}

#[test]
fn editor_session_supports_selection_and_undo_redo() {
    let mut editor = EditorSession::new();
    let scene = editor.scenes.create("Main");
    let object = editor.scenes.get_mut(scene).unwrap().spawn("Cube");
    assert!(editor.select(scene, object));
    assert!(editor.move_selected(Vec3::new(2.0, 0.0, 0.0)));
    assert_eq!(
        editor
            .scenes
            .get(scene)
            .unwrap()
            .get(object)
            .unwrap()
            .transform()
            .translation
            .x,
        2.0
    );
    assert!(editor.undo());
    assert_eq!(
        editor
            .scenes
            .get(scene)
            .unwrap()
            .get(object)
            .unwrap()
            .transform()
            .translation
            .x,
        0.0
    );
    assert!(editor.redo());
    assert_eq!(
        editor
            .scenes
            .get(scene)
            .unwrap()
            .get(object)
            .unwrap()
            .transform()
            .translation
            .x,
        2.0
    );
}
