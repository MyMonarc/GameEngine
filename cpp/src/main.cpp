// Ciclo de vida Android + loop principal + puente con el núcleo Rust.
#include <android/log.h>
#include <android/thermal.h>
#include <game-activity/native_app_glue/android_native_app_glue.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <memory>
#include <string>
#include <time.h>

#include "engine_core.h"
#include "gfx.h"
#include "hooks.h"
#include "input.h"

#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, "engine", __VA_ARGS__)

namespace {

constexpr uint32_t kMaxItems = 1024;
constexpr uint32_t kDummies = 200;  // carga de prueba
constexpr uint32_t kSaveCap = 8 + 1024 * 48 + 4;
enum Mode { kVsync, kCap30, kBench, kModeCount };

struct App {
    android_app* android = nullptr;
    Engine* engine = nullptr;
    Gfx gfx;
    InputState input;
    NullAnimator animator;
    NullAudio audio;
    AThermalManager* thermal = nullptr;
    int mode = kVsync;
    bool resumed = false, focused = false;
    int64_t last = 0, lastHud = 0;
    int width = 1, height = 1;
    EnginePerf perf{};
    int thermalStatus = 0;
    uint32_t entities = 0;
    EngineRenderItem items[kMaxItems];
    uint8_t saveBuf[kSaveCap];

    bool active() const { return resumed && focused && gfx.ready(); }
};

int64_t nowNs() {
    timespec t{};
    clock_gettime(CLOCK_MONOTONIC, &t);
    return static_cast<int64_t>(t.tv_sec) * 1000000000LL + t.tv_nsec;
}

std::string savePath(const App& a) {
    return std::string(a.android->activity->internalDataPath) + "/save.bin";
}

// Escritura atómica: tmp + rename.
void save(App& a) {
    const uint32_t n = engine_save(a.engine, a.saveBuf, kSaveCap);
    if (!n) return;
    const std::string path = savePath(a), tmp = path + ".tmp";
    FILE* f = std::fopen(tmp.c_str(), "wb");
    if (!f) return;
    const bool ok = std::fwrite(a.saveBuf, 1, n, f) == n;
    if (std::fclose(f) == 0 && ok) std::rename(tmp.c_str(), path.c_str());
}

bool load(App& a) {
    FILE* f = std::fopen(savePath(a).c_str(), "rb");
    if (!f) return false;
    const size_t n = std::fread(a.saveBuf, 1, kSaveCap, f);
    std::fclose(f);
    return engine_load(a.engine, a.saveBuf, static_cast<uint32_t>(n)) != 0;
}

void spawnDemo(App& a) {
    engine_set_player(a.engine, engine_spawn(a.engine, 0, 0.0f, 0.0f, 0));
    for (uint32_t i = 0; i < kDummies; ++i) {
        const float ang = i * 2.39996f, r = 3.0f + std::sqrt(static_cast<float>(i)) * 1.6f;
        engine_spawn(a.engine, 1, std::cos(ang) * r, std::sin(ang) * r, 1);
    }
}

void applyMode(App& a) {
    a.gfx.setSwapInterval(a.mode == kBench ? 0 : 1);
    engine_perf_reset(a.engine);
    a.last = 0;
}

void onCmd(android_app* android, int32_t cmd) {
    App& a = *static_cast<App*>(android->userData);
    const bool wasActive = a.active();
    switch (cmd) {
        case APP_CMD_INIT_WINDOW:
            if (android->window && a.gfx.init(android->window)) applyMode(a);
            break;
        case APP_CMD_TERM_WINDOW:
            a.animator.onContextLost();
            a.gfx.shutdown();
            break;
        case APP_CMD_RESUME: a.resumed = true; break;
        case APP_CMD_PAUSE:
            a.resumed = false;
            save(a);
            break;
        case APP_CMD_GAINED_FOCUS: a.focused = true; break;
        case APP_CMD_LOST_FOCUS: a.focused = false; break;
        default: break;
    }
    if (wasActive != a.active()) {
        // Pausa limpia: sin salto de dt ni inputs colgados al volver.
        engine_set_paused(a.engine, a.active() ? 0 : 1);
        a.audio.setPaused(!a.active());
        a.input.reset();
        a.last = 0;
        engine_perf_reset(a.engine);
    }
}

void drawWorld(App& a, uint32_t n) {
    EngineCamera cam{};
    engine_camera(a.engine, &cam);
    // Orden del pintor. std::sort trabaja en el sitio.
    std::sort(a.items, a.items + n, [](const EngineRenderItem& x, const EngineRenderItem& y) {
        return x.screen_y < y.screen_y;
    });
    for (uint32_t i = 0; i < n; ++i) {
        const EngineRenderItem& it = a.items[i];
        if (a.animator.draw(it, cam)) continue;
        const float r = it.radius_px, x = it.screen_x, y = it.screen_y;
        a.gfx.diamond(x, y, r * 1.2f, r * 0.6f, {0, 0, 0, 1});
        Color c = (it.flags & ENGINE_ITEM_PLAYER) ? Color{0.3f, 0.8f, 1.0f, 1} : Color{0.9f, 0.4f, 0.3f, 1};
        if (it.flags & ENGINE_ITEM_IFRAMES) c = {1, 1, 1, 1};
        if (it.anim_state == 2) c = {1, 0.9f, 0.3f, 1};
        a.gfx.rect(x - r * 0.6f, y - r * 2.0f, r * 1.2f, r * 2.0f, c);
        if (it.hp01 < 1.0f) a.gfx.rect(x - r, y - r * 2.5f, r * 2.0f * it.hp01, r * 0.25f, {0.3f, 1, 0.3f, 1});
    }
}

void drawHud(App& a) {
    const Layout l = Layout::make(static_cast<float>(a.width), static_cast<float>(a.height));
    const float px = std::max(2.0f, std::min(a.width, a.height) / 220.0f);
    const Color white{1, 1, 1, 1};
    static const char* const names[kModeCount] = {"VSYNC", "CAP 30", "BENCH"};
    const EnginePerf& p = a.perf;
    char line[96];
    const float x = px * 6, y = l.hudHeight * 0.35f;
    std::snprintf(line, sizeof line, "%s  FPS %.0f  AVG %.0f  1%% %.0f", names[a.mode], p.fps_instant,
                  p.fps_avg, p.fps_low1);
    a.gfx.text(x, y, px, line, white);
    std::snprintf(line, sizeof line, "MS %.2f  WORK %.2f  TECHO %.0f", p.frame_ms, p.work_ms, p.ceiling_fps);
    a.gfx.text(x, y + px * 7, px, line, white);
    std::snprintf(line, sizeof line, "ENT %u  THERMAL %d", a.entities, a.thermalStatus);
    a.gfx.text(x, y + px * 14, px, line, white);

    a.gfx.rect(l.atk.x, l.atk.y, l.atk.size, l.atk.size, {0.6f, 0.2f, 0.2f, 1});
    a.gfx.rect(l.dsh.x, l.dsh.y, l.dsh.size, l.dsh.size, {0.2f, 0.3f, 0.6f, 1});
    a.gfx.text(l.atk.x + l.atk.size * 0.2f, l.atk.y + l.atk.size * 0.4f, px, "ATK", white);
    a.gfx.text(l.dsh.x + l.dsh.size * 0.2f, l.dsh.y + l.dsh.size * 0.4f, px, "DSH", white);
}

void frame(App& a) {
    const int64_t start = nowNs();
    const float dt = a.last ? static_cast<float>(start - a.last) * 1e-9f : 0.0f;
    a.last = start;

    if (!a.gfx.begin(a.width, a.height)) return;
    const float w = static_cast<float>(a.width), h = static_cast<float>(a.height);
    if (a.input.cycleMode) {
        a.input.cycleMode = false;
        a.mode = (a.mode + 1) % kModeCount;
        applyMode(a);
    }

    const EngineInput in{a.input.moveX, a.input.moveY, a.input.tapX, a.input.tapY, w, h, a.input.flags};
    a.input.flags = 0;
    EngineFrameInfo info{};
    engine_frame(a.engine, dt, &in, &info);
    a.entities = info.entity_count;

    EngineEvent events[64];
    for (uint32_t n; (n = engine_poll_events(a.engine, events, 64)) > 0;)
        for (uint32_t i = 0; i < n; ++i) a.audio.onEvent(events[i]);

    drawWorld(a, engine_render_items(a.engine, a.items, kMaxItems));

    if (start - a.lastHud > 250000000LL) {  // 4 Hz
        a.lastHud = start;
        engine_perf_get(a.engine, &a.perf);
        if (a.thermal) a.thermalStatus = AThermal_getCurrentThermalStatus(a.thermal);
    }
    drawHud(a);
    a.gfx.flush();

    if (a.mode == kBench) glFinish();  // incluye el coste de GPU en WORK
    const float work = static_cast<float>(nowNs() - start) * 1e-9f;
    if (dt > 0.0f) engine_perf_push(a.engine, dt, work);  // intervalo anterior, trabajo actual

    if (!a.gfx.swap()) {
        a.gfx.shutdown();
        if (a.android->window && a.gfx.init(a.android->window)) applyMode(a);
        return;
    }
    if (a.mode == kCap30) {
        const int64_t deadline = start + 33333333LL;
        const timespec ts{static_cast<time_t>(deadline / 1000000000LL), static_cast<long>(deadline % 1000000000LL)};
        clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &ts, nullptr);
    }
}

}  // namespace

