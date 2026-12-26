#!/bin/sh
set -eu
mkdir -p target
rgbasm -Wall -Werror -o target/walk.o asm/walk.asm
rgblink -m target/walk.map -n target/walk.sym -o target/walk.gb target/walk.o
# Header and global sums only. Leave the logo blank.
rgbfix -f hg -p 0 -t "WALK HOME" target/walk.gb
cargo run --quiet --frozen -- inspect target/walk.gb
cargo run --frozen --release --manifest-path replay/Cargo.toml
