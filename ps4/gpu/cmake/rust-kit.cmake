# A Rust program for the PS4 linked by ps4-kit's CMake (ps4/gpu/README.md, "The kit link"). Included
# after include(ps4-kit.cmake); gives ps4_gpu_rust_app(TARGET RUST_STATICLIB):
#   - the kit's runtime, wraps and eboot (ps4_kit_app) and RADV with the presenter (ps4_kit_link_mesa);
#   - stage 1's compat file (ps4/rust/compat/ps4_compat.c), with the two functions the kit's runtime
#     defines too renamed away (the table in ps4/gpu/README.md);
#   - the linker script ps4-kit.cmake wrote, with the thread-local segment aligned to exactly 32 and
#     its size padded to 32 (stage 1's measured rule, notes/stage-1.md): the console's loader places
#     the block rounded to 32 from the thread pointer, where lld rounds to the segment's alignment
#     (a smaller alignment put every initialised thread-local 8 bytes off, stage 1's run 1), and it
#     refuses a segment aligned to more than 32 ("[rtld] scan_phdr: alignment of segment 6 is 40.
#     it must be less than 32", stage 2's trip 1: the kit's signing tool, PacBrew's create-fself,
#     copies the ELF's alignment; the official one writes 0x20 whatever the ELF says);
#   - --gc-sections, as stage 1's link: std's archive members carry functions whose system calls
#     the console lacks (getpeereid); only what the program reaches must resolve.

# --- The linker script's thread-local segment -------------------------------------------------
# (Plain string(REPLACE) calls: the script's text has ';' in it, which a CMake list would split.)
function(_gm_replace_once var old new)
    string(FIND "${${var}}" "${old}" _at)
    string(FIND "${${var}}" "${old}" _last REVERSE)
    if (_at EQUAL -1 OR NOT _at EQUAL _last)
        message(FATAL_ERROR "rust-kit.cmake: '${old}' is not in ${PS4_LINK_SCRIPT} once")
    endif ()
    string(REPLACE "${old}" "${new}" _text "${${var}}")
    set(${var} "${_text}" PARENT_SCOPE)
endfunction()
file(READ ${PS4_LINK_SCRIPT} _gm_ls)
_gm_replace_once(_gm_ls ".tls : {" ".tls : ALIGN(32) {")
# (the semicolon after the pattern stays where it is and ends the inserted line)
_gm_replace_once(_gm_ls "*(.tbss .tbss.*)" "*(.tbss .tbss.*);\n\t\t. = ALIGN(32)")
file(WRITE ${PS4_LINK_SCRIPT} "${_gm_ls}")

set(GM_PS4_RUST_DIR ${CMAKE_CURRENT_LIST_DIR}/../../rust CACHE PATH "stage 1's ps4/rust")

# RUST: a Rust static library, or a file (NAME.txt) listing a Rust executable's link inputs one a
# line, in rustc's order (written by ps4/gpu/ld-kit.sh): its objects and rlibs, the static native
# libraries its crates name. For an executable, stage 1's main shim (ps4/rust/compat/ps4_main.c,
# --wrap=main) is linked too: in /data/gm-port/SHIM_NAME it takes the arguments from args.txt and
# sends standard output and error to out.txt. GM_PS4_MAIN_SHIM names another shim in its place
# (the game's client's, ps4/client/client_main.c: its folder, a list of runs).
function(ps4_gpu_rust_app target rust)
    if (rust MATCHES "\\.txt$")
        file(STRINGS "${rust}" rust_inputs)
        set(GM_PS4_SHIM_NAME "" CACHE STRING "the Rust executable's folder under /data/gm-port")
        if (NOT GM_PS4_SHIM_NAME)
            message(FATAL_ERROR "a Rust executable needs -DGM_PS4_SHIM_NAME")
        endif ()
        set(GM_PS4_MAIN_SHIM "${GM_PS4_RUST_DIR}/compat/ps4_main.c" CACHE FILEPATH
            "the Rust executable's main shim (--wrap=main)")
        add_library(${target}_shim OBJECT ${GM_PS4_MAIN_SHIM})
        target_compile_options(${target}_shim PRIVATE -O2 -Wall)
        target_compile_definitions(${target}_shim PRIVATE "GM_PS4_NAME=\"${GM_PS4_SHIM_NAME}\"")
        target_sources(${target} PRIVATE $<TARGET_OBJECTS:${target}_shim>)
        target_link_options(${target} PRIVATE --wrap=main)
        # What the game's crates name that no console library defines (__xuname, ALSA), and the
        # watchdog of watchdog.txt in the program's folder.
        add_library(${target}_gpu_compat OBJECT ${CMAKE_CURRENT_FUNCTION_LIST_DIR}/../compat/ps4_gpu_compat.c)
        target_compile_options(${target}_gpu_compat PRIVATE -O2 -Wall)
        target_compile_definitions(${target}_gpu_compat PRIVATE "GM_PS4_NAME=\"${GM_PS4_SHIM_NAME}\"")
        target_sources(${target} PRIVATE $<TARGET_OBJECTS:${target}_gpu_compat>)
    else ()
        set(rust_inputs ${rust})
    endif ()
    # Stage 1's compat file as it is. Its getrandom and getentropy are the kit's too
    # (runtime/ps4_random.c, the same kern.arandom then /dev/urandom): the kit's are kept, compat's
    # renamed. Its sceNetGetDnsInfo is for musl's resolver, which the kit's getaddrinfo wrap
    # replaces: renamed too, so that libSceNet's own answers the kit's calls. Its _Exit and abort
    # end a program the stage 1 way (LoadExec "exit", or the next eboot of stage 1's chain in
    # /data/gm-port/chain): a kit program ends through the kit's exit wrap, and a panic's abort
    # stays musl's (SIGABRT, caught by the kit's crash handler), so both are renamed away and a
    # stage 1 chain on the console never takes over a kit program.
    add_library(${target}_compat OBJECT ${GM_PS4_RUST_DIR}/compat/ps4_compat.c)
    target_compile_options(${target}_compat PRIVATE -O2 -Wall
        -Dgetrandom=gm_compat_getrandom -Dgetentropy=gm_compat_getentropy
        -DsceNetGetDnsInfo=gm_compat_sceNetGetDnsInfo -D_Exit=gm_compat__Exit -Dabort=gm_compat_abort)
    target_sources(${target} PRIVATE $<TARGET_OBJECTS:${target}_compat>)
    target_link_libraries(${target} PRIVATE ${rust_inputs})
    target_link_options(${target} PRIVATE --gc-sections --orphan-handling=warn
        -Map=${CMAKE_BINARY_DIR}/${target}.map)
    ps4_kit_link_mesa(${target})
    ps4_kit_app(${target})
endfunction()
