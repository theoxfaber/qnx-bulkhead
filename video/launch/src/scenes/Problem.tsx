// Problem: many clients share one QNX service; when its device code crashes, all of them lose it.
// Curve geometry borrowed from shotcraft's bezier-source-converge-merge card, retold as a failure.
import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { Backdrop, EASE, FONT, mix, ramp } from '../shots/_fixtures/Polish';
import { GREEN, KeyLine, RED, wordAt } from './common';

const CLIENTS = ['dashboard', 'camera', 'logger', 'diagnostics'];
const XS = 620, XC = 1400, YC = 500;
const ys = [260, 420, 580, 740];
const path = (y: number) => `M ${XS} ${y} C ${XS + 380} ${y} ${XC - 380} ${YC} ${XC - 150} ${YC}`;
const pt = (y: number, u: number) => {
  const x0 = XS, x1 = XS + 380, x2 = XC - 380, x3 = XC - 150, v = 1 - u;
  return { x: v ** 3 * x0 + 3 * v * v * u * x1 + 3 * v * u * u * x2 + u ** 3 * x3, y: v ** 3 * y + 3 * v * v * u * y + 3 * v * u * u * YC + u ** 3 * YC };
};

export const Problem: React.FC = () => {
  const f = useCurrentFrame();
  const CRASH = wordAt('problem', 'crashes') + 6;
  const LOSE = wordAt('problem', 'every');
  const dead = ramp(f, CRASH, 8, EASE.out);
  const shake = f >= CRASH && f < CRASH + 12 ? Math.sin(f * 2.7) * 14 * (1 - (f - CRASH) / 12) : 0;
  return (
    <AbsoluteFill style={{ fontFamily: FONT.sans }}>
      <Backdrop tone="dark" light={{ x: 0.6, y: 0.3 }} vignette={0.3} />
      <svg width={1920} height={1080} style={{ position: 'absolute', inset: 0 }}>
        {ys.map((y, i) => {
          const draw = ramp(f, 8 + i * 5, 26, EASE.out);
          const cut = ramp(f, LOSE + i * 4, 10, EASE.out);
          return (
            <path key={i} d={path(y)} fill="none" stroke={dead > 0.5 ? RED : '#8fa3c4'} strokeWidth={4}
              strokeDasharray="1400" strokeDashoffset={(1400 * (1 - draw) + 700 * cut).toFixed(1)}
              opacity={(0.85 - 0.5 * cut).toFixed(3)} strokeLinecap="round" />
          );
        })}
        {/* request packets flow until the crash */}
        {f < CRASH && ys.map((y, i) => [0, 0.5].map((ph) => {
          const u = ((f - 30) / 40 + ph + i * 0.17) % 1;
          if (f < 34) return null;
          const p = pt(y, u);
          return <circle key={`${i}${ph}`} cx={p.x} cy={p.y} r={9} fill={GREEN} opacity={0.9} />;
        }))}
      </svg>
      {CLIENTS.map((c, i) => {
        const inn = ramp(f, 2 + i * 4, 14, EASE.overshoot);
        const lost = ramp(f, LOSE + i * 4, 8, EASE.out);
        return (
          <div key={c} style={{
            position: 'absolute', left: XS - 380, top: ys[i] - 48, width: 360, height: 96, borderRadius: 20,
            background: '#161a22', border: `2px solid ${lost > 0.5 ? RED : 'rgba(255,255,255,0.12)'}`,
            display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '0 28px', boxSizing: 'border-box',
            opacity: inn, transform: `scale(${mix(0.85, 1, inn).toFixed(3)})`,
          }}>
            <span style={{ fontFamily: FONT.mono, fontSize: 38, color: '#e6ebf5' }}>{c}</span>
            <span style={{ width: 18, height: 18, borderRadius: 9, background: lost > 0.5 ? RED : GREEN }} />
          </div>
        );
      })}
      <div style={{
        position: 'absolute', left: XC - 150, top: YC - 130, width: 440, height: 260, borderRadius: 28,
        background: dead > 0.5 ? '#2a1214' : '#14231c', border: `3px solid ${dead > 0.5 ? RED : GREEN}`,
        display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', gap: 14,
        transform: `translateX(${shake.toFixed(1)}px)`, opacity: ramp(f, 14, 14, EASE.out),
        boxShadow: `0 0 80px ${dead > 0.5 ? 'rgba(255,107,107,0.35)' : 'rgba(94,210,150,0.25)'}`,
      }}>
        <div style={{ fontSize: 30, fontWeight: 700, letterSpacing: '0.14em', color: '#aab3c5' }}>ONE QNX SERVICE</div>
        <div style={{ fontFamily: FONT.mono, fontSize: 46, color: '#f4f6fb' }}>/dev/sensor</div>
        <div style={{ fontSize: 36, fontWeight: 800, color: dead > 0.5 ? RED : GREEN }}>{dead > 0.5 ? '✕ crashed' : '● serving'}</div>
      </div>
      <KeyLine text="One crash. Every client loses the service." at={LOSE} top={900} />
    </AbsoluteFill>
  );
};
