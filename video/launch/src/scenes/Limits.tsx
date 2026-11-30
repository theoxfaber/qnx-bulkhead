// Limits: what Rust does NOT contain (measured, compare/FAULTS.md) + the real stack-overflow recording.
import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { Backdrop, EASE, FONT, ramp } from '../shots/_fixtures/Polish';
import { Footage, clipEvent } from '../Footage';
import { KeyLine, RED, wordAt } from './common';

// Rust (fault_device) column of compare/FAULTS.md
const ROWS: [string, string, string, string][] = [
  ['stack', 'stack_overflow', 'server lost', RED],
  ['infinite', 'infinite_loop', 'hung', '#8a8f99'],
  ['unsafe', 'null_deref (unsafe)', 'server lost', RED],
  ['memory', 'oom', 'server lost', RED],
];

export const Limits: React.FC = () => {
  const f = useCurrentFrame();
  const PUB = wordAt('limits', 'publish');
  const from = Math.max(0, clipEvent('stack', 'write: errno 3') - (wordAt('limits', 'stack') + 30) / 30);
  return (
    <AbsoluteFill style={{ fontFamily: FONT.sans }}>
      <Backdrop tone="dark" light={{ x: 0.3, y: 0.2 }} vignette={0.35} />
      <div style={{ position: 'absolute', left: 120, top: 96, fontSize: 88, fontWeight: 800, letterSpacing: '-0.03em', color: '#f4f6fb', opacity: ramp(f, 2, 12, EASE.out) }}>
        Rust is not magic.
      </div>
      <div style={{ position: 'absolute', left: 124, top: 210, fontSize: 34, fontWeight: 600, letterSpacing: '0.12em', color: '#8d97ab', opacity: ramp(f, 8, 12, EASE.out) }}>
        STILL TAKES THE RUST SERVICE DOWN · MEASURED
      </div>
      {ROWS.map(([w, name, out, c], i) => {
        const at = wordAt('limits', w);
        const p = ramp(f, at, 10, EASE.snappy);
        return (
          <div key={name} style={{
            position: 'absolute', left: 120 + (i % 2) * 860, top: 290 + Math.floor(i / 2) * 100, width: 820, height: 84, borderRadius: 16, background: '#161a22',
            border: '1.5px solid rgba(255,255,255,0.08)', display: 'flex', alignItems: 'center', justifyContent: 'space-between',
            padding: '0 26px', boxSizing: 'border-box', opacity: p, transform: `translateX(${((1 - p) * -30).toFixed(1)}px)`,
          }}>
            <span style={{ fontFamily: FONT.mono, fontSize: 38, color: '#e6ebf5' }}>{name}</span>
            <span style={{ padding: '8px 16px', borderRadius: 10, background: c, color: '#0b0d12', fontWeight: 800, fontSize: 30 }}>{out}</span>
          </div>
        );
      })}
      <Footage clip="stack" from={from} x={(1920 - 1300) / 2} y={500} w={1300} h={360} />
      <div style={{ position: 'absolute', left: (1920 - 1300) / 2, top: 500 + 360 + 14, fontFamily: FONT.mono, fontSize: 28, color: '#8d97ab', opacity: ramp(f, 30, 12, EASE.out) }}>
        recorded on target · stack overflow in fault_device
      </div>
      <KeyLine text="We publish those too: compare/FAULTS.md" at={PUB} top={940} size={58} />
    </AbsoluteFill>
  );
};
