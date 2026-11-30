// Pi 4 board model: real recording of pi4/boot-and-run.sh (QEMU raspi4b, QNX Pi 4 BSP).
import React from 'react';
import { AbsoluteFill, useCurrentFrame } from 'remotion';
import { Backdrop, EASE, FONT, ramp } from '../shots/_fixtures/Polish';
import { Footage, clipEvent } from '../Footage';
import { KeyLine, wordAt } from './common';

export const Pi4: React.FC = () => {
  const f = useCurrentFrame();
  const from = Math.max(0, clipEvent('pi4', 'QNX localhost') - (wordAt('pi4', 'pass') - 4) / 30);
  const p = ramp(f, 0, 14, EASE.out);
  return (
    <AbsoluteFill style={{ fontFamily: FONT.sans }}>
      <Backdrop tone="dark" light={{ x: 0.5, y: 0.25 }} vignette={0.3} />
      <div style={{ position: 'absolute', left: 0, right: 0, top: 120, textAlign: 'center', fontSize: 34, fontWeight: 700, letterSpacing: '0.14em', color: '#8d97ab', opacity: p }}>
        QEMU RASPI4B BOARD MODEL · QNX OS 8.0 · PI 4 BSP
      </div>
      <Footage clip="pi4" from={from} x={(1920 - 1680 * 1.05) / 2} y={220} scale={1.05} w={1680} h={460}
        style={{ opacity: p, transform: `translateY(${((1 - p) * 20).toFixed(1)}px)` }} />
      <KeyLine text="Same tests pass on the Raspberry Pi 4 board model" at={wordAt('pi4', 'pass')} top={800} size={60} />
    </AbsoluteFill>
  );
};
