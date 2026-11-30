import React from 'react';
import { Composition } from 'remotion';
import { TrailerBumper, TRAILER_BUMPER_DURATION } from './shots/rhythm/trailer-grammar-moves/TrailerBumper';
import { BraceExpand, BRACE_EXPAND_DURATION } from './shots/typography/brace-expand/BraceExpand';
import { BezierSourceConvergeMerge, BEZIER_SOURCE_CONVERGE_MERGE_DURATION } from './shots/ui-entrance/bezier-source-converge-merge/BezierSourceConvergeMerge';
import { Terminal3D } from './shots/camera/terminal-3d/Terminal3D';
import { CardFlipReveal, CARD_FLIP_REVEAL_DURATION } from './shots/transition/card-flip-reveal/CardFlipReveal';
import { ScanBracketSweep, SCAN_BRACKET_SWEEP_DURATION } from './shots/effects/scan-bracket-sweep/ScanBracketSweep';
import { LogoShrinkWordmarkLockup, LOGO_SHRINK_WORDMARK_LOCKUP_DURATION } from './shots/outro/logo-shrink-wordmark-lockup/LogoShrinkWordmarkLockup';

const C = (id: string, c: React.FC, d: number) => (
  <Composition id={id} component={c} durationInFrames={d} fps={30} width={1920} height={1080} />
);
export const Smoke: React.FC = () => (
  <>
    {C('S-Trailer', TrailerBumper, TRAILER_BUMPER_DURATION)}
    {C('S-Brace', BraceExpand, BRACE_EXPAND_DURATION)}
    {C('S-Bezier', BezierSourceConvergeMerge, BEZIER_SOURCE_CONVERGE_MERGE_DURATION)}
    {C('S-Terminal3D', Terminal3D, 377)}
    {C('S-CardFlip', CardFlipReveal, CARD_FLIP_REVEAL_DURATION)}
    {C('S-Scan', ScanBracketSweep, SCAN_BRACKET_SWEEP_DURATION)}
    {C('S-Lockup', LogoShrinkWordmarkLockup, LOGO_SHRINK_WORDMARK_LOCKUP_DURATION)}
  </>
);
