import React from 'react';
import { AbsoluteFill, Audio, Sequence, interpolate, staticFile } from 'remotion';
import tl from './timeline.json';
import vo from './vo.json';
import { TrailerBumper } from './shots/rhythm/trailer-grammar-moves/TrailerBumper';
import { BraceExpand } from './shots/typography/brace-expand/BraceExpand';
import { Terminal3D } from './shots/camera/terminal-3d/Terminal3D';
import { CardFlipReveal, setFlips } from './shots/transition/card-flip-reveal/CardFlipReveal';
import { ScanBracketSweep } from './shots/effects/scan-bracket-sweep/ScanBracketSweep';
import { LogoShrinkWordmarkLockup } from './shots/outro/logo-shrink-wordmark-lockup/LogoShrinkWordmarkLockup';
import { Problem } from './scenes/Problem';
import { Compare } from './scenes/Compare';
import { Limits } from './scenes/Limits';
import { Pi4 } from './scenes/Pi4';
import { VO_LEAD, wordAt } from './scenes/common';

const FPS = 30;
const BEAT_F = (60 / tl.bpm) * FPS;
const SCENES: Record<string, React.FC> = {
  coldopen: TrailerBumper, title: BraceExpand, problem: Problem, compare: Compare, built: Terminal3D,
  study: CardFlipReveal, limits: Limits, pi4: Pi4, proof: ScanBracketSweep, outro: LogoShrinkWordmarkLockup,
};
let acc = 0;
export const PLAN = tl.scenes.map((s) => {
  const from = Math.round(acc * BEAT_F);
  acc += s.beats;
  return { id: s.id, from, dur: Math.round(acc * BEAT_F) - from };
});
export const LAUNCH_DURATION = PLAN[PLAN.length - 1].from + PLAN[PLAN.length - 1].dur + Math.round(2 * BEAT_F);
const at = (id: string) => PLAN.find((p) => p.id === id)!.from;
const VO_LEADS: Record<string, number> = { title: 18 };
const voStart = (id: string) => at(id) + (VO_LEADS[id] ?? VO_LEAD);

// card flips land (PRE 4 + FLIP 16 frames) on the spoken counts
setFlips([wordAt('study', 'one') - 20, wordAt('study', 'four') - 20, wordAt('study', 'none') - 20]);

// SFX: [file, scene, scene-local frame of the visual event, volume]; files' measured peaks are subtracted
const PEAK: Record<string, number> = { 'fs-683101': 7, 'fs-449996': 6, 'fs-804681': 25, 'fs-84322': 15, 'fs-844398': 20, 'fs-840321': 0, 'fs-423648': 2, 'fs-685256': 82 };
const SFX: [string, string, number, number][] = [
  ['fs-683101', 'coldopen', 9, 0.5], ['fs-683101', 'coldopen', 18, 0.5], ['fs-804681', 'coldopen', 33, 0.55],
  ['fs-449996', 'title', 14, 0.55],
  ['fs-804681', 'problem', wordAt('problem', 'crashes') + 6, 0.6],
  ['fs-840321', 'compare', wordAt('compare', 'gone') + 4, 0.7], ['fs-840321', 'compare', wordAt('compare', 'fails'), 0.6], ['fs-840321', 'compare', wordAt('compare', 'serving'), 0.7],
  ['fs-683101', 'built', 78, 0.4], ['fs-683101', 'built', 236, 0.4],
  ['fs-423648', 'built', 12, 0.18], ['fs-423648', 'built', 114, 0.18], ['fs-423648', 'built', 272, 0.18],
  ['fs-84322', 'study', wordAt('study', 'one') - 16, 0.7], ['fs-84322', 'study', wordAt('study', 'four') - 16, 0.7], ['fs-84322', 'study', wordAt('study', 'none') - 16, 0.7],
  ['fs-840321', 'limits', wordAt('limits', 'stack'), 0.5], ['fs-840321', 'limits', wordAt('limits', 'infinite'), 0.5], ['fs-840321', 'limits', wordAt('limits', 'unsafe'), 0.5], ['fs-840321', 'limits', wordAt('limits', 'memory'), 0.5],
  ['fs-449996', 'pi4', 0, 0.45],
  ['fs-844398', 'proof', 150, 0.4],
  ['fs-844398', 'outro', 60, 0.35],
];

const VO_IDS = Object.keys(vo) as (keyof typeof vo)[];
const voSpans = VO_IDS.map((id) => [voStart(id), voStart(id) + Math.round(vo[id].seconds * FPS)]);
const musicVol = (f: number) => {
  const speaking = voSpans.some(([a, b]) => f >= a - 6 && f <= b + 6);
  const near = Math.min(...voSpans.map(([a, b]) => (f < a ? a - f : f > b ? f - b : 0)));
  const duck = speaking ? 1 : interpolate(near, [6, 18], [1, 0], { extrapolateRight: 'clamp' });
  return interpolate(duck, [0, 1], [0.55, 0.2]);
};

export const Launch: React.FC = () => (
  <AbsoluteFill style={{ background: '#000' }}>
    {PLAN.map(({ id, from, dur }) => {
      const C = SCENES[id];
      return (
        <Sequence key={id} from={from} durationInFrames={id === 'outro' ? dur + Math.round(2 * BEAT_F) : dur} name={id}>
          <C />
        </Sequence>
      );
    })}
    <Audio src={staticFile('audio/music.wav')} volume={musicVol} />
    {VO_IDS.map((id) => (
      <Sequence key={`vo-${id}`} from={voStart(id)} name={`vo ${id}`}>
        <Audio src={staticFile(`audio/vo/${id}.wav`)} volume={1} />
      </Sequence>
    ))}
    {SFX.map(([file, scene, f, v], i) => (
      <Sequence key={`sfx${i}`} from={Math.max(0, at(scene) + f - PEAK[file])} name={`sfx ${file}`}>
        <Audio src={staticFile(`audio/sfx/${file}.mp3`)} volume={v} />
      </Sequence>
    ))}
  </AbsoluteFill>
);
