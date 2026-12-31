#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x * s, self.y * s) }
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 { self.scale(1.0 / l) } else { Self::default() }
    }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.add(o.sub(self).scale(t)) }
}
