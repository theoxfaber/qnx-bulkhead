"""Render one recorded terminal session (video/casts/<id>.json) to an MP4 clip.

The clip is "footage" for the Tesseract edit in video/edit/. Text is exactly
the recorded command and output (ANSI codes and \\r removed). Timing follows the
recording; idle gaps over MAX_GAP s are shortened, commands are shown typed,
and the final frame is held so the edit can choose its out point.

Usage: uv run --python 3.12 --with pillow python -I video/term_clip.py <id> <width> <height> [highlight-regex ...]
Output: video/assets/clips/<id>.mp4
"""
import json, os, re, subprocess, sys, tempfile

from PIL import Image, ImageDraw, ImageFont

sid, W, H = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
HL_PATS = [re.compile(p) for p in sys.argv[4:]]
FONTS = "video/assets/fonts"
rec = json.load(open(f"video/casts/{sid}.json"))
ANSI = re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]")

BG, BAR, FG, DIM = (13, 17, 23), (30, 36, 46), (220, 226, 234), (125, 135, 150)
PROMPT_QNX, PROMPT_MAC, HL, HL_BG = (94, 210, 150), (120, 170, 255), (255, 206, 84), (58, 46, 14)
SCALE = int(os.environ.get("CLIP_SCALE", "1"))  # 2 = double-resolution render for close-ups
PAD, BAR_H = 36 * SCALE, 56 * SCALE
MAX_GAP, TYPE_CPS, MAX_TYPE, END_HOLD = 0.6, 32, 1.6, 8.0

steps = []
for st in rec["steps"]:
    prompt = "qnx# " if st["on"] == "qnx" else "mac$ "
    out = ANSI.sub("", "".join(c[1] for c in st["output"])).replace("\r", "")
    steps.append((prompt, st["cmd"], st["output"]))
longest = max([len(p + c) for p, c, _ in steps] +
              [len(l) for _, _, o in steps for l in ANSI.sub("", "".join(c[1] for c in o)).replace("\r", "").split("\n")])
size = int(os.environ.get("TERM_FONT", "34"))
while size > 20 and "TERM_FONT" not in os.environ:
    mono = ImageFont.truetype(f"{FONTS}/JetBrainsMono-Regular.ttf", size)
    if mono.getlength("M" * longest) <= W - 2 * PAD:
        break
    size -= 1
MONO = ImageFont.truetype(f"{FONTS}/JetBrainsMono-Regular.ttf", size)
MONO_B = ImageFont.truetype(f"{FONTS}/JetBrainsMono-Bold.ttf", size)
TITLE = ImageFont.truetype(f"{FONTS}/Inter-Bold.ttf", 22 * SCALE)
LINE_H = int(size * 1.55)
ROWS = (H - BAR_H - 2 * PAD) // LINE_H
where = ("root@qnx  -  QNX OS 8.0 aarch64le (QEMU)" if any(s[0] == "qnx# " for s in steps)
         else "MacBook Air M2  -  zsh")


def frame(rows, cursor=False):
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, W, BAR_H], fill=BAR)
    for i, c in enumerate([(255, 95, 86), (255, 189, 46), (39, 201, 63)]):
        k = SCALE
        d.ellipse([(22 + i * 30) * k, BAR_H / 2 - 8 * k, (38 + i * 30) * k, BAR_H / 2 + 8 * k], fill=c)
    tw = d.textlength(where, font=TITLE)
    d.text(((W - tw) / 2, BAR_H / 2 - 14 * SCALE), where, font=TITLE, fill=DIM)
    y = BAR_H + PAD
    vis = rows[-ROWS:]
    for k, (kind, text) in enumerate(vis):
        if kind == "cmd":
            p, c = text[:5], text[5:]
            d.text((PAD, y), p, font=MONO_B, fill=PROMPT_QNX if p == "qnx# " else PROMPT_MAC)
            d.text((PAD + MONO.getlength(p), y), c, font=MONO_B, fill=FG)
            if cursor and k == len(vis) - 1:
                x = PAD + MONO.getlength(text)
                d.rectangle([x + 2, y + 4, x + size * 0.6, y + LINE_H - 10], fill=FG)
        elif any(pt.search(text) for pt in HL_PATS):
            d.rounded_rectangle([PAD - 10, y - 5, PAD + MONO.getlength(text) + 10, y + LINE_H - 9], 6, fill=HL_BG)
            d.text((PAD, y), text, font=MONO_B, fill=HL)
        else:
            d.text((PAD, y), text, font=MONO, fill=FG)
        y += LINE_H
    return img


tmp = tempfile.mkdtemp()
frames = []
events = []  # (clip time in s, kind, text): when each command/output line first appears


def now():
    return sum(d for _, d in frames)


def emit(img, dur):
    if dur > 0:
        p = os.path.join(tmp, f"{len(frames):05d}.png")
        img.save(p)
        frames.append((p, dur))


rows = []
emit(frame(rows), 0.4)
for prompt, cmd, output in steps:
    events.append((round(now(), 3), "cmd", cmd))
    t_type = min(MAX_TYPE, max(0.4, len(cmd) / TYPE_CPS))
    n = max(4, int(t_type * 15))
    for i in range(1, n + 1):
        emit(frame(rows + [("cmd", prompt + cmd[: round(len(cmd) * i / n)])], cursor=True), t_type / n)
    rows.append(("cmd", prompt + cmd))
    emit(frame(rows), 0.25)
    last, pending = 0.0, ""
    for t, data in output:
        emit(frame(rows), min(t - last, MAX_GAP))
        last = t
        pending += ANSI.sub("", data).replace("\r", "")
        *done, pending = pending.split("\n")
        for l in done:
            if l.strip():
                events.append((round(now(), 3), "out", l))
        rows += [("out", l) for l in done if l.strip()]
    if pending.strip():
        events.append((round(now(), 3), "out", pending))
        rows.append(("out", pending))
    emit(frame(rows), 0.5)
emit(frame(rows), END_HOLD)
emit(frame(rows), 0.04)

os.makedirs("video/assets/clips", exist_ok=True)
lst = os.path.join(tmp, "list.txt")
with open(lst, "w") as f:
    for p, d in frames:
        f.write(f"file '{p}'\nduration {d:.3f}\n")
    f.write(f"file '{frames[-1][0]}'\n")
out = f"video/assets/clips/{sid}{os.environ.get('CLIP_SUFFIX', '')}.mp4"
subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", lst,
                "-vf", "fps=30,format=yuv420p", "-c:v", "libx264", "-crf", "16", "-preset", "medium",
                "-movflags", "+faststart", out], check=True)
total = sum(d for _, d in frames)
with open(f"video/assets/clips/{sid}{os.environ.get('CLIP_SUFFIX', '')}.events.json", "w") as f:
    json.dump({"clip": out, "duration": round(total, 3), "events": events}, f, indent=1)
print(f"{out}: {W}x{H}, font {size}px, {total:.2f}s (incl. {END_HOLD:.0f}s end hold)")
