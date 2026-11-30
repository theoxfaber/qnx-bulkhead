#!/bin/sh
# Rebuild the launch video from the repo: clips -> music -> voiceover -> word timings -> render -> loudness.
# Needs: node/npm, uv, ffmpeg, and the Kokoro model files (kokoro-v1.0.onnx, voices-v1.0.bin) in $KOKORO_DIR.
set -eu
cd "$(dirname "$0")"
: "${KOKORO_DIR:?set KOKORO_DIR to the folder holding kokoro-v1.0.onnx and voices-v1.0.bin}"
(cd ../.. && video/render-clips.sh \
  && CLIP_SCALE=2 CLIP_SUFFIX=@2x TERM_FONT=64 uv run --quiet --python 3.12 --with pillow python -I video/term_clip.py rust 1800 1120 'errno 5' 'still running' 'read: ok')
mkdir -p public/clips src/clips
for c in c rust rust@2x echo stack pi4 proof; do
  cp "../assets/clips/$c.mp4" public/clips/
  cp "../assets/clips/$c.events.json" src/clips/
done
uv run --quiet --python 3.12 --with numpy --with soundfile python -I music.py
uv run --quiet --python 3.12 --with kokoro-onnx --with soundfile python -I vo.py "$KOKORO_DIR"
uv run --quiet --python 3.12 --with faster-whisper --with soundfile --with scipy python -I vo_words.py
[ -d node_modules ] || npm install --ignore-scripts
npx remotion render src/index.ts Launch out/launch.mp4 --codec=h264 --crf=16 --audio-bitrate=320k --timeout=120000 --concurrency=4
J=$(ffmpeg -hide_banner -i out/launch.mp4 -af loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json -f null - 2>&1 | sed -n '/^{/,/^}/p')
M=$(echo "$J" | python3 -I -c "import json,sys; d=json.load(sys.stdin); print(f\"measured_I={d['input_i']}:measured_TP={d['input_tp']}:measured_LRA={d['input_lra']}:measured_thresh={d['input_thresh']}:offset={d['target_offset']}\")")
ffmpeg -v error -y -i out/launch.mp4 -c:v copy -af "loudnorm=I=-14:TP=-1.5:LRA=11:${M},aresample=48000" -c:a aac -b:a 320k -movflags +faststart out/qnx-bulkhead-launch.mp4
echo "wrote out/qnx-bulkhead-launch.mp4"
