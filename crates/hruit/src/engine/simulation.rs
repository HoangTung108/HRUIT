//! Fixed-step Rapier binding for scene components. No implicit ground plane.
use super::{
    physics::BodyType, BoxColliderComponent, ObjectColliderComponent, ObjectId, RigidbodyComponent,
    Scene,
};
use crate::{
    graphics::{Quat, Transform, Vec3},
    three::{Mat4, Mesh},
};
use rapier3d::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// Pair transition generated during the most recent successful step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsEvent {
    pub a: ObjectId,
    pub b: ObjectId,
    pub started: bool,
    pub is_trigger: bool,
}

#[derive(Default)]
struct Events(Mutex<Vec<CollisionEvent>>);
impl EventHandler for Events {
    fn handle_collision_event(
        &self,
        _: &RigidBodySet,
        _: &ColliderSet,
        event: CollisionEvent,
        _: Option<&ContactPair>,
    ) {
        self.0.lock().unwrap().push(event);
    }
    fn handle_contact_force_event(
        &self,
        _: Real,
        _: &RigidBodySet,
        _: &ColliderSet,
        _: &ContactPair,
        _: Real,
    ) {
    }
}

pub struct Simulation {
    gravity: Vec3,
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad: BroadPhaseMultiSap,
    narrow: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    joints: ImpulseJointSet,
    multibody: MultibodyJointSet,
    ccd: CCDSolver,
    bindings: Vec<(ObjectId, RigidBodyHandle, BodyType)>,
    snapshot: Vec<(ObjectId, Transform, Option<RigidbodyComponent>)>,
    accumulator: f32,
    collider_objects: HashMap<ColliderHandle, ObjectId>,
    events: Vec<PhysicsEvent>,
}
fn pose(matrix: Mat4) -> Result<(crate::three::Vec3, Isometry<Real>), String> {
    let (scale, rotation, position) = matrix.to_scale_rotation_translation();
    if !matrix.is_finite()
        || scale.min_element() <= 0.
        || !Mat4::from_scale_rotation_translation(scale, rotation, position)
            .abs_diff_eq(matrix, 0.0001)
    {
        return Err("Physics requires nonsingular TRS without inherited shear".into());
    }
    let rotation = rapier3d::na::UnitQuaternion::from_quaternion(rapier3d::na::Quaternion::new(
        rotation.w, rotation.x, rotation.y, rotation.z,
    ));
    Ok((
        scale,
        Isometry::from_parts(
            rapier3d::na::Translation3::new(position.x, position.y, position.z),
            rotation,
        ),
    ))
}
impl Simulation {
    pub fn from_scene(scene: &Scene, meshes: &HashMap<usize, Mesh>) -> Result<Self, String> {
        let mut sim = Self {
            gravity: Vec3::new(0.,-9.81,0.),
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad: BroadPhaseMultiSap::new(),
            narrow: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            joints: ImpulseJointSet::new(),
            multibody: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            bindings: vec![],
            snapshot: vec![],
            accumulator: 0.,
            collider_objects: HashMap::new(),
            events: Vec::new(),
        };
        for object in scene.objects().filter(|object| object.active()) {
            let rigid = object.get_component::<RigidbodyComponent>().copied();
            let box_collider = object
                .get_component::<BoxColliderComponent>()
                .copied()
                .filter(|c| c.enabled);
            let mesh_collider = object
                .get_component::<ObjectColliderComponent>()
                .copied()
                .filter(|c| c.bounds.enabled);
            if rigid.is_none() && box_collider.is_none() && mesh_collider.is_none() {
                continue;
            }
            if box_collider.is_some() && mesh_collider.is_some() {
                return Err(format!("{}: choose one collider type", object.name()));
            }
            let kind = rigid.map(|r| r.body_type).unwrap_or(BodyType::Static);
            if kind != BodyType::Static && object.parent().is_some() {
                return Err(format!(
                    "{}: moving physics bodies must be scene roots",
                    object.name()
                ));
            }
            let (scale, world) = pose(
                scene
                    .world_matrix(object.id())
                    .ok_or("Missing world pose")?,
            )?;
            let properties = rigid.unwrap_or_default();
            if !properties.mass.is_finite()
                || [
                    properties.angular_velocity.x,
                    properties.angular_velocity.y,
                    properties.angular_velocity.z,
                ]
                .iter()
                .any(|v| !v.is_finite())
                || [
                    properties.velocity.x,
                    properties.velocity.y,
                    properties.velocity.z,
                ]
                .iter()
                .any(|v| !v.is_finite())
                || properties.mass <= 0.
                || !properties.friction.is_finite()
                || properties.friction < 0.
                || !properties.restitution.is_finite()
                || !(0.0..=1.0).contains(&properties.restitution)
                || [properties.linear_damping, properties.angular_damping]
                    .iter()
                    .any(|v| !v.is_finite() || *v < 0.)
            {
                return Err("Invalid rigidbody mass/material/damping".into());
            }
            let mut builder = match kind {
                BodyType::Static => RigidBodyBuilder::fixed(),
                BodyType::Dynamic => RigidBodyBuilder::dynamic(),
                BodyType::Kinematic => RigidBodyBuilder::kinematic_position_based(),
            };
            builder = builder
                .position(world)
                .gravity_scale(if properties.use_gravity { 1. } else { 0. })
                .linvel(Vector::new(
                    properties.velocity.x,
                    properties.velocity.y,
                    properties.velocity.z,
                ))
                .angvel(Vector::new(
                    properties.angular_velocity.x,
                    properties.angular_velocity.y,
                    properties.angular_velocity.z,
                ))
                .linear_damping(properties.linear_damping)
                .angular_damping(properties.angular_damping)
                .ccd_enabled(properties.ccd);
            if box_collider.is_none() && mesh_collider.is_none() {
                builder = builder.additional_mass(properties.mass);
            }
            let handle = sim.bodies.insert(builder.build());
            let collider = if let Some(collider) = box_collider {
                if !collider.size.is_finite()
                    || collider.size.min_element() <= 0.
                    || !collider.center.is_finite()
                {
                    return Err("Invalid box collider".into());
                }
                let half = collider.size * scale * 0.5;
                let center = collider.center * scale;
                Some(
                    ColliderBuilder::cuboid(half.x, half.y, half.z)
                        .translation(Vector::new(center.x, center.y, center.z))
                        .sensor(collider.is_trigger),
                )
            } else if let Some(collider) = mesh_collider {
                let mesh = meshes
                    .get(&collider.mesh)
                    .ok_or("ObjectCollider mesh resource not registered")?;
                let points: Vec<_> = mesh
                    .vertices
                    .iter()
                    .map(|v| {
                        let p = crate::three::Vec3::from(v.position) * scale;
                        Point::new(p.x, p.y, p.z)
                    })
                    .collect();
                if points
                    .iter()
                    .any(|p| !p.coords.iter().all(|v| v.is_finite()))
                {
                    return Err("Invalid collider geometry".into());
                }
                let shape = if collider.convex {
                    ColliderBuilder::convex_hull(&points)
                        .ok_or("Convex hull requires nondegenerate volume")?
                } else {
                    if kind != BodyType::Static {
                        return Err("Moving ObjectCollider requires convex=true".into());
                    }
                    if mesh.indices.len() % 3 != 0
                        || mesh.indices.iter().any(|&i| i as usize >= points.len())
                    {
                        return Err("Invalid mesh collider indices".into());
                    }
                    ColliderBuilder::trimesh(
                        points,
                        mesh.indices
                            .chunks_exact(3)
                            .map(|v| [v[0], v[1], v[2]])
                            .collect(),
                    )
                };
                Some(shape.sensor(collider.bounds.is_trigger))
            } else {
                None
            };
            if let Some(collider) = collider {
                let filter = box_collider.or(mesh_collider.map(|c| c.bounds)).unwrap();
                let collider_handle = sim.colliders.insert_with_parent(
                    collider
                        .collision_groups(InteractionGroups::new(
                            Group::from_bits_retain(filter.collision_layer),
                            Group::from_bits_retain(filter.collision_mask),
                        ))
                        .active_events(ActiveEvents::COLLISION_EVENTS)
                        .mass(if kind == BodyType::Dynamic {
                            properties.mass
                        } else {
                            0.
                        })
                        .friction(properties.friction)
                        .restitution(properties.restitution)
                        .build(),
                    handle,
                    &mut sim.bodies,
                );
                sim.collider_objects.insert(collider_handle, object.id());
            }
            sim.bindings.push((object.id(), handle, kind));
            sim.snapshot.push((object.id(), object.transform(), rigid));
        }
        Ok(sim)
    }
    pub fn apply_impulse(&mut self, id: ObjectId, impulse: Vec3) -> Result<(), String> {
        if [impulse.x, impulse.y, impulse.z]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err("Invalid impulse".into());
        }
        let (_, handle, kind) = self
            .bindings
            .iter()
            .find(|(object, _, _)| *object == id)
            .ok_or("Body not registered")?;
        if *kind != BodyType::Dynamic {
            return Err("Impulse requires a dynamic body".into());
        }
        self.bodies[*handle].apply_impulse(Vector::new(impulse.x, impulse.y, impulse.z), true);
        Ok(())
    }
    pub fn gravity(&self) -> Vec3 { self.gravity }
    pub fn set_gravity(&mut self, gravity:Vec3) -> Result<(), &'static str> {
        if ![gravity.x,gravity.y,gravity.z].iter().all(|v|v.is_finite()) { return Err("Invalid gravity"); }
        if gravity!=self.gravity {
            self.gravity=gravity;
            for (_,handle,_) in &self.bindings { self.bodies[*handle].wake_up(true); }
        }
        Ok(())
    }
    pub fn step(&mut self, scene: &mut Scene, delta: f32) -> Result<(), String> {
        if !delta.is_finite() || delta < 0. {
            return Err("Invalid simulation delta".into());
        }
        let dt = 1. / 60.;
        self.accumulator += delta.min(0.1);
        for (id, handle, kind) in &self.bindings {
            if *kind == BodyType::Kinematic {
                if let Some(world) = scene.world_matrix(*id) {
                    self.bodies[*handle].set_next_kinematic_position(pose(world)?.1);
                }
            }
        }
        let parameters = IntegrationParameters {
            dt,
            ..Default::default()
        };
        self.events.clear();
        let collector = Events::default();
        while self.accumulator >= dt {
            self.pipeline.step(
                &Vector::new(self.gravity.x, self.gravity.y, self.gravity.z),
                &parameters,
                &mut self.islands,
                &mut self.broad,
                &mut self.narrow,
                &mut self.bodies,
                &mut self.colliders,
                &mut self.joints,
                &mut self.multibody,
                &mut self.ccd,
                None,
                &(),
                &collector,
            );
            self.accumulator -= dt;
        }
        for event in collector.0.into_inner().unwrap() {
            if let (Some(&a), Some(&b)) = (
                self.collider_objects.get(&event.collider1()),
                self.collider_objects.get(&event.collider2()),
            ) {
                self.events.push(PhysicsEvent {
                    a,
                    b,
                    started: event.started(),
                    is_trigger: event.sensor(),
                });
            }
        }
        for (id, handle, kind) in &self.bindings {
            if *kind != BodyType::Dynamic {
                continue;
            }
            if let Some(object) = scene.get_mut(*id) {
                let body = &self.bodies[*handle];
                let p = body.translation();
                let q = body.rotation().quaternion();
                object.set_position(Vec3::new(p.x, p.y, p.z));
                object.set_rotation(Quat {
                    x: q.i,
                    y: q.j,
                    z: q.k,
                    w: q.w,
                });
                if let Some(component) = object.get_component_mut::<RigidbodyComponent>() {
                    let v = body.linvel();
                    component.velocity = Vec3::new(v.x, v.y, v.z);
                    let angular = body.angvel();
                    component.angular_velocity = Vec3::new(angular.x, angular.y, angular.z);
                }
            }
        }
        Ok(())
    }
    /// Events from all fixed substeps; replaced by the next successful step.
    pub fn events(&self) -> &[PhysicsEvent] {
        &self.events
    }
    pub fn restore(self, scene: &mut Scene) {
        for (id, pose, velocity) in self.snapshot {
            if let Some(object) = scene.get_mut(id) {
                object.set_position(pose.translation);
                object.set_rotation(pose.rotation);
                object.set_scale(pose.scale);
                if let (Some(value), Some(body)) =
                    (velocity, object.get_component_mut::<RigidbodyComponent>())
                {
                    *body = value;
                }
            }
        }
    }
}
