# Sourced by the scripts here. W is the folder that holds them.
W=${W:-$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)}
T=x86_64-pc-windows-gnu
GCCLIB=$W/tc/usr/lib/gcc/x86_64-w64-mingw32/13-win32
export CXX_x86_64_pc_windows_gnu=$W/tc/usr/bin/x86_64-w64-mingw32-g++-win32
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-win32 AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-ar-win32
export CXXSTDLIB_STATIC_x86_64_pc_windows_gnu=1
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$W/bin/common-tone-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$W/libs -L native=$GCCLIB"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$W/target}
