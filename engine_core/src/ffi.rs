//! Frontera C. Reglas: un solo hilo por Engine, buffers del llamador,
//! handles u32 (0 = inválido). Con panic=abort no hay unwinding hacia C++.
//! Cualquier cambio aquí exige actualizar cpp/include/engine_core.h y ABI_VERSION.
use crate::camera::EngineCamera;
use crate::combat::{Modifier, STAT_SPEED};
use crate::events::EngineEvent;
use crate::math::Vec2;
use crate::perf::{EnginePerf, Perf};
use crate::save;
use crate::world::{EngineInput, World, RADIUS};
use std::mem::size_of;
use std::slice;

pub const ABI_VERSION: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EngineConfig {
    pub fixed_hz: f32,
    pub max_dt: f32,
    pub world_half_extent: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EngineFrameInfo {
    pub steps: u32,
    pub alpha: f32,
    pub entity_count: u32,
    pub events_pending: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EngineRenderItem {
    pub id: u32,
    pub team: u32,
    pub rig_id: u32,
    pub anim_state: u32,
    pub anim_time: f32,
    pub world_x: f32,
    pub world_y: f32,
    pub screen_x: f32,
    pub screen_y: f32,
    pub radius_px: f32,
    pub facing: f32,
    pub hp01: f32,
    pub flags: u32, // bit0: i-frames, bit1: jugador
}

const _: () = {
    assert!(size_of::<EngineConfig>() == 12);
    assert!(size_of::<EngineInput>() == 28);
    assert!(size_of::<EngineFrameInfo>() == 16);
    assert!(size_of::<EngineRenderItem>() == 52);
    assert!(size_of::<EngineEvent>() == 24);
    assert!(size_of::<EnginePerf>() == 28);
    assert!(size_of::<EngineCamera>() == 32);
};

pub struct Engine {
    pub(crate) world: World,
    pub(crate) perf: Perf,
}

#[no_mangle]
pub extern "C" fn engine_abi_version() -> u32 { ABI_VERSION }

/// # Safety
/// `cfg` es nulo o válido.
#[no_mangle]
pub unsafe extern "C" fn engine_create(cfg: *const EngineConfig) -> *mut Engine {
    let c = cfg.as_ref().copied().unwrap_or_default();
    let world = World::new(c.fixed_hz, c.max_dt, c.world_half_extent);
    Box::into_raw(Box::new(Engine { world, perf: Perf::new() }))
}

/// # Safety
/// `e` viene de engine_create y no se vuelve a usar.
#[no_mangle]
pub unsafe extern "C" fn engine_destroy(e: *mut Engine) {
    if !e.is_null() {
        drop(Box::from_raw(e));
    }
}

/// # Safety
/// Punteros nulos o válidos; `info` puede ser nulo.
#[no_mangle]
pub unsafe extern "C" fn engine_frame(e: *mut Engine, dt: f32, input: *const EngineInput, info: *mut EngineFrameInfo) {
    let (Some(e), Some(input)) = (e.as_mut(), input.as_ref()) else { return };
    let steps = e.world.frame(dt, input);
    if let Some(info) = info.as_mut() {
        *info = EngineFrameInfo {
            steps,
            alpha: e.world.clock.alpha(),
            entity_count: e.world.ents.len() as u32,
            events_pending: e.world.events.len() as u32,
        };
    }
}

/// # Safety
/// `e` nulo o válido (igual para todas las funciones siguientes).
#[no_mangle]
pub unsafe extern "C" fn engine_set_paused(e: *mut Engine, paused: u32) {
    if let Some(e) = e.as_mut() {
        e.world.set_paused(paused != 0);
    }
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_set_time_scale(e: *mut Engine, scale: f32) {
    if let Some(e) = e.as_mut() {
        e.world.clock.set_time_scale(scale);
    }
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_hitstop(e: *mut Engine, seconds: f32) {
    if let Some(e) = e.as_mut() {
        e.world.clock.hitstop(seconds);
    }
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_spawn(e: *mut Engine, team: u32, x: f32, y: f32, rig_id: u32) -> u32 {
    e.as_mut().map_or(0, |e| e.world.spawn(team, x, y, rig_id))
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_despawn(e: *mut Engine, id: u32) -> u32 {
    e.as_mut().map_or(0, |e| u32::from(e.world.ents.release(id)))
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_set_player(e: *mut Engine, id: u32) {
    if let Some(e) = e.as_mut() {
        e.world.player = id;
    }
}

/// Ocupa un slot libre; devuelve 0 si no hay o los datos no son válidos.
/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_add_modifier(e: *mut Engine, id: u32, stat: u32, add: f32, mul: f32, seconds: f32) -> u32 {
    let Some(e) = e.as_mut() else { return 0 };
    if stat > STAT_SPEED || !add.is_finite() || !mul.is_finite() || !(seconds > 0.0) {
        return 0;
    }
    let Some(ent) = e.world.ents.get_mut(id) else { return 0 };
    let Some(slot) = ent.mods.iter_mut().find(|m| m.remaining <= 0.0) else { return 0 };
    *slot = Modifier { stat, add, mul, remaining: seconds };
    1
}

/// Instantánea interpolada y con culling. Devuelve cuántos elementos escribió.
/// # Safety
/// `out` apunta a `cap` elementos.
#[no_mangle]
pub unsafe extern "C" fn engine_render_items(e: *const Engine, out: *mut EngineRenderItem, cap: u32) -> u32 {
    let Some(e) = e.as_ref() else { return 0 };
    if out.is_null() {
        return 0;
    }
    let out = slice::from_raw_parts_mut(out, cap as usize);
    let w = &e.world;
    let (cam, alpha) = (&w.camera, w.clock.alpha());
    let radius_px = RADIUS * cam.pixels_per_unit;
    let mut n = 0;
    for i in 0..w.ents.capacity() {
        if n == out.len() {
            break;
        }
        let Some(id) = w.ents.handle_at(i) else { continue };
        let Some(en) = w.ents.get(id) else { continue };
        let p: Vec2 = en.prev.lerp(en.pos, alpha);
        let s = cam.world_to_screen(p);
        let m = radius_px * 4.0;
        if s.x < -m || s.y < -m || s.x > cam.screen_w + m || s.y > cam.screen_h + m {
            continue;
        }
        out[n] = EngineRenderItem {
            id,
            team: en.team,
            rig_id: en.rig,
            anim_state: en.anim_state,
            anim_time: en.anim_time,
            world_x: p.x,
            world_y: p.y,
            screen_x: s.x,
            screen_y: s.y,
            radius_px,
            facing: en.facing.y.atan2(en.facing.x),
            hp01: (en.stats.hp / en.stats.max_hp.max(1.0)).clamp(0.0, 1.0),
            flags: u32::from(en.iframes > 0.0) | (u32::from(id == w.player) << 1),
        };
        n += 1;
    }
    n as u32
}

/// # Safety
/// `out` apunta a `cap` elementos.
#[no_mangle]
pub unsafe extern "C" fn engine_poll_events(e: *mut Engine, out: *mut EngineEvent, cap: u32) -> u32 {
    let Some(e) = e.as_mut() else { return 0 };
    if out.is_null() {
        return 0;
    }
    let out = slice::from_raw_parts_mut(out, cap as usize);
    let mut n = 0;
    while n < out.len() {
        let Some(ev) = e.world.events.pop() else { break };
        out[n] = ev;
        n += 1;
    }
    n as u32
}

/// # Safety
/// `out` es válido.
#[no_mangle]
pub unsafe extern "C" fn engine_camera(e: *const Engine, out: *mut EngineCamera) {
    if let (Some(e), Some(out)) = (e.as_ref(), out.as_mut()) {
        *out = e.world.camera;
    }
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_perf_push(e: *mut Engine, frame_s: f32, work_s: f32) {
    if let Some(e) = e.as_mut() {
        e.perf.push(frame_s, work_s);
    }
}

/// # Safety
/// `out` es válido.
#[no_mangle]
pub unsafe extern "C" fn engine_perf_get(e: *mut Engine, out: *mut EnginePerf) {
    if let (Some(e), Some(out)) = (e.as_mut(), out.as_mut()) {
        *out = e.perf.snapshot();
    }
}

/// # Safety
/// Ver engine_set_paused.
#[no_mangle]
pub unsafe extern "C" fn engine_perf_reset(e: *mut Engine) {
    if let Some(e) = e.as_mut() {
        e.perf.reset();
    }
}

/// Con `out` nulo devuelve el tamaño necesario; devuelve 0 si no cabe.
/// # Safety
/// `out` es nulo o apunta a `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn engine_save(e: *const Engine, out: *mut u8, cap: u32) -> u32 {
    let Some(e) = e.as_ref() else { return 0 };
    if out.is_null() {
        return save::size(&e.world) as u32;
    }
    save::write(&e.world, slice::from_raw_parts_mut(out, cap as usize)).map_or(0, |n| n as u32)
}

/// # Safety
/// `data` apunta a `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn engine_load(e: *mut Engine, data: *const u8, len: u32) -> u32 {
    let Some(e) = e.as_mut() else { return 0 };
    if data.is_null() {
        return 0;
    }
    u32::from(save::read(&mut e.world, slice::from_raw_parts(data, len as usize)))
}
