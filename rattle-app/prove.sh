#!/bin/sh
# Proves pick/: whatever arrow is pressed, the selected result exists. usage: prove.sh [SOURCE PROOF]
set -e
here=$(cd "$(dirname "$0")" && pwd)
RATTLE=${RATTLE:-$here/../.toolchain/rattle}
src=${1:-$here/pick/src/lib.rt}; proof=${2:-$here/pick/proofs/Lib.antt}
export TMPDIR="$RATTLE/../tmp" PYTHONDONTWRITEBYTECODE=1
cd "$RATTLE"
exec sandbox-exec -D HOME="$HOME" -D ROOT="$(cd "$here/.." && pwd)" -f "$here/../box.sb" "$(command -v python3)" -I "$here/prove.py" "$RATTLE" "$src" "$proof"
