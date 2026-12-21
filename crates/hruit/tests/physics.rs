use hruit::graphics::{Vec2, Vec3};
use hruit::physics::{
    BodyType, Physics3dConfig, PhysicsConfig, PhysicsWorld, PhysicsWorld3d, RigidBody, RigidBody3d,
};

#[test]
fn fixed_step_applies_gravity_to_dynamic_body() {
    let mut world = PhysicsWorld::new(PhysicsConfig {
        gravity: Vec2::new(0.0, -10.0),
        fixed_dt: 0.1,
        solver_iterations: 1,
    });
    let id = world.spawn(RigidBody::default());
    world.step(0.1);
    assert!(world.body(id).unwrap().velocity.y < 0.0);
}

#[test]
fn static_body_does_not_move() {
    let mut world = PhysicsWorld::default();
    let id = world.spawn(RigidBody {
        body_type: BodyType::Static,
        ..Default::default()
    });
    world.step(1.0);
    assert_eq!(world.body(id).unwrap().position, Vec2::ZERO);
}

#[test]
fn fixed_step_applies_gravity_and_ground_to_3d_body() {
    let mut world = PhysicsWorld3d::new(Physics3dConfig {
        gravity: Vec3::new(0.0, -10.0, 0.0),
        fixed_dt: 0.1,
        solver_iterations: 2,
    });
    let id = world.spawn(RigidBody3d {
        position: Vec3::new(0.0, 2.0, 0.0),
        ..Default::default()
    });
    world.step(0.1);
    assert!(world.body(id).unwrap().velocity.y < 0.0);
    for _ in 0..30 {
        world.step(0.1);
    }
    assert!(world.body(id).unwrap().position.y >= 0.5);
}
