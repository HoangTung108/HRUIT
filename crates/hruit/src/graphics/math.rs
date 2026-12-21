// Scalar arithmetic follows the same IEEE-754 semantics as f32.
impl std::ops::Add for Vec2 { type Output=Self; fn add(self,rhs:Self)->Self { Self { x:self.x+rhs.x,y:self.y+rhs.y } } }
impl std::ops::Sub for Vec2 { type Output=Self; fn sub(self,rhs:Self)->Self { Self { x:self.x-rhs.x,y:self.y-rhs.y } } }
impl std::ops::Neg for Vec2 { type Output=Self; fn neg(self)->Self { Self { x:-self.x,y:-self.y } } }
impl std::ops::Mul<f32> for Vec2 { type Output=Self; fn mul(self,rhs:f32)->Self { Self { x:self.x*rhs,y:self.y*rhs } } }
impl std::ops::Div<f32> for Vec2 { type Output=Self; fn div(self,rhs:f32)->Self { Self { x:self.x/rhs,y:self.y/rhs } } }
impl std::ops::Mul<Vec2> for f32 { type Output=Vec2; fn mul(self,rhs:Vec2)->Vec2 { rhs*self } }
impl std::ops::AddAssign<Self> for Vec2 { fn add_assign(&mut self,rhs:Self) { *self=*self+rhs; } }
impl std::ops::SubAssign<Self> for Vec2 { fn sub_assign(&mut self,rhs:Self) { *self=*self-rhs; } }
impl std::ops::MulAssign<f32> for Vec2 { fn mul_assign(&mut self,rhs:f32) { *self=*self*rhs; } }
impl std::ops::DivAssign<f32> for Vec2 { fn div_assign(&mut self,rhs:f32) { *self=*self/rhs; } }
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,rhs:Self)->Self { Self { x:self.x+rhs.x,y:self.y+rhs.y,z:self.z+rhs.z } } }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,rhs:Self)->Self { Self { x:self.x-rhs.x,y:self.y-rhs.y,z:self.z-rhs.z } } }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self { Self { x:-self.x,y:-self.y,z:-self.z } } }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,rhs:f32)->Self { Self { x:self.x*rhs,y:self.y*rhs,z:self.z*rhs } } }
impl std::ops::Div<f32> for Vec3 { type Output=Self; fn div(self,rhs:f32)->Self { Self { x:self.x/rhs,y:self.y/rhs,z:self.z/rhs } } }
impl std::ops::Mul<Vec3> for f32 { type Output=Vec3; fn mul(self,rhs:Vec3)->Vec3 { rhs*self } }
impl std::ops::AddAssign<Self> for Vec3 { fn add_assign(&mut self,rhs:Self) { *self=*self+rhs; } }
impl std::ops::SubAssign<Self> for Vec3 { fn sub_assign(&mut self,rhs:Self) { *self=*self-rhs; } }
impl std::ops::MulAssign<f32> for Vec3 { fn mul_assign(&mut self,rhs:f32) { *self=*self*rhs; } }
impl std::ops::DivAssign<f32> for Vec3 { fn div_assign(&mut self,rhs:f32) { *self=*self/rhs; } }
impl std::ops::Mul for Quat { type Output=Self; fn mul(self,rhs:Self)->Self { Quat::mul(self,rhs) } }
impl std::ops::Mul<Vec3> for Quat { type Output=Vec3; fn mul(self,rhs:Vec3)->Vec3 { self.rotate_vec3(rhs) } }
impl std::ops::MulAssign for Quat { fn mul_assign(&mut self,rhs:Self) { *self=*self*rhs; } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Self = Self { x: 0.0, y: 0.0, z: 1.0 };
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
    pub fn scaled(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn distance(self, other: Self) -> f32 { self.sub(other).length() }
    pub fn angle(self, other: Self) -> f32 {
        let denominator = self.length() * other.length();
        if denominator <= f32::EPSILON { 0.0 } else { (self.dot(other) / denominator).clamp(-1.0, 1.0).acos() }
    }
    pub fn project(self, onto: Self) -> Self {
        let length_sq = onto.dot(onto);
        if length_sq <= f32::EPSILON { Self::ZERO } else { onto.scaled(self.dot(onto) / length_sq) }
    }
    pub fn reflect(self, normal: Self) -> Self { self.sub(normal.scaled(2.0 * self.dot(normal))) }
    pub fn lerp(self, other: Self, t: f32) -> Self { let t=t.clamp(0.0,1.0); Self::new(self.x+(other.x-self.x)*t,self.y+(other.y-self.y)*t,self.z+(other.z-self.z)*t) }
    pub fn move_towards(self, target: Self, max_distance: f32) -> Self { let delta=target.sub(self); let distance=delta.length(); if distance<=max_distance.abs() || distance<=f32::EPSILON { target } else { self.add(delta.scaled(max_distance.abs()/distance)) } }
    pub fn normalized(self) -> Self {
        let length = self.length();
        if length <= f32::EPSILON {
            Self::ZERO
        } else {
            Self::new(self.x / length, self.y / length, self.z / length)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl Default for Quat {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }
}
impl Quat {
    pub fn from_euler(pitch: f32, yaw: f32, roll: f32) -> Self { Self::from_axis_angle(Vec3::Y, yaw).mul(Self::from_axis_angle(Vec3::X, pitch)).mul(Self::from_axis_angle(Vec3::Z, roll)) }
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let axis = axis.normalized();
        let half = angle * 0.5;
        let sine = half.sin();
        Self {
            x: axis.x * sine,
            y: axis.y * sine,
            z: axis.z * sine,
            w: half.cos(),
        }
    }

    pub fn normalized(self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if length <= f32::EPSILON {
            return Self::default();
        }
        Self {
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
            w: self.w / length,
        }
    }

    pub fn mul(self, other: Self) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
        .normalized()
    }

    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }
    pub fn inverse(self) -> Self { self.conjugate().normalized() }
    pub fn dot(self, other: Self) -> f32 { self.x*other.x + self.y*other.y + self.z*other.z + self.w*other.w }
    pub fn angle(self, other: Self) -> f32 { 2.0 * self.dot(other).abs().clamp(-1.0, 1.0).acos() }
    pub fn slerp(self, other: Self, t: f32) -> Self {
        let a = self.normalized(); let mut b = other.normalized(); let mut cosine = a.dot(b);
        if cosine < 0.0 { b = Self { x:-b.x, y:-b.y, z:-b.z, w:-b.w }; cosine = -cosine; }
        let t = t.clamp(0.0, 1.0);
        if cosine > 0.9995 { return Self { x:a.x+(b.x-a.x)*t, y:a.y+(b.y-a.y)*t, z:a.z+(b.z-a.z)*t, w:a.w+(b.w-a.w)*t }.normalized(); }
        let theta = cosine.acos(); let sine = theta.sin(); let x = ((1.0-t)*theta).sin()/sine; let y = (t*theta).sin()/sine;
        Self { x:a.x*x+b.x*y, y:a.y*x+b.y*y, z:a.z*x+b.z*y, w:a.w*x+b.w*y }.normalized()
    }

    pub fn rotate_vec3(self, value: Vec3) -> Vec3 {
        let rotation = self.normalized();
        let q = Vec3::new(rotation.x, rotation.y, rotation.z);
        let uv = q.cross(value);
        let uuv = q.cross(uv);
        Vec3::new(
            value.x + 2.0 * (uv.x * rotation.w + uuv.x),
            value.y + 2.0 * (uv.y * rotation.w + uuv.y),
            value.z + 2.0 * (uv.z * rotation.w + uuv.z),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    pub columns: [[f32; 4]; 4],
}
impl Mat4 {
    pub const IDENTITY: Self = Self {
        columns: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
}
impl Default for Mat4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}
