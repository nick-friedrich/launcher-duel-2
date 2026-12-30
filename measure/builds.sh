#!/bin/zsh
# Clean release builds, one at a time, everything already downloaded. Blood gets an empty store, Rust an empty target folder.
cd ${0:a:h}/..; zmodload zsh/datetime; X=.toolchain/buildtest
run() { local a=$1 t=$EPOCHREALTIME; shift; "$@" > .toolchain/build-$a.log 2>&1 && printf '%s,clean_release,%.1f\n' $a $((EPOCHREALTIME - t)) || echo "$a failed"; }
echo app,metric,seconds
for i in 1 2 3; do
  run rattle rattle-app/build.sh
  rm -rf $X; mkdir -p $X
  (cd blood-app; t=$EPOCHREALTIME; ~/.blood/bin/blood build --release --db ../$X/db -o ../$X/launcher-blood > ../.toolchain/build-blood.log 2>&1 && printf 'blood,clean_release,%.1f\n' $((EPOCHREALTIME - t)) || echo "blood failed")
done
for a in gpui rune; do
  rm -rf $X; mkdir -p $X
  (cd rust/$a-app; run() { "$@" }; t=$EPOCHREALTIME; CARGO_TARGET_DIR=$PWD/../../$X cargo build --release --offline --locked > ../$a-build.log 2>&1 && printf '%s,clean_release,%.1f\n' $a $((EPOCHREALTIME - t)) || echo "$a failed")
done
rm -rf $X
