// Puntos de enchufe para animación (.glb) y audio. El núcleo no sabe quién los implementa.
#pragma once
#include "engine_core.h"

struct IAnimator {
    virtual ~IAnimator() = default;
    // Carga/enlaza el asset del rig (p. ej. assets/rigs/<rig_id>.glb).
    virtual bool loadRig(uint32_t rigId, const char* assetPath) = 0;
    // Devuelve false si no tiene ese rig: el renderer dibuja el placeholder.
    virtual bool draw(const EngineRenderItem& item, const EngineCamera& cam) = 0;
    virtual void onContextLost() = 0;  // liberar/invalidar recursos GL
};

struct IAudio {
    virtual ~IAudio() = default;
    virtual void onEvent(const EngineEvent& ev) = 0;
    virtual void setPaused(bool paused) = 0;
};

struct NullAnimator final : IAnimator {
    bool loadRig(uint32_t, const char*) override { return false; }
    bool draw(const EngineRenderItem&, const EngineCamera&) override { return false; }
    void onContextLost() override {}
};

struct NullAudio final : IAudio {
    void onEvent(const EngineEvent&) override {}
    void setPaused(bool) override {}
};
