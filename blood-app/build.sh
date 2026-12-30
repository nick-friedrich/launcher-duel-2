#!/bin/sh
# Builds out/launcher-blood and puts the emoji list next to it.
set -e
cd "$(dirname "$0")"
mkdir -p out
"$(command -v blood || echo ~/.blood/bin/blood)" build --release -o out/launcher-blood
cp emoji.tsv out/
