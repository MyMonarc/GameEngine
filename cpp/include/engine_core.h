// Contrato FFI. Espejo exacto de engine_core/src/ffi.rs (ABI v1).
#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

#define ENGINE_ABI_VERSION 1u

enum { ENGINE_INPUT_TAP = 1u, ENGINE_INPUT_ATTACK = 2u, ENGINE_INPUT_DASH = 4u };
enum { ENGINE_EV_SPAWN = 1, ENGINE_EV_ATTACK, ENGINE_EV_HIT, ENGINE_EV_DEATH, ENGINE_EV_DASH, ENGINE_EV_LOADED };
enum { ENGINE_STAT_ATTACK = 0, ENGINE_STAT_DEFENSE, ENGINE_STAT_SPEED };
enum { ENGINE_ITEM_IFRAMES = 1u, ENGINE_ITEM_PLAYER = 2u };

typedef struct Engine Engine;

typedef struct { float fixed_hz, max_dt, world_half_extent; } EngineConfig;
typedef struct { float move_x, move_y, tap_x, tap_y, screen_w, screen_h; uint32_t flags; } EngineInput;
typedef struct { uint32_t steps; float alpha; uint32_t entity_count, events_pending; } EngineFrameInfo;
typedef struct {
    uint32_t id, team, rig_id, anim_state;
    float anim_time, world_x, world_y, screen_x, screen_y, radius_px, facing, hp01;
    uint32_t flags;
} EngineRenderItem;
typedef struct { uint32_t kind, a, b; float value, x, y; } EngineEvent;
typedef struct { float fps_instant, fps_avg, fps_low1, frame_ms, work_ms, ceiling_fps; uint32_t samples; } EnginePerf;
typedef struct { float target_x, target_y, yaw, pitch, zoom, pixels_per_unit, screen_w, screen_h; } EngineCamera;

uint32_t engine_abi_version(void);
Engine*  engine_create(const EngineConfig* cfg);
void     engine_destroy(Engine* e);
void     engine_frame(Engine* e, float dt, const EngineInput* in, EngineFrameInfo* info);
void     engine_set_paused(Engine* e, uint32_t paused);
void     engine_set_time_scale(Engine* e, float scale);
void     engine_hitstop(Engine* e, float seconds);
uint32_t engine_spawn(Engine* e, uint32_t team, float x, float y, uint32_t rig_id);
uint32_t engine_despawn(Engine* e, uint32_t id);
void     engine_set_player(Engine* e, uint32_t id);
uint32_t engine_add_modifier(Engine* e, uint32_t id, uint32_t stat, float add, float mul, float seconds);
uint32_t engine_render_items(const Engine* e, EngineRenderItem* out, uint32_t cap);
uint32_t engine_poll_events(Engine* e, EngineEvent* out, uint32_t cap);
void     engine_camera(const Engine* e, EngineCamera* out);
void     engine_perf_push(Engine* e, float frame_s, float work_s);
void     engine_perf_get(Engine* e, EnginePerf* out);
void     engine_perf_reset(Engine* e);
uint32_t engine_save(const Engine* e, uint8_t* out, uint32_t cap);
uint32_t engine_load(Engine* e, const uint8_t* data, uint32_t len);

#ifdef __cplusplus
}
static_assert(sizeof(EngineConfig) == 12, "ABI");
static_assert(sizeof(EngineInput) == 28, "ABI");
static_assert(sizeof(EngineFrameInfo) == 16, "ABI");
static_assert(sizeof(EngineRenderItem) == 52, "ABI");
static_assert(sizeof(EngineEvent) == 24, "ABI");
static_assert(sizeof(EnginePerf) == 28, "ABI");
static_assert(sizeof(EngineCamera) == 32, "ABI");
#endif
