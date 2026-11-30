// Real terminal footage: our recorded sessions rendered by video/term_clip.py
// (public/clips/*.mp4). `from` is the clip time in seconds where this use starts;
// cut points come from src/clips/<clip>.events.json, never hand-typed text.
import React from 'react';
import { OffthreadVideo, staticFile, useVideoConfig } from 'remotion';
import events from './clips/index';

export const clipEvent = (clip: string, prefix: string, kind: 'out' | 'cmd' = 'out'): number => {
  const ev = (events as Record<string, { events: [number, string, string][] }>)[clip];
  const hit = ev.events.find(([, k, x]) => k === kind && x.startsWith(prefix));
  if (!hit) throw new Error(`no event ${clip}:${prefix}`);
  return hit[0];
};

export const Footage: React.FC<{
  clip: string; from: number; x: number; y: number; scale?: number; w: number; h: number;
  radius?: number; shadow?: boolean; style?: React.CSSProperties;
}> = ({ clip, from, x, y, scale = 1, w, h, radius = 18, shadow = true, style }) => {
  const { fps } = useVideoConfig();
  return (
    <div style={{
      position: 'absolute', left: x, top: y, width: w * scale, height: h * scale, borderRadius: radius,
      overflow: 'hidden',
      boxShadow: shadow ? '0 40px 90px rgba(0,0,0,0.55), 0 0 0 1px rgba(255,255,255,0.06)' : undefined,
      ...style,
    }}>
      <OffthreadVideo src={staticFile(`clips/${clip}.mp4`)} startFrom={Math.round(from * fps)} muted
        style={{ width: w * scale, height: h * scale }} />
    </div>
  );
};
