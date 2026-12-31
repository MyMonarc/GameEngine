//! Pool fijo con handles generacionales (0 = inválido).
pub struct Pool<T: Copy + Default> {
    items: Box<[T]>,
    gen: Box<[u16]>,
    alive: Box<[bool]>,
    free: Box<[u16]>,
    free_len: usize,
}

impl<T: Copy + Default> Pool<T> {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0 && cap <= u16::MAX as usize);
        let mut p = Self {
            items: vec![T::default(); cap].into_boxed_slice(),
            gen: vec![1u16; cap].into_boxed_slice(),
            alive: vec![false; cap].into_boxed_slice(),
            free: vec![0u16; cap].into_boxed_slice(),
            free_len: 0,
        };
        p.rebuild_free();
        p
    }

    fn rebuild_free(&mut self) {
        let cap = self.items.len();
        for i in 0..cap {
            self.free[i] = (cap - 1 - i) as u16;
        }
        self.free_len = cap;
    }

    pub fn capacity(&self) -> usize { self.items.len() }
    pub fn len(&self) -> usize { self.items.len() - self.free_len }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn handle(&self, i: usize) -> u32 { ((self.gen[i] as u32) << 16) | i as u32 }

    fn index(&self, h: u32) -> Option<usize> {
        let i = (h & 0xFFFF) as usize;
        (i < self.items.len() && self.alive[i] && self.gen[i] == (h >> 16) as u16).then_some(i)
    }

    pub fn alloc(&mut self, value: T) -> Option<u32> {
        if self.free_len == 0 {
            return None;
        }
        self.free_len -= 1;
        let i = self.free[self.free_len] as usize;
        self.items[i] = value;
        self.alive[i] = true;
        Some(self.handle(i))
    }

    pub fn release(&mut self, h: u32) -> bool {
        let Some(i) = self.index(h) else { return false };
        self.alive[i] = false;
        self.gen[i] = self.gen[i].wrapping_add(1).max(1);
        self.free[self.free_len] = i as u16;
        self.free_len += 1;
        true
    }

    pub fn clear(&mut self) {
        for i in 0..self.items.len() {
            if self.alive[i] {
                self.alive[i] = false;
                self.gen[i] = self.gen[i].wrapping_add(1).max(1);
            }
        }
        self.rebuild_free();
    }

    pub fn get(&self, h: u32) -> Option<&T> { self.index(h).map(|i| &self.items[i]) }

    pub fn get_mut(&mut self, h: u32) -> Option<&mut T> {
        match self.index(h) {
            Some(i) => Some(&mut self.items[i]),
            None => None,
        }
    }

    /// Para iterar por índice sin mantener un préstamo del pool.
    pub fn handle_at(&self, i: usize) -> Option<u32> { self.alive[i].then(|| self.handle(i)) }
}
