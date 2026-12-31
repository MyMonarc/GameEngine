#include "input.h"
#include <cmath>

void InputState::down(int32_t id, float x, float y, float w, float h) {
    const Layout l = Layout::make(w, h);
    if (y < l.hudHeight) {
        cycleMode = true;
    } else if (l.atk.hit(x, y)) {
        flags |= ENGINE_INPUT_ATTACK;
    } else if (l.dsh.hit(x, y)) {
        flags |= ENGINE_INPUT_DASH;
    } else if (x < w * 0.4f && stickId < 0) {
        stickId = id;
        originX = x;
        originY = y;
    } else {
        flags |= ENGINE_INPUT_TAP;
        tapX = x;
        tapY = y;
    }
}

void InputState::process(android_app* app, float w, float h) {
    android_input_buffer* ib = android_app_swap_input_buffers(app);
    if (!ib) return;
    const float range = (w < h ? w : h) * 0.12f;

    for (uint64_t i = 0; i < ib->motionEventsCount; ++i) {
        const GameActivityMotionEvent& ev = ib->motionEvents[i];
        const int action = ev.action & AMOTION_EVENT_ACTION_MASK;
        const uint32_t idx = (ev.action & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK)
                             >> AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT;

        if (action == AMOTION_EVENT_ACTION_CANCEL) {
            stickId = -1;
            moveX = moveY = 0;
            continue;
        }
        for (uint32_t p = 0; p < ev.pointerCount; ++p) {
            const int32_t id = ev.pointers[p].id;
            const float x = GameActivityPointerAxes_getX(&ev.pointers[p]);
            const float y = GameActivityPointerAxes_getY(&ev.pointers[p]);
            const bool changed = p == idx;

            if ((action == AMOTION_EVENT_ACTION_DOWN || action == AMOTION_EVENT_ACTION_POINTER_DOWN) && changed) {
                down(id, x, y, w, h);
            } else if (action == AMOTION_EVENT_ACTION_MOVE && id == stickId) {
                moveX = (x - originX) / range;
                moveY = (y - originY) / range;
                const float len = std::sqrt(moveX * moveX + moveY * moveY);
                if (len > 1.0f) { moveX /= len; moveY /= len; }
            } else if ((action == AMOTION_EVENT_ACTION_UP || action == AMOTION_EVENT_ACTION_POINTER_UP) &&
                       changed && id == stickId) {
                stickId = -1;
                moveX = moveY = 0;
            }
        }
    }
    android_app_clear_motion_events(ib);
    android_app_clear_key_events(ib);
}
