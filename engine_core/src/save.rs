//! Save binario versionado: "ISAV" | u16 versión | u16 cantidad | registros | FNV-1a.
//! No persiste cooldowns, modificadores temporales ni hitboxes.
use crate::events::{EngineEvent, EV_LOADED};
use crate::math::Vec2;
use crate::world::{Entity, World, MAX_ENTITIES};

const MAGIC: &[u8; 4] = b"ISAV";
const VERSION: u16 = 1;
const HEADER: usize = 8;
const RECORD: usize = 4 * 12;

fn fnv(data: &[u8]) -> u32 {
    data.iter().fold(0x811C_9DC5, |h, &b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

pub fn size(w: &World) -> usize { HEADER + w.ents.len() * RECORD + 4 }

/// Escribe en `out` y devuelve los bytes usados, o None si no cabe.
pub fn write(w: &World, out: &mut [u8]) -> Option<usize> {
    let total = size(w);
    let out = out.get_mut(..total)?;
    out[..4].copy_from_slice(MAGIC);
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..8].copy_from_slice(&(w.ents.len() as u16).to_le_bytes());
    let mut at = HEADER;
    for i in 0..w.ents.capacity() {
        let Some(h) = w.ents.handle_at(i) else { continue };
        let Some(e) = w.ents.get(h) else { continue };
        let s = &e.stats;
        let fields = [
            u32::from(h == w.player), e.team, e.rig,
            e.pos.x.to_bits(), e.pos.y.to_bits(), e.facing.x.to_bits(), e.facing.y.to_bits(),
            s.hp.to_bits(), s.max_hp.to_bits(), s.attack.to_bits(), s.defense.to_bits(), s.speed.to_bits(),
        ];
        for f in fields {
            out[at..at + 4].copy_from_slice(&f.to_le_bytes());
            at += 4;
        }
    }
    let sum = fnv(&out[..at]);
    out[at..at + 4].copy_from_slice(&sum.to_le_bytes());
    Some(total)
}

fn word(d: &[u8], at: usize) -> u32 { u32::from_le_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]]) }

/// Valida todo antes de tocar el mundo.
pub fn read(w: &mut World, d: &[u8]) -> bool {
    if d.len() < HEADER + 4 || &d[..4] != MAGIC || u16::from_le_bytes([d[4], d[5]]) != VERSION {
        return false;
    }
    let count = u16::from_le_bytes([d[6], d[7]]) as usize;
    let body = HEADER + count * RECORD;
    if count > MAX_ENTITIES || d.len() != body + 4 || fnv(&d[..body]) != word(d, body) {
        return false;
    }
    let finite = d[HEADER..body]
        .chunks_exact(RECORD)
        .all(|r| (3..12).all(|k| f32::from_bits(word(r, k * 4)).is_finite()));
    if !finite {
        return false;
    }
    w.ents.clear();
    w.hitboxes.clear();
    w.player = 0;
    for r in d[HEADER..body].chunks_exact(RECORD) {
        let f = |k: usize| f32::from_bits(word(r, k * 4));
        let pos = Vec2::new(f(3).clamp(-w.half, w.half), f(4).clamp(-w.half, w.half));
        let mut e = Entity { team: word(r, 4), rig: word(r, 8), pos, prev: pos, ..Default::default() };
        e.facing = Vec2::new(f(5), f(6));
        e.stats.hp = f(7);
        e.stats.max_hp = f(8);
        e.stats.attack = f(9);
        e.stats.defense = f(10);
        e.stats.speed = f(11);
        if let Some(h) = w.ents.alloc(e) {
            if word(r, 0) == 1 {
                w.player = h;
                w.camera.target_x = pos.x;
                w.camera.target_y = pos.y;
            }
        }
    }
    w.events.push(EngineEvent { kind: EV_LOADED, a: w.player, value: count as f32, ..Default::default() });
    true
}
