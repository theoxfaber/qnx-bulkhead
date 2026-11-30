import React from 'react';
import { useCurrentFrame } from 'remotion';
import { EASE, FONT, ramp } from '../shots/_fixtures/Polish';
import words from '../vo_words.json';

export const VO_LEAD = 6; // frames between scene start and its VO line
// frame (scene-local) where the n-th occurrence of `word` starts in VO line `id`
export const wordAt = (id: string, word: string, n = 0): number => {
  const ws = (words as Record<string, { w: string; t: number }[]>)[id];
  const hits = ws.filter((x) => x.w.toLowerCase().replace(/[^a-z0-9]/g, '').startsWith(word.toLowerCase()));
  if (!hits[n]) throw new Error(`vo ${id}: no word ${word}`);
  return VO_LEAD + Math.round(hits[n].t * 30);
};

export const GREEN = '#5ED296';
export const RED = '#ff6b6b';
export const AMBER = '#f2c14e';

// Large on-screen key line (Q11: >= 56px)
export const KeyLine: React.FC<{ text: string; at: number; top?: number; size?: number; color?: string }> = ({ text, at, top = 840, size = 64, color = '#f4f6fb' }) => {
  const f = useCurrentFrame();
  const p = ramp(f, at, 12, EASE.out);
  return (
    <div style={{
      position: 'absolute', left: 0, right: 0, top, textAlign: 'center', fontFamily: FONT.sans, fontWeight: 750,
      fontSize: size, letterSpacing: '-0.02em', color, opacity: p, transform: `translateY(${((1 - p) * 18).toFixed(1)}px)`,
      textShadow: '0 4px 30px rgba(0,0,0,0.6)',
    }}>{text}</div>
  );
};

export const Chip: React.FC<{ text: string; at: number; color: string; x: number; y: number; size?: number }> = ({ text, at, color, x, y, size = 40 }) => {
  const f = useCurrentFrame();
  const p = ramp(f, at, 10, EASE.overshoot);
  if (f < at) return null;
  return (
    <div style={{
      position: 'absolute', left: x, top: y, transform: `translate(-50%, -50%) scale(${(0.8 + 0.2 * p).toFixed(3)})`, opacity: Math.min(1, p * 2),
      padding: '14px 28px', borderRadius: 14, background: color, color: '#0b0d12', fontFamily: FONT.sans, fontWeight: 800,
      fontSize: size, letterSpacing: '0.04em', whiteSpace: 'nowrap', boxShadow: `0 0 40px ${color}55`,
    }}>{text}</div>
  );
};
