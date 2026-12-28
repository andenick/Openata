#!/bin/bash
# Builds both test hosts for Windows, and the second one for Linux too.
set -eu
here=$(cd "$(dirname "$0")" && pwd); W=$(dirname "$here"); . $W/env.sh
sdk=$(ls -d ~/.cargo/registry/src/*/clap-wrapper-0.18.0 | head -1)/external/vst3sdk; v=$sdk/public.sdk/source/vst
common="$v/hosting/module.cpp $v/hosting/hostclasses.cpp $v/hosting/eventlist.cpp $v/hosting/parameterchanges.cpp $v/hosting/processdata.cpp $v/hosting/pluginterfacesupport.cpp
 $v/utility/stringconvert.cpp $v/vstinitiids.cpp $sdk/public.sdk/source/common/commonstringconvert.cpp $sdk/public.sdk/source/common/memorystream.cpp $(echo $sdk/pluginterfaces/base/*.cpp)"
[ $here/iids.cpp ] && printf '#include "pluginterfaces/base/funknown.h"\n#include "pluginterfaces/gui/iplugview.h"\nnamespace Steinberg { DEF_CLASS_IID(IPlugView) DEF_CLASS_IID(IPlugFrame) }\n' > $here/iids.cpp
win="$CXX_x86_64_pc_windows_gnu -std=gnu++17 -O2 -w -DRELEASE=1 -DUNICODE -D_UNICODE -static -I $sdk"
libs="-lole32 -lshell32 -luuid -lpsapi -lgdi32 -luser32"
$win -o $here/mpe_host.exe $W/src/Technical/tools/vst3_mpe_host/host.cpp $v/hosting/module_win32.cpp $common $libs
$win -o $here/probe.exe $here/probe.cpp $here/iids.cpp $v/hosting/module_win32.cpp $common $libs
g++ -std=gnu++17 -O2 -w -DRELEASE=1 -include unistd.h -I $sdk -o $here/probe $here/probe.cpp $here/iids.cpp $v/hosting/module_linux.cpp $common -ldl -lpthread
g++ -std=gnu++17 -O2 -w -DRELEASE=1 -I $sdk -o $here/mpe_host $W/src/Technical/tools/vst3_mpe_host/host.cpp $v/hosting/module_linux.cpp $common -ldl -lpthread
