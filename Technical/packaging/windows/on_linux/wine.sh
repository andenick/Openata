#!/bin/bash
# wine.sh program args...   runs a Windows program in our own Wine folder, with a clean environment. WENV="A=b" adds variables, T=seconds.
S=$(cd "$(dirname "$0")" && pwd)
exec env -i LC_ALL=C.UTF-8 HOME=$S/wh PATH=/usr/bin:/bin WINEPREFIX=$S/prefix WINEDEBUG=${WINEDEBUG:--all} WINEDLLOVERRIDES="mscoree,mshtml=" DISPLAY=${DISPLAY_NO:-:593} LIBGL_ALWAYS_SOFTWARE=1 $WENV timeout ${T:-600} /usr/lib/wine/wine64 "$@"
