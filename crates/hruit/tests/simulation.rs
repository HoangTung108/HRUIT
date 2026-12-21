use hruit::{
    engine::simulation::Simulation,
    engine::{BoxColliderComponent, RigidbodyComponent, SceneManager},
    graphics::Vec3,
};
use std::collections::HashMap;

#[test]
fn trigger_transitions_keep_object_ids_and_clear_between_steps() {
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Events");
    let scene = scenes.get_mut(sid).unwrap();
    let sensor = scene.spawn("Sensor");
    scene
        .get_mut(sensor)
        .unwrap()
        .add_component(BoxColliderComponent {
            is_trigger: true,
            ..Default::default()
        });
    let body = scene.spawn("Body");
    scene
        .get_mut(body)
        .unwrap()
        .add_component(BoxColliderComponent::default());
    scene
        .get_mut(body)
        .unwrap()
        .add_component(RigidbodyComponent {
            use_gravity: false,
            linear_damping: 0.,
            ..Default::default()
        });
    let mut sim = Simulation::from_scene(scene, &HashMap::new()).unwrap();
    sim.step(scene, 1. / 60.).unwrap();
    assert_eq!(sim.events().len(), 1);
    let enter = sim.events()[0];
    assert!(enter.started && enter.is_trigger);
    assert!((enter.a == body && enter.b == sensor) || (enter.b == body && enter.a == sensor));
    sim.step(scene, 0.).unwrap();
    assert!(sim.events().is_empty());
    sim.apply_impulse(body, Vec3::new(5., 0., 0.)).unwrap();
    let mut exits = 0;
    for _ in 0..60 {
        sim.step(scene, 1. / 60.).unwrap();
        exits += sim
            .events()
            .iter()
            .filter(|e| !e.started && e.is_trigger)
            .count();
    }
    assert_eq!(exits, 1);
}

#[test]
fn collision_masks_require_both_sides_to_accept_membership() {
    for (mask, expect_event) in [(0, false), (1, true)] {
        let mut scenes = SceneManager::default();
        let sid = scenes.create("Layers");
        let scene = scenes.get_mut(sid).unwrap();
        let sensor = scene.spawn("Layer two");
        scene
            .get_mut(sensor)
            .unwrap()
            .add_component(BoxColliderComponent {
                is_trigger: true,
                collision_layer: 2,
                collision_mask: mask,
                ..Default::default()
            });
        let body = scene.spawn("Layer one");
        scene
            .get_mut(body)
            .unwrap()
            .add_component(BoxColliderComponent {
                collision_layer: 1,
                collision_mask: 2,
                ..Default::default()
            });
        scene
            .get_mut(body)
            .unwrap()
            .add_component(RigidbodyComponent {
                use_gravity: false,
                ..Default::default()
            });
        let mut sim = Simulation::from_scene(scene, &HashMap::new()).unwrap();
        sim.step(scene, 1. / 60.).unwrap();
        assert_eq!(!sim.events().is_empty(), expect_event);
    }
}

#[test]
fn moving_convex_object_collider_and_static_trigger_are_bound_correctly() {
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Convex");
    let scene = scenes.get_mut(sid).unwrap();
    let sensor = scene.spawn("Sensor");
    scene
        .get_mut(sensor)
        .unwrap()
        .add_component(BoxColliderComponent {
            size: hruit::three::Vec3::new(10., 1., 10.),
            is_trigger: true,
            ..Default::default()
        });
    let mesh = hruit::three::Mesh {
        vertices: [
            [-0.5, -0.5, -0.5],
            [0.5, -0.5, -0.5],
            [0.5, 0.5, -0.5],
            [-0.5, 0.5, -0.5],
            [-0.5, -0.5, 0.5],
            [0.5, -0.5, 0.5],
            [0.5, 0.5, 0.5],
            [-0.5, 0.5, 0.5],
        ]
        .into_iter()
        .map(|position| hruit::three::Vertex {
            position,
            normal: [0., 1., 0.],
            uv: [0., 0.],
        })
        .collect(),
        indices: vec![],
    };
    let mut collider = hruit::engine::ObjectColliderComponent::from_mesh(0, &mesh).unwrap();
    collider.convex = true;
    let id = scene.spawn("Convex");
    let object = scene.get_mut(id).unwrap();
    object.set_position(Vec3::new(0., 2., 0.));
    object.add_component(RigidbodyComponent::default());
    object.add_component(collider);
    let mut sim = Simulation::from_scene(scene, &HashMap::from([(0, mesh)])).unwrap();
    for _ in 0..120 {
        sim.step(scene, 1. / 60.).unwrap();
    }
    assert!(scene.get(id).unwrap().transform().translation.y < -1.);
}

