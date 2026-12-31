use crate::events::*;
use crate::math::Vec2;
use crate::perf::Perf;
use crate::pool::Pool;
use crate::save;
use crate::time::Clock;
use crate::world::*;

#[test]
fn clock_clamps_pauses_and_hitstops() {
    let mut c = Clock::new(64.0, 0.125);
    assert_eq!(c.advance(5.0), 8);
    c.hitstop(0.0625);
    assert_eq!(c.advance(0.0625), 0);
    assert_eq!(c.advance(0.03125), 2);
    c.paused = true;
    assert_eq!(c.advance(0.1), 0);
}

#[test]
fn stale_handles_are_rejected() {
    let mut p: Pool<u32> = Pool::new(1);
    let a = p.alloc(1).unwrap();
    assert!(p.alloc(2).is_none());
    assert!(p.release(a));
    let b = p.alloc(3).unwrap();
    assert!(a != b && p.get(a).is_none() && p.get(b) == Some(&3));
}

#[test]
fn camera_round_trip() {
    let mut w = World::new(60.0, 0.1, 64.0);
    w.camera.resize(1080.0, 2400.0);
    let p = Vec2::new(3.0, -2.0);
    let q = w.camera.screen_to_ground(w.camera.world_to_screen(p));
    assert!(p.sub(q).len() < 1e-3);
}

#[test]
fn attack_hits_once() {
    let mut w = World::new(60.0, 0.1, 64.0);
    w.player = w.spawn(0, 0.0, 0.0, 0);
    let foe = w.spawn(1, 1.0, 0.0, 0);
    let input = EngineInput { flags: INPUT_ATTACK, screen_w: 800.0, screen_h: 600.0, ..Default::default() };
    // Frame sin paso fijo: la acción debe quedar retenida.
    assert_eq!(w.frame(0.001, &input), 0);
    let idle = EngineInput { flags: 0, ..input };
    for _ in 0..30 {
        w.frame(1.0 / 60.0, &idle);
    }
    let mut hits = 0;
    while let Some(e) = w.events.pop() {
        hits += u32::from(e.kind == EV_HIT);
    }
    assert_eq!(hits, 1);
    assert!(w.ents.get(foe).unwrap().stats.hp < 100.0);
}

#[test]
fn save_round_trip_and_corruption() {
    let mut a = World::new(60.0, 0.1, 64.0);
    a.player = a.spawn(0, 2.0, 3.0, 7);
    let mut buf = vec![0u8; save::size(&a)];
    assert_eq!(save::write(&a, &mut buf), Some(buf.len()));
    let mut b = World::new(60.0, 0.1, 64.0);
    assert!(save::read(&mut b, &buf));
    assert_eq!(b.ents.get(b.player).unwrap().rig, 7);
    buf[12] ^= 1;
    assert!(!save::read(&mut b, &buf));
    assert_eq!(b.ents.len(), 1);
}

#[test]
fn one_percent_low() {
    let mut p = Perf::new();
    for _ in 0..99 {
        p.push(0.01, 0.002);
    }
    p.push(0.05, 0.002);
    let s = p.snapshot();
    assert!((s.fps_low1 - 20.0).abs() < 0.1);
    assert!((s.ceiling_fps - 500.0).abs() < 1.0);
}
