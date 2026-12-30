#!/bin/zsh
# Release rebuild after a one-word edit in the placeholder text, five different edits per app, one build at a time. Sources are always restored.
cd ${0:a:h}/..; zmodload zsh/datetime; setopt nullglob
typeset -A F=(rattle "$(grep -l 'or calculate' rattle-app/src/*.rt | head -1)" blood "$(grep -l 'or calculate' blood-app/*.blood | head -1)" gpui "$(grep -l 'or calculate' rust/gpui-app/src/*.rs rust/core/src/*.rs | head -1)" rune "$(grep -l 'or calculate' rust/rune-app/src/*.rs rust/core/src/*.rs | head -1)")
B=.toolchain/edit-backup; mkdir -p $B
for a in ${(k)F}; do cp -p $F[$a] $B/$a; done
back() { for a in ${(k)F}; do cp $B/$a $F[$a]; done }
trap back EXIT INT TERM
build() { case $1 in rattle|blood) $1-app/build.sh;; *) (cd rust/$1-app; cargo build --release --offline --locked);; esac }
echo app,metric,seconds
for a in rattle blood gpui rune; do
  build $a > .toolchain/edit-$a.log 2>&1 || { echo "$a failed"; continue }
  for i in 1 2 3 4 5; do
    sed "s/or calculate/or compute $i/" $B/$a > $F[$a]; t=$EPOCHREALTIME
    build $a >> .toolchain/edit-$a.log 2>&1 && printf '%s,edit_release,%.2f\n' $a $((EPOCHREALTIME - t)) || echo "$a failed"
  done
  cp $B/$a $F[$a]; build $a >> .toolchain/edit-$a.log 2>&1
done
