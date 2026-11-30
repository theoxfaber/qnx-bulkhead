// Compare: the same injected panic, real recordings side by side (C left, Rust right).
import React from 'react';
import { AbsoluteFill, Freeze, Sequence, useCurrentFrame } from 'remotion';
import { Backdrop, EASE, FONT, ramp } from '../shots/_fixtures/Polish';
import { Footage, clipEvent } from '../Footage';
import { Chip, GREEN, RED, wordAt } from './common';

const S = 0.98, W = 900, H = 560, GAP = 40;
const X0 = (1920 - 2 * W * S - GAP) / 2, Y = 250;

export const Compare: React.FC = () => {
  const f = useCurrentFrame();
  const GONE = wordAt('compare', 'gone');
  const FAILS = wordAt('compare', 'fails');
  const SERVING = wordAt('compare', 'serving');
  // place the recorded lines on the spoken words
  const cFrom = clipEvent('c', 'c_fault: server is gone') - (GONE + 4) / 30;
  const rDelay = Math.max(0, Math.round(SERVING + 4 - clipEvent('rust', 'fault_device: still running') * 30));
  const head = (t: string, c: string, x: number) => (
    <div style={{ position: 'absolute', left: x, top: Y - 92, fontFamily: FONT.sans, fontSize: 56, fontWeight: 800, color: c, opacity: ramp(f, 0, 10, EASE.out) }}>{t}</div>
  );
  return (
    <AbsoluteFill>
      <Backdrop tone="dark" light={{ x: 0.5, y: 0.2 }} vignette={0.3} />
      {head('C', '#f4f6fb', X0)}
      {head('Rust', '#f4f6fb', X0 + W * S + GAP)}
      <div style={{ position: 'absolute', left: X0 + 120, top: Y - 78, fontFamily: FONT.mono, fontSize: 32, color: '#8d97ab' }}>c_fault.c</div>
      <div style={{ position: 'absolute', left: X0 + W * S + GAP + 200, top: Y - 78, fontFamily: FONT.mono, fontSize: 32, color: '#8d97ab' }}>fault_device · qnx-bulkhead</div>
      <Footage clip="c" from={Math.max(0, cFrom)} x={X0} y={Y} scale={S} w={W} h={H}
        style={{ outline: f >= GONE ? `4px solid ${RED}` : undefined }} />
      {f < rDelay && (
        <Freeze frame={0}>
          <Footage clip="rust" from={0} x={X0 + W * S + GAP} y={Y} scale={S} w={W} h={H} />
        </Freeze>
      )}
      <Sequence from={rDelay} layout="none">
        <Footage clip="rust" from={0} x={X0 + W * S + GAP} y={Y} scale={S} w={W} h={H}
          style={{ outline: f >= SERVING ? `4px solid ${GREEN}` : undefined }} />
      </Sequence>
      <Chip text="SERVER LOST" at={GONE + 4} color={RED} x={X0 + (W * S) / 2} y={Y + H * S + 90} size={48} />
      {f < SERVING && <Chip text="THAT REQUEST: EIO" at={FAILS} color="#f2c14e" x={X0 + W * S + GAP + (W * S) / 2} y={Y + H * S + 90} size={40} />}
      {f >= SERVING && <Chip text="STILL SERVING" at={SERVING} color={GREEN} x={X0 + W * S + GAP + (W * S) / 2} y={Y + H * S + 90} size={48} />}
    </AbsoluteFill>
  );
};
