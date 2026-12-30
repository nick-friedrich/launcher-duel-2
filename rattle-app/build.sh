#!/bin/sh
# Builds ./launcher-rattle with the unofficial macOS port of Rattle. usage: build.sh [debug]
# RATTLE is a checkout of github.com/xymoxy/rattle with a compiler in build/.
set -e
here=$(cd "$(dirname "$0")" && pwd)
RATTLE=${RATTLE:-$here/../.toolchain/rattle}
mkdir -p "$here/out"; cp "$here/emoji.tsv" "$here/out/"
fast="-O3 --whole-program --no-fallback"; [ "$1" = debug ] && fast=
lib=$RATTLE/rattle/library
cd "$RATTLE/rattle"
export TMPDIR="$RATTLE/../tmp"
exec sandbox-exec -D HOME="$HOME" -D ROOT="$(cd "$here/.." && pwd)" -f "$here/../box.sb" ../build/rattle build --unproved --target arm64-macos $fast \
  --crate-name launcher --output "$here/out/launcher-rattle" --threads 4 \
  --image /System/Library/Frameworks/AppKit.framework/AppKit \
  --image /System/Library/Frameworks/Carbon.framework/Carbon \
  --library-crates core,os,access,heap,global,alloc,std \
  core=$lib/core/src/lib.rt os=$lib/os/src/lib.rt,core global=$lib/global/src/lib.rt,core \
  access=$lib/access/src/lib.rt,core,os alloc=$lib/alloc/src/lib.rt,core,global \
  heap=$lib/heap/src/lib.rt,core,os,access,alloc std=$lib/std/src/lib.rt,core,os,access,heap,global,alloc \
  pick="$here/pick/src/lib.rt",core launcher="$here/src/main.rt",core,os,std,pick
