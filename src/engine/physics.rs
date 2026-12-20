//! Deterministic 2D physics foundation: fixed timestep, rigid bodies and AABB.

use crate::graphics::Vec2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BodyId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyType {
    Static,
    Dynamic,
    Kinematic,
}
impl Default for BodyType {
    fn default() -> Self {
        Self::Dynamic
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    pub half_extents: Vec2,
    pub restitution: f32,
}
impl Default for Collider {
    fn default() -> Self {
        Self {
            half_extents: Vec2::new(0.5, 0.5),
            restitution: 0.1,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBody {
    pub body_type: BodyType,
    pub position: Vec2,
    pub velocity: Vec2,
    pub force: Vec2,
    pub mass: f32,
    pub collider: Collider,
}
impl Default for RigidBody {
    fn default() -> Self {
        Self {
            body_type: BodyType::Dynamic,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            force: Vec2::ZERO,
            mass: 1.0,
            collider: Collider::default(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhysicsConfig {
    pub gravity: Vec2,
    pub fixed_dt: f32,
    pub solver_iterations: u32,
}
impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity: Vec2::new(0.0, -9.81),
            fixed_dt: 1.0 / 60.0,
            solver_iterations: 4,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub a: BodyId,
    pub b: BodyId,
    pub normal: Vec2,
    pub penetration: f32,
}
#[derive(Default)]
pub struct PhysicsWorld {
    pub config: PhysicsConfig,
    bodies: Vec<RigidBody>,
    accumulator: f32,
}
impl PhysicsWorld {
    pub fn new(config: PhysicsConfig) -> Self {
        Self {
            config,
            ..Default::default()
        }
    }
    pub fn spawn(&mut self, body: RigidBody) -> BodyId {
        let id = BodyId(self.bodies.len() as u32);
        self.bodies.push(body);
        id
    }
    pub fn body(&self, id: BodyId) -> Option<&RigidBody> {
        self.bodies.get(id.0 as usize)
    }
    pub fn body_mut(&mut self, id: BodyId) -> Option<&mut RigidBody> {
        self.bodies.get_mut(id.0 as usize)
    }
    pub fn step(&mut self, delta_seconds: f32) -> Vec<Contact> {
        self.accumulator += delta_seconds.clamp(0.0, 0.25);
        let mut contacts = Vec::new();
        while self.accumulator >= self.config.fixed_dt {
            self.integrate();
            contacts = self.solve();
            self.accumulator -= self.config.fixed_dt;
        }
        contacts
    }
    fn integrate(&mut self) {
        let dt = self.config.fixed_dt;
        for body in &mut self.bodies {
            if body.body_type != BodyType::Dynamic {
                continue;
            }
            let inv_mass = if body.mass > 0.0 {
                1.0 / body.mass
            } else {
                0.0
            };
            body.velocity.x += (self.config.gravity.x + body.force.x * inv_mass) * dt;
            body.velocity.y += (self.config.gravity.y + body.force.y * inv_mass) * dt;
            body.position.x += body.velocity.x * dt;
            body.position.y += body.velocity.y * dt;
            body.force = Vec2::ZERO;
        }
    }
    fn solve(&mut self) -> Vec<Contact> {
        let mut contacts = Vec::new();
        for _ in 0..self.config.solver_iterations {
            for a in 0..self.bodies.len() {
                for b in (a + 1)..self.bodies.len() {
                    let (left, right) = self.bodies.split_at_mut(b);
                    let first = &mut left[a];
                    let second = &mut right[0];
                    if first.body_type == BodyType::Static && second.body_type == BodyType::Static {
                        continue;
                    }
                    let dx = second.position.x - first.position.x;
                    let dy = second.position.y - first.position.y;
                    let overlap_x =
                        first.collider.half_extents.x + second.collider.half_extents.x - dx.abs();
                    let overlap_y =
                        first.collider.half_extents.y + second.collider.half_extents.y - dy.abs();
                    if overlap_x <= 0.0 || overlap_y <= 0.0 {
                        continue;
                    }
                    let (normal, penetration) = if overlap_x < overlap_y {
                        (
                            Vec2::new(if dx >= 0.0 { 1.0 } else { -1.0 }, 0.0),
                            overlap_x,
                        )
                    } else {
                        (
                            Vec2::new(0.0, if dy >= 0.0 { 1.0 } else { -1.0 }),
                            overlap_y,
                        )
                    };
                    let contact = Contact {
                        a: BodyId(a as u32),
                        b: BodyId(b as u32),
                        normal,
                        penetration,
                    };
                    if !contacts
                        .iter()
                        .any(|old: &Contact| old.a == contact.a && old.b == contact.b)
                    {
                        contacts.push(contact);
                    }
                    let first_dynamic = first.body_type == BodyType::Dynamic;
                    let second_dynamic = second.body_type == BodyType::Dynamic;
                    if first_dynamic && second_dynamic {
                        first.position.x -= normal.x * penetration * 0.5;
                        first.position.y -= normal.y * penetration * 0.5;
                        second.position.x += normal.x * penetration * 0.5;
                        second.position.y += normal.y * penetration * 0.5;
                    } else if first_dynamic {
                        first.position.x -= normal.x * penetration;
                        first.position.y -= normal.y * penetration;
                    } else if second_dynamic {
                        second.position.x += normal.x * penetration;
                        second.position.y += normal.y * penetration;
                    }
                    let relative = (second.velocity.x - first.velocity.x) * normal.x
                        + (second.velocity.y - first.velocity.y) * normal.y;
                    if relative < 0.0 {
                        let bounce = first.collider.restitution.min(second.collider.restitution);
                        let impulse = -(1.0 + bounce) * relative;
                        if first_dynamic {
                            first.velocity.x -= impulse * normal.x * 0.5;
                            first.velocity.y -= impulse * normal.y * 0.5;
                        }
                        if second_dynamic {
                            second.velocity.x += impulse * normal.x * 0.5;
                            second.velocity.y += impulse * normal.y * 0.5;
                        }
                    }
                }
            }
        }
        contacts
    }
}
