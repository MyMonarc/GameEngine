// Táctil: joystick flotante (izquierda), tap-to-move (derecha), botones ATK / DSH, HUD.
#pragma once
#include <android/input.h>
#include <game-activity/native_app_glue/android_native_app_glue.h>
#include "engine_core.h"

struct Button { float x, y, size; bool hit(float px, float py) const {
    return px >= x && px <= x + size && py >= y && py <= y + size; } };

struct Layout {
    Button atk, dsh;
    float hudHeight;
    static Layout make(float w, float h) {
        const float s = (w < h ? w : h) * 0.16f;
        return {{w - s * 1.3f, h - s * 1.5f, s}, {w - s * 2.6f, h - s * 1.5f, s}, h * 0.12f};
    }
};

struct InputState {
    int32_t stickId = -1;
    float originX = 0, originY = 0, moveX = 0, moveY = 0;
    float tapX = 0, tapY = 0;
    uint32_t flags = 0;  // acciones de un solo disparo
    bool cycleMode = false;

    void reset() { *this = InputState{}; }
    void process(android_app* app, float w, float h);

private:
    void down(int32_t id, float x, float y, float w, float h);
};
