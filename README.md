# Motor Iso v0.1

Base de motor (no un juego) para RPGs isométricos en Android arm64-v8a.
Rust simula; C++ maneja Android, táctil y dibujo.

## Árbol

```
Cargo.toml                 workspace y perfil release
CMakeLists.txt             compila Rust + C++ en un único libengine.so
engine_core/src/
  time.rs perf.rs          fixed step, hitstop, FPS / 1% low
  pool.rs grid.rs          pools fijos y grilla espacial
  world.rs combat.rs       entidades, stats, hitboxes, knockback
  events.rs camera.rs      bus de eventos y rig isométrico
  save.rs ffi.rs tests.rs  persistencia, frontera C, pruebas
cpp/include/               engine_core.h (contrato) y hooks.h (.glb / audio)
cpp/src/                   main.cpp, input.cpp, gfx.cpp
android/                   envoltorio Gradle mínimo (manifest + 1 clase Java)
.github/workflows/         android.yml
```

## Compilar

Requisitos: Rust estable, JDK 17, Android SDK 36, NDK 28.2.13676358, CMake 3.22.1, Gradle 8.13.

```bash
rustup target add aarch64-linux-android
cargo test -p engine_core
gradle -p android assembleRelease
adb install -r android/app/build/outputs/apk/release/app-release.apk
```

No se incluye el Gradle wrapper (es un binario). Para crearlo: `cd android && gradle wrapper --gradle-version 8.13`.

## Contrato FFI

| Grupo | Funciones |
|---|---|
| Vida | `engine_abi_version`, `engine_create`, `engine_destroy` |
| Loop | `engine_frame`, `engine_set_paused`, `engine_set_time_scale`, `engine_hitstop` |
| Entidades | `engine_spawn`, `engine_despawn`, `engine_set_player`, `engine_add_modifier` |
| Salida | `engine_render_items`, `engine_poll_events`, `engine_camera` |
| Rendimiento | `engine_perf_push`, `engine_perf_get`, `engine_perf_reset` |
| Save | `engine_save`, `engine_load` |

Reglas: un solo hilo por `Engine`; los buffers son del llamador; handle `0` es inválido;
tamaños de struct verificados en ambos lados; al cambiar el contrato, subir `ABI_VERSION`.
No hay asignaciones en Rust después de `engine_create`.

## Controles de la demo

- Arrastrar en el 40% izquierdo: joystick. Tocar en otra zona: tap-to-move.
- Botones `ATK` y `DSH`.
- Tocar la franja superior: VSYNC -> CAP 30 -> BENCH.

## Leer el rendimiento

- `FPS`, `AVG`, `1%`: instantáneo, promedio y 1% low (media del 1% de frames más lentos, ventana de 2048).
- `MS`: intervalo entre frames. `WORK`: tiempo sin esperas. `TECHO` = 1000 / WORK.
- En VSYNC, `WORK` es casi solo CPU (puede incluir bloqueos del driver). En BENCH se añade `glFinish`,
  así que incluye GPU. BENCH pide swap interval 0, pero muchos dispositivos siguen limitando a la pantalla:
  **`TECHO` es la cifra útil**, aunque es una estimación y no equivale al FPS de Godot sin tope.
- `THERMAL`: 0 normal; 3 o más, throttling severo. Medir en release, desenchufado y en frío.

## Enchufar .glb y audio

- Implementa `IAnimator`: `rig_id`, `anim_state` (0 idle, 1 mover, 2 atacar), `anim_time`, `world_x/y` y
  `facing` llegan en cada `EngineRenderItem`. Carga con `cgltf` + `AAssetManager`; necesitará proyección 3D
  y depth buffer propios usando `EngineCamera`.
- Implementa `IAudio` (p. ej. con Oboe o miniaudio) y reacciona a `EngineEvent`.

## Huella

Sin assets, lo esperable es un APK de pocos MB, muy por debajo del objetivo de 30-100 MB (sin medir;
el workflow imprime el tamaño). El presupuesto queda para texturas (ASTC), mallas y audio (Opus/Vorbis).

## Fuera de v0.1 (a propósito)

| Fuera | Motivo / coste de añadirlo |
|---|---|
| ECS genérico o Bevy | Más tiempo de build y tamaño; un pool fijo alcanza para 1024 entidades |
| Vulkan, PBR, sombras | GLES3 basta para validar; Vulkan multiplica el código |
| Carga .glb, skinning | Depende del pipeline de arte |
| Motor de audio, física | Solo hooks y colisión circular |
| Red / MMO | Pide servidor autoritativo y decidir determinismo (se usa f32) |
| Pathfinding | Tap-to-move va en línea recta, sin obstáculos |
| Swappy | Mejor pacing a cambio de otra dependencia |
| serde, otras ABIs | Menos crates y un solo target |

El save no guarda cooldowns, modificadores temporales ni hitboxes. La demo recarga el último
estado; para reiniciarla, borra los datos de la app.