extern "C" void android_main(android_app* android) {
    if (engine_abi_version() != ENGINE_ABI_VERSION) {
        LOGI("ABI incompatible");
        return;
    }
    const auto owned = std::make_unique<App>();  // grande: al heap, una sola vez
    App& a = *owned;
    a.android = android;
    const EngineConfig cfg{60.0f, 0.1f, 64.0f};
    a.engine = engine_create(&cfg);
    a.thermal = AThermal_acquireManager();
    engine_set_paused(a.engine, 1);
    if (!load(a)) spawnDemo(a);

    android->userData = &a;
    android->onAppCmd = onCmd;

    while (!android->destroyRequested) {
        android_poll_source* source = nullptr;
        int events = 0;
        // En segundo plano se bloquea (0% CPU).
        while (ALooper_pollOnce(a.active() ? 0 : -1, nullptr, &events,
                                reinterpret_cast<void**>(&source)) >= 0) {
            if (source) source->process(android, source);
            if (android->destroyRequested) break;
        }
        if (android->destroyRequested) break;
        a.input.process(android, static_cast<float>(a.width), static_cast<float>(a.height));
        if (a.active()) frame(a);
    }

    a.gfx.shutdown();
    if (a.thermal) AThermal_releaseManager(a.thermal);
    engine_destroy(a.engine);
    android->userData = nullptr;
    android->onAppCmd = nullptr;
}
