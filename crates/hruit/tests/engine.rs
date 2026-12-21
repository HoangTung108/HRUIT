use hruit::editor::EditorSession;
use hruit::engine::{Application, ComponentContext, ComponentHooks, Engine, Resources};
use hruit::graphics::{Quat, Vec3};

#[test]
fn invalid_scale_is_rejected_without_moving_object_or_creating_undo() {
    let mut editor = EditorSession::new();
    let scene = editor.scenes.create("Scale");
    let id = editor.scenes.get_mut(scene).unwrap().spawn("Cube");
    editor.select(scene, id);
    for scale in [
        Vec3::new(-1., 1., 1.),
        Vec3::ZERO,
        Vec3::new(f32::NAN, 1., 1.),
    ] {
        assert!(!editor.scale_selected(scale));
        assert!(!editor
            .scenes
            .get_mut(scene)
            .unwrap()
            .get_mut(id)
            .unwrap()
            .try_set_scale(scale));
    }
    assert!(!editor.can_undo());
    let object = editor.scenes.get(scene).unwrap().get(id).unwrap();
    assert_eq!(object.transform().scale, Vec3::new(1., 1., 1.));
    assert_eq!(object.transform().translation, Vec3::ZERO);
}

#[test]
fn world_matrix_preserves_nonuniform_parent_scale_with_rotated_child() {
    let mut scenes = hruit::engine::SceneManager::default();
    let sid = scenes.create("Affine");
    let scene = scenes.get_mut(sid).unwrap();
    let parent = scene.spawn("Parent");
    let child = scene.spawn("Child");
    scene
        .get_mut(parent)
        .unwrap()
        .set_scale(Vec3::new(2., 1., 3.));
    scene
        .get_mut(child)
        .unwrap()
        .set_rotation(Quat::from_axis_angle(Vec3::new(0., 0., 1.), 0.7));
    scene.set_parent(child, Some(parent));
    let expected = hruit::three::Mat4::from_scale(hruit::three::Vec3::new(2., 1., 3.))
        * hruit::three::Mat4::from_rotation_z(0.7);
    for (actual, expected) in scene
        .world_matrix(child)
        .unwrap()
        .to_cols_array()
        .into_iter()
        .zip(expected.to_cols_array())
    {
        assert!((actual - expected).abs() < 0.00001);
    }
}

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

#[test]
fn editor_session_undoes_rotation_and_scale() {
    let mut editor = EditorSession::new();
    let scene = editor.scenes.create("Main");
    let object = editor.scenes.get_mut(scene).unwrap().spawn("Cube");
    editor.select(scene, object);
    let rotation = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 1.0);
    assert!(editor.rotate_selected(rotation));
    assert!(editor.scale_selected(Vec3::new(2.0, 2.0, 2.0)));
    assert_eq!(
        editor
            .scenes
            .get(scene)
            .unwrap()
            .get(object)
            .unwrap()
            .transform()
            .scale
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
            .scale
            .x,
        1.0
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
            .rotation,
        Quat::default()
    );
}

#[test]
fn scene_world_transform_composes_parent_rotation_and_scale() {
    let mut scenes = hruit::engine::SceneManager::default();
    let scene = scenes.create("Hierarchy");
    let parent = scenes.get_mut(scene).unwrap().spawn("Parent");
    let child = scenes.get_mut(scene).unwrap().spawn("Child");
    scenes
        .get_mut(scene)
        .unwrap()
        .get_mut(parent)
        .unwrap()
        .set_position(Vec3::new(10.0, 0.0, 0.0));
    scenes
        .get_mut(scene)
        .unwrap()
        .get_mut(parent)
        .unwrap()
        .set_scale(Vec3::new(2.0, 2.0, 2.0));
    scenes
        .get_mut(scene)
        .unwrap()
        .get_mut(child)
        .unwrap()
        .set_position(Vec3::new(1.0, 0.0, 0.0));
    assert!(scenes
        .get_mut(scene)
        .unwrap()
        .set_parent(child, Some(parent)));
    let world = scenes.get(scene).unwrap().world_transform(child).unwrap();
    assert_eq!(world.position, Vec3::new(12.0, 0.0, 0.0));
}
