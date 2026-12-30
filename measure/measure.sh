#!/bin/zsh
# One part of the measurements for the apps in the order given, in empty workspace 9 on display 2.
# usage: measure.sh PART APP... >> results/PART.csv     PART: launch, open, type, resize or memory
# First: swiftc -O measure.swift -o measure; mkdir -p bin; swiftc -O point.swift -o bin/point. Uses the Wimi window manager.
# The screen positions are for my displays.
# Waits until the Mac has been idle for 45 s, and gives the screen and the mouse pointer back afterwards.
set -u
D=${0:a:h}/..; W=${POINT:-$D/measure/bin}; stage=9
part=$1; shift
typeset -A code bin
code=(gpui 5 rune 15 rattle 17 blood 11)
bin=(gpui $D/rust/gpui-app/target/release/launcher-gpui rune $D/rust/rune-app/target/release/launcher-rune
     rattle $D/rattle-app/out/launcher-rattle blood $D/blood-app/out/launcher-blood)
idle() { ioreg -c IOHIDSystem | awk '/HIDIdleTime/{print int($NF/1e9);exit}' }
for _ in {1..9}; do (( $(idle) >= 45 )) && break; sleep 5; done
(( $(idle) >= 45 )) || { echo "Mac in use, not measured" >&2; exit 1 }
pgrep -f '[r]emotion render' >/dev/null && { echo "a video is rendering, not measured" >&2; exit 1 }
[[ $(wimi workspaces | awk -v w=$stage '$1 == w {print NF}') == 1 ]] || { echo "workspace $stage is not empty" >&2; exit 1 }
before=$(wimi status | awk '/^Workspace:/{print $2}'); back=($($W/point))
cleanup() { for a in gpui rune rattle blood; do pkill -x launcher-$a; done; wimi workspace $before >/dev/null; $W/point $back; }
trap cleanup EXIT INT TERM; trap '' PIPE
$W/point 3072 1000; wimi workspace $stage >/dev/null; sleep 1
n=0
for app in $@; do
  n=$((n + 1)); $D/measure/measure $app $bin[$app] $code[$app] $n $part
  [[ $(wimi status | awk '/^Workspace:/{print $2}') == $stage ]] || { echo "# left workspace $stage in block $n"; exit 1 }
done
