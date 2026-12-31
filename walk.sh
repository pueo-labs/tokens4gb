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
assemble_lock() {
    name=$1
    shift
    rgbasm -Wall -Werror "$@" -o "target/$name.o" asm/lock.asm
    rgblink -m "target/$name.map" -n "target/$name.sym" -o "target/$name.gb" "target/$name.o"
    # Header and global sums only. Leave the logo blank.
    rgbfix -f hg -p 0 -t "LOW WATER" "target/$name.gb"
    cargo run --quiet --frozen -- inspect "target/$name.gb"
}
assemble_lock lock
assemble_lock lock_silhouette -D SILHOUETTE
assemble_lock lock_probe -D LOCK_PROBE
assemble_lowwater() {
    name=$1
    shift
    rgbasm -Wall -Werror "$@" -o "target/$name.o" asm/lowwater.asm
    rgblink -m "target/$name.map" -n "target/$name.sym" -o "target/$name.gb" "target/$name.o"
    # Header (MBC5 + 8 KiB battery SRAM) and global sums only. Leave the logo blank.
    rgbfix -f hg -p 0 -m 0x1b -r 0x02 -t "LOW WATER" "target/$name.gb"
    cargo run --quiet --frozen -- inspect "target/$name.gb"
}
assemble_lowwater lowwater
assemble_lowwater lowwater_probe -D LW_PROBE
cargo run --frozen --release --manifest-path replay/Cargo.toml
