#!/bin/zsh
# Rebuilds the Rattle compiler from the port's source with the port's own script, offline and sandboxed. usage: rebuild.sh JOBS
set -eu
D=${0:a:h}; T=$D/.toolchain
[[ -x $T/rattle/antt/target/release/antt ]] || { echo "antt missing"; exit 1 }
N=$(dirname $(rustup which --toolchain nightly-2026-08-15 cargo))
cd $T/rattle
exec env HOME=$T/tmp/home RUSTUP_HOME=$HOME/.rustup CARGO_HOME=$T/cargo TMPDIR=$T/tmp PYTHONDONTWRITEBYTECODE=1 \
  PATH="$N:/usr/bin:/bin:/usr/sbin:/sbin" sandbox-exec -D HOME=$HOME -D ROOT=$D -f $D/box-tests.sb $(command -v python3) -B rattle/bootstrap/macos/rebuild_local.py -j $1
