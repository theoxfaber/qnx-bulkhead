"""Render video/casts/*.json (real recordings) + title cards into the demo video.

Text shown is exactly the recorded command and output (ANSI codes and \\r
removed). Timing follows the recording, except that idle gaps longer than
MAX_GAP seconds are shortened (the header says so) and commands are shown
being typed. Captions come from video/scenes.py. No logos, no music; the
audio track is silent, for a voiceover to be added later.

Usage: uv run --python 3.12 --with pillow --with matplotlib python -I video/render.py
Output: video/out/qnx-bulkhead-demo.mp4
"""
import json, os, re, subprocess, sys, textwrap

import matplotlib
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scenes import SCENES  # noqa: E402

W, H = 1920, 1080
FONT_DIR = os.path.join(os.path.dirname(matplotlib.__file__), "mpl-data/fonts/ttf")
MONO = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSansMono.ttf"), 28)
MONO_B = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSansMono-Bold.ttf"), 28)
CAP = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSans-Bold.ttf"), 46)
HDR = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSans.ttf"), 24)
TITLE = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSans-Bold.ttf"), 84)
BODY = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSans.ttf"), 40)

BG, FG, DIM, HL, PROMPT = (16, 20, 24), (225, 228, 232), (130, 138, 148), (255, 214, 10), (110, 200, 140)
CAP_BG = (0, 0, 0)
TERM_X, TERM_Y, CAP_H = 60, 90, 190
CHAR_W = MONO.getbbox("M")[2]
LINE_H = 38
COLS = (W - 2 * TERM_X) // CHAR_W
ROWS = (H - TERM_Y - CAP_H - 20) // LINE_H
MAX_GAP = 0.8          # longest idle pause kept from a recording (s)
TYPE_CPS = 45          # typing speed for commands
MAX_TYPE = 2.2         # longest typing animation per command (s)
HOLD = 4.5             # hold after a scene's last output (s)
ANSI = re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]")

OUT = "video/out"
FRAMES = os.path.join(OUT, "frames")
os.makedirs(FRAMES, exist_ok=True)
for f in os.listdir(FRAMES):
    os.remove(os.path.join(FRAMES, f))

frames = []  # (path, duration)


def emit(img, duration):
    if duration <= 0:
        return
    path = os.path.join(FRAMES, f"{len(frames):05d}.png")
    img.save(path)
    frames.append((path, duration))


def header(d, scene):
    where = ("QEMU's Raspberry Pi 4 board model (-M raspi4b)" if scene["id"] == "pi4"
             else "QNX OS 8.0 aarch64le in QEMU (virt), MacBook Air M2")
    d.text((TERM_X, 30), f"{where}   |   real terminal recording, long waits shortened", font=HDR, fill=DIM)


def caption(d, text):
    d.rectangle([0, H - CAP_H, W, H], fill=CAP_BG)
    lines = textwrap.wrap(text, width=62)[:2]
    y = H - CAP_H + (CAP_H - len(lines) * 58) // 2
    for ln in lines:
        w = d.textlength(ln, font=CAP)
        d.text(((W - w) / 2, y), ln, font=CAP, fill=(255, 255, 255))
        y += 58


def cmd_rows(prompt, cmd):
    rows = wrap_line(prompt, cmd)
    return [("cmd", rows[0])] + [("cmd+", r) for r in rows[1:]]


def wrap_line(prefix, text):
    rows, s = [], prefix + text
    while len(s) > COLS:
        rows.append(s[:COLS])
        s = "  " + s[COLS:]
    rows.append(s)
    return rows


