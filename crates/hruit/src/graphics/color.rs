#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::rgba(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgba(0.0, 0.0, 0.0, 1.0);
    pub const RED: Self = Self::rgba(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: Self = Self::rgba(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: Self = Self::rgba(0.0, 0.0, 1.0, 1.0);
    pub const CLEAR: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::rgba(r, g, b, 1.0)
    }
    pub fn premultiplied(self) -> Self {
        Self::rgba(self.r * self.a, self.g * self.a, self.b * self.a, self.a)
    }
    pub fn with_alpha(self, alpha: f32) -> Self { Self::rgba(self.r, self.g, self.b, alpha.clamp(0.0, 1.0)) }
    pub fn lerp(self, other: Self, t: f32) -> Self { let t=t.clamp(0.0,1.0); Self::rgba(self.r+(other.r-self.r)*t, self.g+(other.g-self.g)*t, self.b+(other.b-self.b)*t, self.a+(other.a-self.a)*t) }
    pub fn grayscale(self) -> f32 { self.r*0.2126 + self.g*0.7152 + self.b*0.0722 }
    pub fn from_rgba8(bytes: [u8; 4]) -> Self { Self::rgba(bytes[0] as f32/255.0,bytes[1] as f32/255.0,bytes[2] as f32/255.0,bytes[3] as f32/255.0) }
    pub fn to_rgba8(self) -> [u8; 4] { [self.r.clamp(0.0,1.0).mul_add(255.0,0.5) as u8,self.g.clamp(0.0,1.0).mul_add(255.0,0.5) as u8,self.b.clamp(0.0,1.0).mul_add(255.0,0.5) as u8,self.a.clamp(0.0,1.0).mul_add(255.0,0.5) as u8] }
}
