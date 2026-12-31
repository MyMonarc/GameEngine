//! Stats, modificadores, cooldowns y hitboxes genéricos.
use crate::math::Vec2;

pub const STAT_ATTACK: u32 = 0;
pub const STAT_DEFENSE: u32 = 1;
pub const STAT_SPEED: u32 = 2;
pub const MAX_MODS: usize = 4;
pub const CD_ATTACK: usize = 0;
pub const CD_DASH: usize = 1;
pub const MAX_CD: usize = 4;
pub const MAX_HITS: usize = 16;

#[derive(Clone, Copy)]
pub struct Stats {
    pub hp: f32,
    pub max_hp: f32,
    pub attack: f32,
    pub defense: f32,
    pub speed: f32,
}

impl Default for Stats {
    fn default() -> Self {
        Self { hp: 100.0, max_hp: 100.0, attack: 20.0, defense: 2.0, speed: 4.0 }
    }
}

/// valor = (base + suma(add)) * producto(1 + mul)
#[derive(Clone, Copy, Default)]
pub struct Modifier {
    pub stat: u32,
    pub add: f32,
    pub mul: f32,
    pub remaining: f32,
}

pub fn effective(base: f32, stat: u32, mods: &[Modifier]) -> f32 {
    let (mut add, mut mul) = (0.0, 1.0);
    for m in mods.iter().filter(|m| m.remaining > 0.0 && m.stat == stat) {
        add += m.add;
        mul *= 1.0 + m.mul;
    }
    ((base + add) * mul).max(0.0)
}

#[derive(Clone, Copy, Default)]
pub struct Hitbox {
    pub owner: u32,
    pub team: u32,
    pub pos: Vec2,
    pub origin: Vec2,
    pub radius: f32,
    pub damage: f32,
    pub knockback: f32,
    pub ttl: f32,
    pub hit: [u32; MAX_HITS],
    pub hits: usize,
}
