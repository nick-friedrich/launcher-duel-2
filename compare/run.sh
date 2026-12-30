#!/bin/sh
# Runs the same 17,576 searches and 9,126 calculations in Rust, Rattle and Blood and counts the differing lines.
# Needs rustc, blood and the Rattle checkout that rattle-app/build.sh uses.
set -e
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/.." && pwd); out=$here/out; mkdir -p "$out"
RATTLE=${RATTLE:-$root/.toolchain/rattle}; lib=$RATTLE/rattle/library
rustc -O --edition 2024 "$here/compare.rs" -o "$out/rust"
(cd "$RATTLE/rattle"; TMPDIR="$RATTLE/../tmp" sandbox-exec -D HOME="$HOME" -D ROOT="$root" -f "$root/box.sb" ../build/rattle build --unproved --target arm64-macos \
  -O3 --whole-program --no-fallback --crate-name compare --output "$out/rattle" --threads 4 --library-crates core,os,access,heap,global,alloc,std \
  core=$lib/core/src/lib.rt os=$lib/os/src/lib.rt,core global=$lib/global/src/lib.rt,core access=$lib/access/src/lib.rt,core,os \
  alloc=$lib/alloc/src/lib.rt,core,global heap=$lib/heap/src/lib.rt,core,os,access,alloc std=$lib/std/src/lib.rt,core,os,access,heap,global,alloc \
  compare="$here/compare.rt",core,os,std)
"$out/rust" > "$out/rust.txt"; "$out/rattle" > "$out/rattle.txt"
(cd "$root/blood-app"; blood=$(command -v blood || echo ~/.blood/bin/blood); "$blood" run check.main) > "$out/blood.txt"
wc -l "$out"/*.txt; for f in rust rattle blood; do head -1 "$out/$f.txt"; done
for l in rattle blood; do echo "$l: $(diff "$out/rust.txt" "$out/$l.txt" | grep -c '^>') lines differ from Rust"; done