#[test]
fn object_collider_uses_registered_triangle_mesh() {
    use hruit::three::{Mesh, Vertex};
    let mesh = Mesh {
        vertices: [[-5., 0., -5.], [5., 0., -5.], [5., 0., 5.], [-5., 0., 5.]]
            .into_iter()
            .map(|position| Vertex {
                position,
                normal: [0., 1., 0.],
                uv: [0., 0.],
            })
            .collect(),
        indices: vec![0, 2, 1, 0, 3, 2],
    };
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Mesh");
    let scene = scenes.get_mut(sid).unwrap();
    let floor = scene.spawn("Imported mesh");
    scene
        .get_mut(floor)
        .unwrap()
        .add_component(hruit::engine::ObjectColliderComponent::from_mesh(42, &mesh).unwrap());
    let id = scene.spawn("Body");
    scene
        .get_mut(id)
        .unwrap()
        .set_position(Vec3::new(0., 2., 0.));
    scene
        .get_mut(id)
        .unwrap()
        .add_component(RigidbodyComponent::default());
    scene
        .get_mut(id)
        .unwrap()
        .add_component(BoxColliderComponent::default());
    let mut sim = Simulation::from_scene(scene, &HashMap::from([(42, mesh)])).unwrap();
    for _ in 0..180 {
        sim.step(scene, 1. / 60.).unwrap();
    }
    assert!((scene.get(id).unwrap().transform().translation.y - 0.5).abs() < 0.05);
}

#[test]
fn dynamic_body_falls_and_restores_without_implicit_ground() {
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Physics");
    let scene = scenes.get_mut(sid).unwrap();
    let id = scene.spawn("Box");
    let object = scene.get_mut(id).unwrap();
    object.set_position(Vec3::new(0., 2., 0.));
    object.add_component(RigidbodyComponent::default());
    object.add_component(BoxColliderComponent::default());
    let mut sim = Simulation::from_scene(scene, &HashMap::new()).unwrap();
    for _ in 0..120 {
        sim.step(scene, 1. / 60.).unwrap();
    }
    assert!(scene.get(id).unwrap().transform().translation.y < -1.);
    sim.restore(scene);
    assert_eq!(scene.get(id).unwrap().transform().translation.y, 2.);
    assert_eq!(
        scene
            .get(id)
            .unwrap()
            .get_component::<RigidbodyComponent>()
            .unwrap()
            .velocity,
        Vec3::ZERO
    );
}

#[test]
fn explicit_static_collider_supports_a_dynamic_box() {
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Contacts");
    let scene = scenes.get_mut(sid).unwrap();
    let floor = scene.spawn("Explicit floor");
    scene
        .get_mut(floor)
        .unwrap()
        .set_position(Vec3::new(0., -0.5, 0.));
    scene
        .get_mut(floor)
        .unwrap()
        .add_component(BoxColliderComponent {
            size: hruit::three::Vec3::new(10., 1., 10.),
            ..Default::default()
        });
    let id = scene.spawn("Dynamic");
    let object = scene.get_mut(id).unwrap();
    object.set_position(Vec3::new(0., 3., 0.));
    object.add_component(RigidbodyComponent::default());
    object.add_component(BoxColliderComponent::default());
    let mut sim = Simulation::from_scene(scene, &HashMap::new()).unwrap();
    let mut contact_enter = false;
    for _ in 0..240 {
        sim.step(scene, 1. / 60.).unwrap();
        contact_enter |= sim.events().iter().any(|event| {
            event.started
                && !event.is_trigger
                && ((event.a == floor && event.b == id) || (event.b == floor && event.a == id))
        });
    }
    assert!(contact_enter, "solid contact must emit Collision Enter");
    let y = scene.get(id).unwrap().transform().translation.y;
    assert!((y - 0.5).abs() < 0.05, "resting height: {y}");
    assert!(
        scene
            .get(id)
            .unwrap()
            .get_component::<RigidbodyComponent>()
            .unwrap()
            .velocity
            .y
            .abs()
            < 0.1
    );
}

#[test]
fn no_gravity_body_moves_only_after_impulse() {
    let mut scenes = SceneManager::default();
    let sid = scenes.create("Impulse");
    let scene = scenes.get_mut(sid).unwrap();
    let id = scene.spawn("Body");
    scene
        .get_mut(id)
        .unwrap()
        .add_component(RigidbodyComponent {
            use_gravity: false,
            mass: 2.,
            ..Default::default()
        });
    let mut sim = Simulation::from_scene(scene, &HashMap::new()).unwrap();
    sim.step(scene, 1. / 60.).unwrap();
    assert_eq!(scene.get(id).unwrap().transform().translation, Vec3::ZERO);
    sim.apply_impulse(id, Vec3::new(2., 0., 0.)).unwrap();
    sim.step(scene, 1. / 60.).unwrap();
    assert!(scene.get(id).unwrap().transform().translation.x > 0.);
    assert_eq!(scene.get(id).unwrap().transform().translation.y, 0.);
}
