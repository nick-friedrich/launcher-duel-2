#!/bin/zsh
# More clean Rust release builds, one at a time, into an empty target folder, everything already downloaded.
cd ${0:a:h}/..; zmodload zsh/datetime; X=.toolchain/buildtest
for a in $@; do
  rm -rf $X; mkdir -p $X
  (cd rust/$a-app; t=$EPOCHREALTIME; CARGO_TARGET_DIR=$PWD/../../$X cargo build --release --offline --locked > ../$a-build.log 2>&1 && printf '%s,clean_release,%.1f\n' $a $((EPOCHREALTIME - t)) || echo "$a failed")
done
rm -rf $X
