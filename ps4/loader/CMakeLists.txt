# The loader's eboot (docs/PS4.md 7), linked as every program of the port is: the kit's runtime and
# its linker wraps, no graphics (ps4_kit_app). Built by ps4/kit.sh loader inside the image.
cmake_minimum_required(VERSION 3.20)
project(gm_loader C CXX ASM)
include($ENV{HOME}/ps4-kit/ps4-kit.cmake)

add_executable(gm_loader main.cpp)
target_compile_features(gm_loader PRIVATE cxx_std_20)
ps4_kit_app(gm_loader)
