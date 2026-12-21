use hruit::{
    engine::{
        CameraComponent, ColliderComponent, LightComponent, MeshRendererComponent,
        RigidbodyComponent, SceneManager,
    },
    graphics::{Quat, Vec3},
    space::{Bounds, Plane, Ray, Space, Transform3d},
};

#[test]
fn world_and_local_points_are_reversible() {
    let transform = Transform3d {
        position: Vec3::new(10.0, 2.0, -1.0),
        scale: Vec3::new(2.0, 2.0, 2.0),
        ..Default::default()
    };
    let local = Vec3::new(1.0, 3.0, -2.0);
    assert_eq!(
        transform.inverse_transform_point(transform.transform_point(local)),
        local
    );
    assert_eq!(
        transform
            .translated(Vec3::new(1.0, 0.0, 0.0), Space::World)
            .position
            .x,
        11.0
    );
}

#[test]
fn local_translation_and_rotation_use_transform_space() {
    let transform = Transform3d {
        rotation: Quat {
            x: 0.0,
            y: 0.0,
            z: std::f32::consts::FRAC_1_SQRT_2,
            w: std::f32::consts::FRAC_1_SQRT_2,
        },
        ..Default::default()
    };
    let moved = transform.translated(Vec3::new(1.0, 0.0, 0.0), Space::Local);
    assert!((moved.position.y - 1.0).abs() < 0.0001);
    let point = transform.transform_point(Vec3::new(1.0, 0.0, 0.0));
    assert!((point.y - 1.0).abs() < 0.0001);
    let local = transform.inverse_transform_point(point);
    assert!((local.x - 1.0).abs() < 0.0001);
}

#[test]
fn standard_components_attach_to_game_object() {
    let mut scenes = SceneManager::default();
    let scene_id = scenes.create("Test");
    let id = scenes.get_mut(scene_id).unwrap().spawn("Player");
    let object = scenes.get_mut(scene_id).unwrap().get_mut(id).unwrap();
    object.add_component(CameraComponent::default());
    object.add_component(MeshRendererComponent::default());
    object.add_component(LightComponent::default());
    object.add_component(RigidbodyComponent::default());
    object.add_component(ColliderComponent::default());
    assert!(object.has_component::<CameraComponent>());
    assert!(object.has_component::<ColliderComponent>());
}

#[test]
fn bounds_contains_points() {
    let bounds = Bounds {
        center: Vec3::ZERO,
        extents: Vec3::new(1.0, 1.0, 1.0),
    };
    assert!(bounds.contains(Vec3::new(0.5, 0.0, 0.0)));
    assert!(!bounds.contains(Vec3::new(2.0, 0.0, 0.0)));
}

#[test]
fn ray_picks_bounds_and_rejects_miss() {
    let bounds = Bounds {
        center: Vec3::ZERO,
        extents: Vec3::new(1.0, 1.0, 1.0),
    };
    let hit = Ray {
        origin: Vec3::new(0.0, 0.0, 5.0),
        direction: Vec3::new(0.0, 0.0, -1.0),
    };
    assert_eq!(hit.intersect_bounds(bounds), Some(4.0));
    assert_eq!(hit.at(4.0), Vec3::new(0.0, 0.0, 1.0));
    let miss = Ray {
        origin: Vec3::new(3.0, 0.0, 5.0),
        direction: Vec3::new(0.0, 0.0, -1.0),
    };
    assert_eq!(miss.intersect_bounds(bounds), None);
}

#[test]
fn ray_intersects_editor_plane() {
    let ray = Ray {
        origin: Vec3::new(0.0, 5.0, 0.0),
        direction: Vec3::new(0.0, -1.0, 0.0),
    };
    let plane = Plane {
        normal: Vec3::new(0.0, 1.0, 0.0),
        distance: 0.0,
    };
    assert_eq!(ray.intersect_plane(plane), Some(5.0));
    assert_eq!(ray.at(5.0), Vec3::ZERO);
}
