#!/bin/sh
set -eu
mkdir -p target
assemble() {
    name=$1
    shift
    rgbasm -Wall -Werror "$@" -o "target/$name.o" asm/walk.asm
    rgblink -m "target/$name.map" -n "target/$name.sym" -o "target/$name.gb" "target/$name.o"
    # Header and global sums only. Leave the logo blank.
    rgbfix -f hg -p 0 -t "WALK HOME" "target/$name.gb"
    cargo run --quiet --frozen -- inspect "target/$name.gb"
}
assemble walk
assemble trail -D TRAIL
assemble probe -D TRAIL -D PROBE
assemble living -D LIVING
assemble living_probe -D LIVING -D LIVING_PROBE
cargo run --frozen --release --manifest-path replay/Cargo.toml
