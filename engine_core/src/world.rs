use crate::camera::EngineCamera;
use crate::combat::*;
use crate::events::*;
use crate::grid::Grid;
use crate::math::Vec2;
use crate::pool::Pool;
use crate::time::Clock;

pub const MAX_ENTITIES: usize = 1024;
pub const MAX_HITBOXES: usize = 128;
pub const RADIUS: f32 = 0.35;
pub const INPUT_TAP: u32 = 1;
pub const INPUT_ATTACK: u32 = 2;
pub const INPUT_DASH: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EngineInput {
    pub move_x: f32,
    pub move_y: f32,
    pub tap_x: f32,
    pub tap_y: f32,
    pub screen_w: f32,
    pub screen_h: f32,
    pub flags: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Entity {
    pub pos: Vec2,
    pub prev: Vec2,
    pub push: Vec2,
    pub facing: Vec2,
    pub target: Option<Vec2>,
    pub stats: Stats,
    pub mods: [Modifier; MAX_MODS],
    pub cd: [f32; MAX_CD],
    pub iframes: f32,
    pub team: u32,
    pub rig: u32,
    pub anim_state: u32, // 0 idle, 1 mover, 2 atacar
    pub anim_time: f32,
    pub attack_anim: f32,
}

pub struct World {
    pub clock: Clock,
    pub camera: EngineCamera,
    pub ents: Pool<Entity>,
    pub hitboxes: Pool<Hitbox>,
    pub events: EventBus,
    pub player: u32,
    pub half: f32,
    grid: Grid,
    // Acciones retenidas hasta que un paso fijo las consuma (clave a 300 FPS con sim a 60 Hz).
    pending: u32,
    pending_tap: Vec2,
}

impl World {
    pub fn new(hz: f32, max_dt: f32, half: f32) -> Self {
        let half = if half.is_finite() && half >= 8.0 { half.min(4096.0) } else { 64.0 };
        Self {
            clock: Clock::new(hz, max_dt),
            camera: EngineCamera::default(),
            ents: Pool::new(MAX_ENTITIES),
            hitboxes: Pool::new(MAX_HITBOXES),
            events: EventBus::new(),
            player: 0,
            half,
            grid: Grid::new(half, MAX_ENTITIES),
            pending: 0,
            pending_tap: Vec2::default(),
        }
    }

    fn clamp_pos(&self, p: Vec2) -> Vec2 {
        Vec2::new(p.x.clamp(-self.half, self.half), p.y.clamp(-self.half, self.half))
    }

    pub fn spawn(&mut self, team: u32, x: f32, y: f32, rig: u32) -> u32 {
        if !x.is_finite() || !y.is_finite() {
            return 0;
        }
        let pos = self.clamp_pos(Vec2::new(x, y));
        let e = Entity { pos, prev: pos, facing: Vec2::new(1.0, 0.0), team, rig, ..Default::default() };
        let h = self.ents.alloc(e).unwrap_or(0);
        if h != 0 {
            self.events.push(EngineEvent { kind: EV_SPAWN, a: h, b: rig, value: 0.0, x, y });
        }
        h
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.clock.paused = paused;
        self.pending = 0;
    }

    pub fn frame(&mut self, real_dt: f32, input: &EngineInput) -> u32 {
        self.camera.resize(input.screen_w, input.screen_h);
        if self.clock.paused {
            return 0;
        }
        self.pending |= input.flags;
        if input.flags & INPUT_TAP != 0 {
            // Se proyecta ya, con la cámara que el jugador estaba viendo.
            self.pending_tap = self.camera.screen_to_ground(Vec2::new(input.tap_x, input.tap_y));
        }
        let steps = self.clock.advance(real_dt);
        for _ in 0..steps {
            self.step(Vec2::new(input.move_x, input.move_y));
        }
        let alpha = self.clock.alpha();
        if let Some(p) = self.ents.get(self.player) {
            let at = p.prev.lerp(p.pos, alpha);
            self.camera.follow(at, real_dt.min(self.clock.max_dt));
        }
        steps
    }

    fn apply_player_input(&mut self, joy: Vec2) {
        let flags = std::mem::take(&mut self.pending);
        let tap = self.clamp_pos(self.pending_tap);
        let joy = if joy.len() > 0.15 { self.camera.joystick_to_world(joy) } else { Vec2::default() };
        let owner = self.player;
        let Some(p) = self.ents.get_mut(owner) else { return };

        if flags & INPUT_TAP != 0 {
            p.target = Some(tap);
        }
        if joy.len() > 0.0 {
            p.target = Some(p.pos.add(joy)); // el joystick cancela el tap-to-move
            p.facing = joy.norm();
        }
        if flags & INPUT_DASH != 0 && p.cd[CD_DASH] <= 0.0 {
            p.cd[CD_DASH] = 1.2;
            p.iframes = p.iframes.max(0.25);
            p.push = p.facing.scale(14.0);
            self.events.push(EngineEvent { kind: EV_DASH, a: owner, b: 0, value: 0.0, x: p.pos.x, y: p.pos.y });
        }
        if flags & INPUT_ATTACK != 0 && p.cd[CD_ATTACK] <= 0.0 {
            p.cd[CD_ATTACK] = 0.4;
            p.attack_anim = 0.2;
            let at = p.pos.add(p.facing.scale(0.9));
            let hb = Hitbox {
                owner,
                team: p.team,
                pos: at,
                origin: p.pos,
                radius: 0.9,
                damage: effective(p.stats.attack, STAT_ATTACK, &p.mods),
                knockback: 8.0,
                ttl: 0.1,
                ..Default::default()
            };
            if self.hitboxes.alloc(hb).is_some() {
                self.events.push(EngineEvent { kind: EV_ATTACK, a: owner, b: 0, value: 0.0, x: at.x, y: at.y });
            }
        }
    }

    pub fn step(&mut self, joy: Vec2) {
        let dt = self.clock.step;
        self.apply_player_input(joy);

        // 1. Temporizadores y movimiento.
        self.grid.begin();
        for i in 0..self.ents.capacity() {
            let Some(h) = self.ents.handle_at(i) else { continue };
            let half = self.half;
            let Some(e) = self.ents.get_mut(h) else { continue };
            e.prev = e.pos;
            e.iframes = (e.iframes - dt).max(0.0);
            e.attack_anim = (e.attack_anim - dt).max(0.0);
            e.cd.iter_mut().for_each(|c| *c = (*c - dt).max(0.0));
            e.mods.iter_mut().for_each(|m| m.remaining = (m.remaining - dt).max(0.0));

            let mut moving = false;
            if let Some(t) = e.target {
                let to = t.sub(e.pos);
                let stride = effective(e.stats.speed, STAT_SPEED, &e.mods) * dt;
                if to.len() <= stride {
                    e.pos = t;
                    e.target = None;
                } else {
                    e.facing = to.norm();
                    e.pos = e.pos.add(e.facing.scale(stride));
                    moving = true;
                }
            }
            e.pos = e.pos.add(e.push.scale(dt));
            e.push = e.push.scale((1.0 - 8.0 * dt).max(0.0));
            e.pos.x = e.pos.x.clamp(-half, half);
            e.pos.y = e.pos.y.clamp(-half, half);

            let state = if e.attack_anim > 0.0 { 2 } else if moving { 1 } else { 0 };
            e.anim_time = if state == e.anim_state { e.anim_time + dt } else { 0.0 };
            e.anim_state = state;
            self.grid.insert(i, e.pos);
        }
        self.grid.build();
        self.separate();
        self.resolve_hits(dt);
    }

    /// Empuje suave entre cuerpos solapados.
    fn separate(&mut self) {
        let ents = &mut self.ents;
        let grid = &self.grid;
        for i in 0..ents.capacity() {
            let Some(a) = ents.handle_at(i) else { continue };
            let Some(mut pa) = ents.get(a).map(|e| e.pos) else { continue };
            grid.query(pa, RADIUS * 2.0, |j| {
                if j <= i {
                    return;
                }
                let Some(b) = ents.handle_at(j) else { return };
                let Some(eb) = ents.get_mut(b) else { return };
                let d = eb.pos.sub(pa);
                let overlap = RADIUS * 2.0 - d.len();
                if overlap > 0.0 {
                    let n = if d.len() > 1e-5 { d.norm() } else { Vec2::new(1.0, 0.0) };
                    let half_push = n.scale(overlap * 0.5);
                    eb.pos = eb.pos.add(half_push);
                    pa = pa.sub(half_push);
                }
            });
            if let Some(e) = ents.get_mut(a) {
                e.pos = pa;
            }
        }
    }

    fn resolve_hits(&mut self, dt: f32) {
        for k in 0..self.hitboxes.capacity() {
            let Some(hh) = self.hitboxes.handle_at(k) else { continue };
            let Some(mut hb) = self.hitboxes.get(hh).copied() else { continue };
            let ents = &mut self.ents;
            let events = &mut self.events;
            let clock = &mut self.clock;
            let player = self.player;
            self.grid.query(hb.pos, hb.radius + RADIUS, |j| {
                let Some(h) = ents.handle_at(j) else { return };
                if h == hb.owner || hb.hits >= MAX_HITS || hb.hit[..hb.hits].contains(&h) {
                    return;
                }
                let Some(e) = ents.get_mut(h) else { return };
                if e.team == hb.team || e.iframes > 0.0 || e.pos.sub(hb.pos).len() > hb.radius + RADIUS {
                    return;
                }
                let damage = (hb.damage - effective(e.stats.defense, STAT_DEFENSE, &e.mods)).max(1.0);
                e.stats.hp -= damage;
                e.iframes = 0.25;
                e.push = e.pos.sub(hb.origin).norm().scale(hb.knockback);
                hb.hit[hb.hits] = h;
                hb.hits += 1;
                if hb.owner == player || h == player {
                    clock.hitstop(0.05);
                }
                let (x, y) = (e.pos.x, e.pos.y);
                events.push(EngineEvent { kind: EV_HIT, a: hb.owner, b: h, value: damage, x, y });
                if e.stats.hp <= 0.0 {
                    events.push(EngineEvent { kind: EV_DEATH, a: h, b: hb.owner, value: 0.0, x, y });
                    ents.release(h);
                }
            });
            hb.ttl -= dt;
            if hb.ttl <= 0.0 {
                self.hitboxes.release(hh);
            } else if let Some(dst) = self.hitboxes.get_mut(hh) {
                *dst = hb;
            }
        }
    }
}
