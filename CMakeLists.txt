cmake_minimum_required(VERSION 3.22.1)
project(engine LANGUAGES C CXX)

if(NOT ANDROID_ABI STREQUAL "arm64-v8a")
  message(FATAL_ERROR "v0.1 solo soporta arm64-v8a")
endif()

find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)
set(RUST_TARGET aarch64-linux-android)
set(CARGO_OUT "${CMAKE_BINARY_DIR}/cargo")
set(RUST_LIB "${CARGO_OUT}/${RUST_TARGET}/release/libengine_core.a")

# Cargo decide qué recompilar. Un staticlib no necesita configurar linker.
add_custom_target(rust_core
  COMMAND ${CARGO} build --release -p engine_core --target ${RUST_TARGET} --target-dir ${CARGO_OUT}
  BYPRODUCTS ${RUST_LIB}
  WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
  USES_TERMINAL VERBATIM)

add_library(engine_core STATIC IMPORTED)
set_target_properties(engine_core PROPERTIES IMPORTED_LOCATION ${RUST_LIB})

find_package(game-activity REQUIRED CONFIG)

add_library(engine SHARED cpp/src/main.cpp cpp/src/gfx.cpp cpp/src/input.cpp)
add_dependencies(engine rust_core)
target_include_directories(engine PRIVATE cpp/include)
target_compile_features(engine PRIVATE cxx_std_17)
target_compile_options(engine PRIVATE -Wall -Wextra -fno-exceptions -fno-rtti -ffunction-sections -fdata-sections)
target_link_libraries(engine PRIVATE
  engine_core game-activity::game-activity_static android log EGL GLESv3 dl m)
# -u: conserva el punto de entrada JNI de GameActivity. 16 KB: requisito de Android 15+.
target_link_options(engine PRIVATE
  -Wl,--gc-sections -Wl,-z,max-page-size=16384
  -u Java_com_google_androidgamesdk_GameActivity_initializeNativeCode)
