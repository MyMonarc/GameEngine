//! Cámara isométrica ortográfica sobre el plano de juego, desacoplada de la simulación.
use crate::math::Vec2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EngineCamera {
    pub target_x: f32,
    pub target_y: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub pixels_per_unit: f32,
    pub screen_w: f32,
    pub screen_h: f32,
}

impl Default for EngineCamera {
    fn default() -> Self {
        Self {
            target_x: 0.0,
            target_y: 0.0,
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: std::f32::consts::FRAC_PI_6,
            zoom: 1.0,
            pixels_per_unit: 64.0,
            screen_w: 1.0,
            screen_h: 1.0,
        }
    }
}

impl EngineCamera {
    pub fn resize(&mut self, w: f32, h: f32) {
        if w >= 1.0 && h >= 1.0 {
            self.screen_w = w;
            self.screen_h = h;
            self.pixels_per_unit = w.min(h) / 12.0 * self.zoom;
        }
    }

    pub fn follow(&mut self, p: Vec2, dt: f32) {
        let k = 1.0 - (-10.0 * dt.max(0.0)).exp();
        self.target_x += (p.x - self.target_x) * k;
        self.target_y += (p.y - self.target_y) * k;
    }

    pub fn world_to_screen(&self, p: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        let (dx, dy) = (p.x - self.target_x, p.y - self.target_y);
        Vec2::new(
            self.screen_w * 0.5 + (dx * c - dy * s) * self.pixels_per_unit,
            self.screen_h * 0.5 + (dx * s + dy * c) * self.pitch.sin() * self.pixels_per_unit,
        )
    }

    /// Raycast del píxel al plano de juego (tap-to-move).
    pub fn screen_to_ground(&self, p: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        let rx = (p.x - self.screen_w * 0.5) / self.pixels_per_unit;
        let ry = (p.y - self.screen_h * 0.5) / (self.pixels_per_unit * self.pitch.sin());
        Vec2::new(self.target_x + rx * c + ry * s, self.target_y - rx * s + ry * c)
    }

    /// Joystick en ejes de pantalla (y hacia abajo) -> dirección en el mundo.
    pub fn joystick_to_world(&self, j: Vec2) -> Vec2 {
        let (s, c) = self.yaw.sin_cos();
        let v = Vec2::new(j.x * c + j.y * s, -j.x * s + j.y * c);
        if v.len() > 1.0 { v.norm() } else { v }
    }
}
