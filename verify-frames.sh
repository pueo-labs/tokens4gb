#!/bin/sh
set -eu
sha256sum -c docs/walk.sha256
for name in bridge alone reeds together previous; do
    ffmpeg -nostdin -loglevel error -i "docs/frames/$name.png" -c:v ppm -f image2pipe - > "target/$name.decoded"
    cmp "target/$name.ppm" "target/$name.decoded"
done
