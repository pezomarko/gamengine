# A Rust executable for the PS4 (gm-client, ...) linked by ps4-kit's CMake (ps4/gpu/README.md, "Rust
# executables"): rustc calls ps4/gpu/ld-kit.sh as its linker, which lists rustc's inputs in a file
# and has this project link them with the kit's runtime, RADV and presenter, stage 1's compat file
# and main shim. Configured by ps4/gpu/kit-link.sh with -DGM_RUST_LIB=<the list>
# -DGM_EXE_TARGET=<name> -DGM_PS4_SHIM_NAME=<folder under /data/gm-port>.
cmake_minimum_required(VERSION 3.20)
project(gm_rust_exe C CXX ASM)
include($ENV{HOME}/ps4-kit/ps4-kit.cmake)
include(${CMAKE_CURRENT_LIST_DIR}/../cmake/rust-kit.cmake)

set(GM_RUST_LIB "" CACHE FILEPATH "the list of the Rust executable's link inputs (NAME.txt)")
set(GM_EXE_TARGET "" CACHE STRING "the program's target name")
if (NOT EXISTS "${GM_RUST_LIB}" OR NOT GM_EXE_TARGET)
    message(FATAL_ERROR "GM_RUST_LIB ('${GM_RUST_LIB}') and GM_EXE_TARGET are needed")
endif ()

add_executable(${GM_EXE_TARGET})
ps4_gpu_rust_app(${GM_EXE_TARGET} ${GM_RUST_LIB})
