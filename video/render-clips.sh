#!/bin/bash
# Render every recorded session in video/casts/ to a terminal clip (footage for the edit).
set -euo pipefail
cd "$(dirname "$0")/.."
r() { env ${TERM_FONT:+TERM_FONT=$TERM_FONT} uv run --quiet --python 3.12 --with pillow python -I video/term_clip.py "$@"; }
r echo  1600 760 'hello from rust' 'second line' 'Permission denied'
TERM_FONT=32 r c      900 560 'errno 3' 'is gone' 'errno 2'
TERM_FONT=32 r rust   900 560 'errno 5' 'still running' 'read: ok'
r stack 1300 360 'errno 3' 'is gone'
r pi4   1680 460 'RaspberryPi4B' 'test result: ok' 'errno 5' 'server (alive|dead)'
r proof 1680 400 'test result: ok' 'overall: PASS' '0 problems'
