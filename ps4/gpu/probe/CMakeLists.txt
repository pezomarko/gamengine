# Stage 2's probe (ps4/gpu/README.md): a Rust static library behind a C main, linked by ps4-kit's
# CMake with the kit's runtime, RADV and presenter. Configured by ps4/gpu/kit-link.sh inside the
# image with -DGM_RUST_LIB=<the static library>.
cmake_minimum_required(VERSION 3.20)
project(gm_gpu_probe C CXX ASM)
include($ENV{HOME}/ps4-kit/ps4-kit.cmake)
include(${CMAKE_CURRENT_LIST_DIR}/../cmake/rust-kit.cmake)

set(GM_RUST_LIB "" CACHE FILEPATH "the probe's Rust static library")
if (NOT EXISTS "${GM_RUST_LIB}")
    message(FATAL_ERROR "GM_RUST_LIB '${GM_RUST_LIB}' does not exist")
endif ()

add_executable(gm_gpu_probe c/main.c)
ps4_gpu_rust_app(gm_gpu_probe ${GM_RUST_LIB})
