#include "gfx.h"
#include <cstddef>

namespace {

const char* kVs = R"(#version 300 es
layout(location=0) in vec2 p;
layout(location=1) in vec4 c;
uniform vec2 screen;
out vec4 vc;
void main() {
  vc = c;
  gl_Position = vec4(p.x / screen.x * 2.0 - 1.0, 1.0 - p.y / screen.y * 2.0, 0.0, 1.0);
})";

const char* kFs = R"(#version 300 es
precision mediump float;
in vec4 vc;
out vec4 o;
void main() { o = vc; })";

// Fuente 3x5: cada dígito octal es una fila (de arriba abajo).
unsigned glyph(char c) {
    static const unsigned digits[10] = {075557, 026227, 071747, 071717, 055711,
                                        074717, 074757, 071111, 075757, 075717};
    static const unsigned letters[26] = {
        025755, 065656, 034443, 065556, 074647, 074644, 034553, 055755, 072227,
        011152, 055655, 044447, 057755, 065555, 025552, 065644, 025563, 065655,
        034216, 072222, 055557, 055552, 055775, 055255, 055222, 071247};
    if (c >= '0' && c <= '9') return digits[c - '0'];
    if (c >= 'A' && c <= 'Z') return letters[c - 'A'];
    switch (c) {
        case '.': return 000002;
        case ':': return 002020;
        case '%': return 051245;
        case '-': return 000700;
        case '/': return 011244;
        default: return 0;
    }
}

GLuint compile(GLenum type, const char* src) {
    GLuint s = glCreateShader(type);
    glShaderSource(s, 1, &src, nullptr);
    glCompileShader(s);
    return s;
}

}  // namespace

bool Gfx::init(ANativeWindow* window) {
    shutdown();
    display_ = eglGetDisplay(EGL_DEFAULT_DISPLAY);
    if (!eglInitialize(display_, nullptr, nullptr)) return false;

    const EGLint cfgAttr[] = {EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT, EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                              EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_NONE};
    EGLConfig config;
    EGLint n = 0;
    if (!eglChooseConfig(display_, cfgAttr, &config, 1, &n) || n < 1) return false;

    const EGLint ctxAttr[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    context_ = eglCreateContext(display_, config, EGL_NO_CONTEXT, ctxAttr);
    surface_ = eglCreateWindowSurface(display_, config, window, nullptr);
    if (context_ == EGL_NO_CONTEXT || surface_ == EGL_NO_SURFACE ||
        !eglMakeCurrent(display_, surface_, surface_, context_)) {
        shutdown();
        return false;
    }

    GLuint vs = compile(GL_VERTEX_SHADER, kVs), fs = compile(GL_FRAGMENT_SHADER, kFs);
    program_ = glCreateProgram();
    glAttachShader(program_, vs);
    glAttachShader(program_, fs);
    glLinkProgram(program_);
    glDeleteShader(vs);
    glDeleteShader(fs);
    GLint ok = 0;
    glGetProgramiv(program_, GL_LINK_STATUS, &ok);
    if (!ok) { shutdown(); return false; }
    screenLoc_ = glGetUniformLocation(program_, "screen");

    glGenVertexArrays(1, &vao_);
    glBindVertexArray(vao_);
    glGenBuffers(1, &vbo_);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glBufferData(GL_ARRAY_BUFFER, sizeof(verts_), nullptr, GL_STREAM_DRAW);
    glEnableVertexAttribArray(0);
    glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, sizeof(Vertex), nullptr);
    glEnableVertexAttribArray(1);
    glVertexAttribPointer(1, 4, GL_FLOAT, GL_FALSE, sizeof(Vertex),
                          reinterpret_cast<const void*>(offsetof(Vertex, r)));
    return true;
}

void Gfx::shutdown() {
    if (display_ != EGL_NO_DISPLAY) {
        eglMakeCurrent(display_, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
        if (context_ != EGL_NO_CONTEXT) eglDestroyContext(display_, context_);  // libera los objetos GL
        if (surface_ != EGL_NO_SURFACE) eglDestroySurface(display_, surface_);
        eglTerminate(display_);
    }
    display_ = EGL_NO_DISPLAY;
    surface_ = EGL_NO_SURFACE;
    context_ = EGL_NO_CONTEXT;
    program_ = vbo_ = vao_ = 0;
    count_ = 0;
}

void Gfx::setSwapInterval(int n) {
    if (ready()) eglSwapInterval(display_, n);
}

bool Gfx::begin(int& w, int& h) {
    if (!ready()) return false;
    eglQuerySurface(display_, surface_, EGL_WIDTH, &w);
    eglQuerySurface(display_, surface_, EGL_HEIGHT, &h);
    glViewport(0, 0, w, h);
    glClearColor(0.07f, 0.09f, 0.11f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
    glUseProgram(program_);
    glUniform2f(screenLoc_, static_cast<float>(w), static_cast<float>(h));
    count_ = 0;
    return true;
}

void Gfx::vertex(float x, float y, Color c) { verts_[count_++] = {x, y, c.r, c.g, c.b, c.a}; }

void Gfx::quad(float x0, float y0, float x1, float y1, float x2, float y2, float x3, float y3, Color c) {
    if (count_ + 6 > kMaxVerts) flush();
    vertex(x0, y0, c); vertex(x1, y1, c); vertex(x2, y2, c);
    vertex(x0, y0, c); vertex(x2, y2, c); vertex(x3, y3, c);
}

void Gfx::rect(float x, float y, float w, float h, Color c) {
    quad(x, y, x + w, y, x + w, y + h, x, y + h, c);
}

void Gfx::diamond(float cx, float cy, float rx, float ry, Color c) {
    quad(cx, cy - ry, cx + rx, cy, cx, cy + ry, cx - rx, cy, c);
}

void Gfx::text(float x, float y, float px, const char* s, Color c) {
    for (; *s; ++s, x += px * 4) {
        const unsigned g = glyph(*s);
        for (int row = 0; row < 5; ++row)
            for (int col = 0; col < 3; ++col)
                if (g & (1u << ((4 - row) * 3 + (2 - col))))
                    rect(x + col * px, y + row * px, px, px, c);
    }
}

void Gfx::flush() {
    if (count_ == 0) return;
    glBindVertexArray(vao_);
    glBindBuffer(GL_ARRAY_BUFFER, vbo_);
    glBufferSubData(GL_ARRAY_BUFFER, 0, count_ * sizeof(Vertex), verts_);
    glDrawArrays(GL_TRIANGLES, 0, count_);
    count_ = 0;
}

bool Gfx::swap() { return eglSwapBuffers(display_, surface_) == EGL_TRUE; }
