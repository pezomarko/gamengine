# Included into every project ps4/kit.sh configures with ps4-kit (as CMAKE_PROJECT_INCLUDE: right
# after the project's project() call, before its targets): link flags ps4-kit.cmake leaves out.
#
# The kit wraps C library functions whose wrappers call __real_<name>. When nothing else in the
# program calls <name>, the C library's member defining it is never pulled in, the name stays a
# dynamic import, and create-fself refuses the eboot ("missing module for symbol (<name>)"). The
# kit's own rule for such wraps (README, platform notes: "--wrap leaves imports behind") is an
# --undefined=<name> beside the --wrap, which ps4-kit.cmake passes for its stdio wraps and nine
# others, but not for these (kit a5913049, 2026-12-31):
#  getaddrinfo        wrapped by runtime/ps4_net.cpp. In the kit's ports the SMB/NFS layer pulls
#                     it in; with PS4_KIT_NETFS=OFF nothing does (kit-test failed on it).
#  statvfs fstatvfs   wrapped by runtime/ps4_fileat.cpp, one member of the C library. A program
#                     that never asks for free space does not pull it in (the loader failed on it;
#                     kit-test asks, through std::filesystem::space).
add_link_options(--undefined=getaddrinfo --undefined=statvfs --undefined=fstatvfs)
