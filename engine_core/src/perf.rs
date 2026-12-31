//! Lector de FPS / frame time sobre una ventana circular.
const WINDOW: usize = 2048;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EnginePerf {
    pub fps_instant: f32,
    pub fps_avg: f32,
    pub fps_low1: f32,
    pub frame_ms: f32,
    pub work_ms: f32,
    pub ceiling_fps: f32,
    pub samples: u32,
}

pub struct Perf {
    frames: Box<[f32]>,
    works: Box<[f32]>,
    scratch: Box<[f32]>,
    head: usize,
    len: usize,
}

impl Perf {
    pub fn new() -> Self {
        let buf = || vec![0.0f32; WINDOW].into_boxed_slice();
        Self { frames: buf(), works: buf(), scratch: buf(), head: 0, len: 0 }
    }

    pub fn reset(&mut self) {
        self.head = 0;
        self.len = 0;
    }

    /// `frame_s`: intervalo entre frames. `work_s`: trabajo sin esperar vsync ni limitador.
    pub fn push(&mut self, frame_s: f32, work_s: f32) {
        if !(frame_s > 0.0 && frame_s < 1.0 && work_s >= 0.0 && work_s.is_finite()) {
            return;
        }
        self.frames[self.head] = frame_s;
        self.works[self.head] = work_s;
        self.head = (self.head + 1) % WINDOW;
        self.len = (self.len + 1).min(WINDOW);
    }

    /// Ordena parcialmente una copia: llamar unas pocas veces por segundo, no cada frame.
    pub fn snapshot(&mut self) -> EnginePerf {
        let n = self.len;
        if n == 0 {
            return EnginePerf::default();
        }
        let last = self.frames[(self.head + WINDOW - 1) % WINDOW];
        let sum: f32 = self.frames[..n].iter().sum();
        let work = self.works[..n].iter().sum::<f32>() / n as f32;
        // 1% low = FPS medio del 1% de frames más lentos (mínimo 1 frame).
        let worst = (n / 100).max(1);
        self.scratch[..n].copy_from_slice(&self.frames[..n]);
        self.scratch[..n].select_nth_unstable_by(n - worst, f32::total_cmp);
        let low: f32 = self.scratch[n - worst..n].iter().sum::<f32>() / worst as f32;
        EnginePerf {
            fps_instant: 1.0 / last,
            fps_avg: n as f32 / sum,
            fps_low1: 1.0 / low,
            frame_ms: last * 1000.0,
            work_ms: work * 1000.0,
            ceiling_fps: if work > 1e-6 { 1.0 / work } else { 0.0 },
            samples: n as u32,
        }
    }
}

impl Default for Perf {
    fn default() -> Self { Self::new() }
}
