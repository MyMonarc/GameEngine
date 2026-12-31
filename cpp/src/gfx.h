// Renderer de depuración: un shader, un VBO, sin asignaciones por frame.
#pragma once
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <android/native_window.h>

struct Color { float r, g, b, a; };

class Gfx {
public:
    bool init(ANativeWindow* window);
    void shutdown();
    bool ready() const { return surface_ != EGL_NO_SURFACE; }
    void setSwapInterval(int n);
    bool begin(int& w, int& h);
    void quad(float x0, float y0, float x1, float y1, float x2, float y2, float x3, float y3, Color c);
    void rect(float x, float y, float w, float h, Color c);
    void diamond(float cx, float cy, float rx, float ry, Color c);
    void text(float x, float y, float px, const char* s, Color c);
    void flush();
    bool swap();  // false si se perdió la superficie o el contexto

private:
    static constexpr int kMaxVerts = 6 * 4096;
    struct Vertex { float x, y, r, g, b, a; };
    void vertex(float x, float y, Color c);

    EGLDisplay display_ = EGL_NO_DISPLAY;
    EGLSurface surface_ = EGL_NO_SURFACE;
    EGLContext context_ = EGL_NO_CONTEXT;
    GLuint program_ = 0, vbo_ = 0, vao_ = 0;
    GLint screenLoc_ = -1;
    int count_ = 0;
    Vertex verts_[kMaxVerts];
};
