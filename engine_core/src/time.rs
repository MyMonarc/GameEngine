/// Fixed timestep con clamp de dt, time_scale, hitstop y pausa.
pub struct Clock {
    pub step: f32,
    pub max_dt: f32,
    pub time_scale: f32,
    pub paused: bool,
    hitstop: f32,
    acc: f32,
}

impl Clock {
    pub fn new(hz: f32, max_dt: f32) -> Self {
        let hz = if hz.is_finite() && hz >= 10.0 { hz.min(240.0) } else { 60.0 };
        let max_dt = if max_dt.is_finite() && max_dt > 0.0 { max_dt.min(0.25) } else { 0.1 };
        Self { step: 1.0 / hz, max_dt, time_scale: 1.0, paused: false, hitstop: 0.0, acc: 0.0 }
    }

    /// El hitstop corre en tiempo real; no lo afecta time_scale.
    pub fn hitstop(&mut self, seconds: f32) {
        if seconds.is_finite() {
            self.hitstop = self.hitstop.max(seconds.clamp(0.0, 0.5));
        }
    }

    pub fn set_time_scale(&mut self, s: f32) {
        if s.is_finite() {
            self.time_scale = s.clamp(0.0, 4.0);
        }
    }

    /// Devuelve cuántos pasos fijos simular en este frame.
    pub fn advance(&mut self, real_dt: f32) -> u32 {
        if self.paused || !real_dt.is_finite() || real_dt <= 0.0 {
            return 0;
        }
        let mut dt = real_dt.min(self.max_dt);
        if self.hitstop > 0.0 {
            let used = dt.min(self.hitstop);
            self.hitstop -= used;
            dt -= used;
        }
        self.acc += dt * self.time_scale;
        let mut n = 0;
        while self.acc >= self.step {
            self.acc -= self.step;
            n += 1;
        }
        n
    }

    pub fn alpha(&self) -> f32 { (self.acc / self.step).clamp(0.0, 1.0) }
}
