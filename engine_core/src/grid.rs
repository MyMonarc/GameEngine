//! Grilla espacial uniforme, reconstruida por counting sort en cada paso.
use crate::math::Vec2;

const SIDE: usize = 64;

pub struct Grid {
    half: f32,
    cell: f32,
    start: Box<[u32]>,
    items: Box<[u16]>,
    pending: Box<[(u16, u16)]>, // (celda, índice)
    count: usize,
}

impl Grid {
    pub fn new(half: f32, capacity: usize) -> Self {
        Self {
            half,
            cell: half * 2.0 / SIDE as f32,
            start: vec![0; SIDE * SIDE + 1].into_boxed_slice(),
            items: vec![0; capacity].into_boxed_slice(),
            pending: vec![(0, 0); capacity].into_boxed_slice(),
            count: 0,
        }
    }

    fn axis(&self, v: f32) -> usize {
        (((v + self.half) / self.cell).max(0.0) as usize).min(SIDE - 1)
    }

    pub fn begin(&mut self) { self.count = 0; }

    pub fn insert(&mut self, index: usize, p: Vec2) {
        if self.count < self.pending.len() {
            let c = self.axis(p.y) * SIDE + self.axis(p.x);
            self.pending[self.count] = (c as u16, index as u16);
            self.count += 1;
        }
    }

    pub fn build(&mut self) {
        self.start.fill(0);
        for &(c, _) in &self.pending[..self.count] {
            self.start[c as usize] += 1;
        }
        let mut sum = 0;
        for s in self.start.iter_mut() {
            sum += *s;
            *s = sum; // fin de cada celda
        }
        for &(c, i) in self.pending[..self.count].iter().rev() {
            self.start[c as usize] -= 1;
            self.items[self.start[c as usize] as usize] = i;
        }
    }

    /// Visita candidatos (fase amplia); el llamador hace la prueba exacta.
    pub fn query(&self, p: Vec2, r: f32, mut visit: impl FnMut(usize)) {
        let (x0, x1) = (self.axis(p.x - r), self.axis(p.x + r));
        let (y0, y1) = (self.axis(p.y - r), self.axis(p.y + r));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let c = y * SIDE + x;
                for k in self.start[c]..self.start[c + 1] {
                    visit(self.items[k as usize] as usize);
                }
            }
        }
    }
}
