//! Bus desacoplado: la simulación publica; C++ (audio, VFX, rigs) consume.
pub const EV_SPAWN: u32 = 1;
pub const EV_ATTACK: u32 = 2;
pub const EV_HIT: u32 = 3;
pub const EV_DEATH: u32 = 4;
pub const EV_DASH: u32 = 5;
pub const EV_LOADED: u32 = 6;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EngineEvent {
    pub kind: u32,
    pub a: u32,
    pub b: u32,
    pub value: f32,
    pub x: f32,
    pub y: f32,
}

const CAP: usize = 256;

/// Ring buffer: si se llena, descarta el más antiguo.
pub struct EventBus {
    buf: Box<[EngineEvent]>,
    head: usize,
    len: usize,
}

impl EventBus {
    pub fn new() -> Self {
        Self { buf: vec![EngineEvent::default(); CAP].into_boxed_slice(), head: 0, len: 0 }
    }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn push(&mut self, e: EngineEvent) {
        self.buf[(self.head + self.len) % CAP] = e;
        if self.len == CAP {
            self.head = (self.head + 1) % CAP;
        } else {
            self.len += 1;
        }
    }
    pub fn pop(&mut self) -> Option<EngineEvent> {
        if self.len == 0 {
            return None;
        }
        let e = self.buf[self.head];
        self.head = (self.head + 1) % CAP;
        self.len -= 1;
        Some(e)
    }
}

impl Default for EventBus {
    fn default() -> Self { Self::new() }
}