def draw_term(scene, rows):
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    header(d, scene)
    visible = rows[-ROWS:]
    pats = [re.compile(p) for p in scene.get("highlight", [])]
    y = TERM_Y
    for kind, text in visible:
        if kind == "cmd":
            d.text((TERM_X, y), text[:5], font=MONO_B, fill=PROMPT)
            d.text((TERM_X + 5 * CHAR_W, y), text[5:], font=MONO_B, fill=FG)
        elif kind == "cmd+":  # continuation of a wrapped command
            d.text((TERM_X, y), text, font=MONO_B, fill=FG)
        else:
            if any(p.search(text) for p in pats):
                d.rectangle([TERM_X - 10, y - 4, TERM_X + len(text) * CHAR_W + 10, y + LINE_H - 6], fill=(60, 52, 0))
                d.text((TERM_X, y), text, font=MONO_B, fill=HL)
            else:
                d.text((TERM_X, y), text, font=MONO, fill=FG)
        y += LINE_H
    caption(d, scene["caption"])
    return img


def card(scene):
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    size = 84
    font = TITLE
    while d.textlength(scene["title"], font=font) > W - 160 and size > 40:
        size -= 4
        font = ImageFont.truetype(os.path.join(FONT_DIR, "DejaVuSans-Bold.ttf"), size)
    w = d.textlength(scene["title"], font=font)
    d.text(((W - w) / 2, 250), scene["title"], font=font, fill=(255, 255, 255))
    y = 420
    for ln in scene["lines"]:
        w = d.textlength(ln, font=BODY)
        d.text(((W - w) / 2, y), ln, font=BODY, fill=FG)
        y += 64
    return img


timeline = []
for scene in SCENES:
    timeline.append((scene["id"], sum(dur for _, dur in frames)))
    if scene["kind"] == "card":
        emit(card(scene), scene["seconds"])
        if scene is SCENES[-1]:
            emit(card(scene), 0.04)  # tiny final frame: the concat list repeats the last entry
        continue
    rec = json.load(open(f"video/casts/{scene['id']}.json"))
    rows = []
    for step in rec["steps"]:
        prompt = "qnx# " if step["on"] == "qnx" else "mac$ "
        cmd = step["cmd"]
        # typing animation: a few partial frames
        t_type = min(MAX_TYPE, len(cmd) / TYPE_CPS)
        n = max(3, int(t_type * 8))
        for i in range(1, n + 1):
            part = cmd[: int(len(cmd) * i / n)]
            emit(draw_term(scene, rows + cmd_rows(prompt, part)), t_type / n)
        rows += cmd_rows(prompt, cmd)
        # output, as recorded
        last_t, pending = 0.0, ""
        for t, data in step["output"]:
            gap = min(t - last_t, MAX_GAP)
            emit(draw_term(scene, rows + [("out", r) for r in wrap_line("", pending)] if pending else rows), gap)
            last_t = t
            pending += ANSI.sub("", data).replace("\r", "")
            *done, pending = pending.split("\n")
            for ln in done:
                rows += [("out", r) for r in wrap_line("", ln)]
        if pending:
            rows += [("out", r) for r in wrap_line("", pending)]
        emit(draw_term(scene, rows), 0.35)
    emit(draw_term(scene, rows), HOLD)

total = sum(dur for _, dur in frames)
with open("video/timeline.txt", "w") as f:
    for i, (sid, start) in enumerate(timeline):
        end = timeline[i + 1][1] if i + 1 < len(timeline) else total
        f.write(f"{start:6.1f}s - {end:6.1f}s  ({end - start:4.1f}s)  {sid}\n")
with open(os.path.join(OUT, "frames.txt"), "w") as f:
    for path, dur in frames:
        f.write(f"file '{os.path.abspath(path)}'\nduration {dur:.3f}\n")
    f.write(f"file '{os.path.abspath(frames[-1][0])}'\n")
print(f"{len(frames)} frames, {total:.1f} s")
subprocess.run([
    "ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", os.path.join(OUT, "frames.txt"),
    "-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo",
    "-vf", "fps=30,format=yuv420p", "-c:v", "libx264", "-crf", "18", "-preset", "medium",
    "-c:a", "aac", "-b:a", "128k", "-shortest", "-movflags", "+faststart",
    os.path.join(OUT, "qnx-bulkhead-demo.mp4")], check=True)
print("wrote", os.path.join(OUT, "qnx-bulkhead-demo.mp4"))
