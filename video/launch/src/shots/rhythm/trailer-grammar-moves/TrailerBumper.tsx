// Modified for qnx-bulkhead from video-shotcraft (github.com/Vincentwei1021/video-shotcraft, commit 28c4648, Apache-2.0; see src/shots/README.md)
// trailer-bumper｜前置速剪预告
// 结构即全部：三连 9f 速剪（A 整页 / B 整页 / A 中列 Top pages 卡 2.2x 怼脸特写）→ 6f 纯黑喘息
// → 正式开场大标题淡入+微升 16f 定格。每个速剪镜头内部带 1→1.04 轻推近。
// 收尾真静止：标题字距 30f 收拢完（63f）后所有动画结束，静止 77f（>40f）。
// 质感：三镜构图拉开（全景 / 换页全景 / 特写），特写放大走 CSS zoom 按目标尺寸栅格化（Q2）；
// 三镜统一镜头暗角 + 颗粒，像同一台摄影机拍的；黑场是真正的纯黑空帧（静默一拍）；
// 开场字卡是成品级标题：柔光底 + 眉题 + 主标题（video-shotcraft 全小写字标）+ 副题（品牌 tagline），主标题在淡入微升的同时字距从
// 0.05em 缓收到 −0.012em（预告片标题的"呼吸"），副题晚 6f 跟进，63f 后整帧冻结。
import React from 'react';
import { AbsoluteFill, Freeze, useCurrentFrame, interpolate, Easing } from 'remotion';
import { G } from '../../_fixtures/Fixtures';
import { Footage, clipEvent } from '../../../Footage';
import { Backdrop, EASE, FONT, Grain, Vignette, mix, ramp, tracking } from '../../_fixtures/Polish';
import { BRAND } from '../../_fixtures/Brand';

export const TRAILER_BUMPER_DURATION = 140; // 速剪 27f + 黑场 6f + 标题入场 30f + 静止 77f

// 时间轴（帧）
const CUT_1 = 0; // 镜头1：variant A 整页
const CUT_2 = 9; // 镜头2：variant B 整页
const CUT_3 = 18; // 镜头3：variant A 中列卡片 2.2x 怼脸特写
const BLACK = 27; // 纯黑静默
const TITLE = 33; // 正式开场
const TITLE_IN = 16; // 标题淡入+微升时长
const SETTLED = TITLE + 30; // 字距收拢完成 = 全片最后一个动画帧

// 速剪镜头内部轻推近：镜头内 local 0→9f，scale 1→1.04（匀速：9f 内的恒速蠕动，跨切点读作同一口气）
const push = (frame: number, start: number) =>
  interpolate(frame, [start, start + 9], [1, 1.04], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });

// 镜头 3 对焦点：中列上卡 Top pages（/changelog 等行）中心 → 推到屏幕中心
const FOCUS_X = 1071;
const FOCUS_Y = 335;
const CLOSE = 2.2;

// qnx-bulkhead: the three cuts are real recorded footage (C dies / Rust keeps serving / close-up)
const C_AT = clipEvent('c', 'c_fault: server is gone') + 0.15;
const R_AT = clipEvent('rust', 'fault_device: still running') + 0.15;
const R2_AT = clipEvent('rust@2x', 'read: ok') + 0.1;
const Shot: React.FC<{ children: React.ReactNode; s: number }> = ({ children, s }) => (
  <AbsoluteFill style={{ background: '#07090d', overflow: 'hidden' }}>
    <AbsoluteFill style={{ transform: `scale(${s})`, transformOrigin: '50% 50%' }}>{children}</AbsoluteFill>
    <Vignette strength={0.18} inner={0.5} color="#1a1c24" />
    <Grain opacity={0.05} />
  </AbsoluteFill>
);

export const TrailerBumper: React.FC = () => {
  const frame = useCurrentFrame();

  // —— 段落 1–3：三连速剪 ——
  if (frame < BLACK) {
    if (frame < CUT_2) {
      // 镜头1：A 整页 + 轻推近
      return (
        <Shot s={push(frame, CUT_1)}>
          <Footage clip="c" from={C_AT} x={285} y={120} scale={1.5} w={900} h={560} />
        </Shot>
      );
    }
    if (frame < CUT_3) {
      // 镜头2：B 整页 + 轻推近
      return (
        <Shot s={push(frame, CUT_2)}>
          <Footage clip="rust" from={R_AT} x={285} y={120} scale={1.5} w={900} h={560} />
        </Shot>
      );
    }
    // 镜头3：close-up on the Rust client's successful second read (2x-resolution render, no upscaling)
    return (
      <Shot s={push(frame, CUT_3)}>
        <Footage clip="rust@2x" from={R2_AT} x={960 - 330} y={540 - 920} w={1800} h={1120} radius={28} />
      </Shot>
    );
  }

  // —— 段落 4：纯黑静默 6f，必须纯黑无物 ——
  if (frame < TITLE) {
    return <AbsoluteFill style={{ background: '#000000' }} />;
  }

  // —— 段落 5：正式开场——标题字卡淡入+微升 16f，字距 30f 缓收后定格 ——
  const opacity = interpolate(frame, [TITLE, TITLE + TITLE_IN], [0, 1], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.out(Easing.quad),
  });
  const rise = interpolate(frame, [TITLE, TITLE + TITLE_IN], [44, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
    easing: Easing.out(Easing.cubic),
  });
  const track = mix(0.05, -0.012, ramp(frame, TITLE, SETTLED - TITLE, EASE.out));
  const eyebrow = ramp(frame, TITLE + 2, 16, EASE.out);
  const sub = ramp(frame, TITLE + 6, 18, EASE.out);
  // 开场底从黑场里"亮起"：背景 12f 由黑淡到柔光底（黑场之后不硬跳到大白）
  const lightUp = ramp(frame, TITLE, 12, EASE.out);

  return (
    <AbsoluteFill style={{ background: '#000000', overflow: 'hidden', fontFamily: FONT.sans }}>
      <Freeze frame={SETTLED} active={frame >= SETTLED}>
        <AbsoluteFill style={{ opacity: lightUp }}>
          <Backdrop tone="dark" light={{ x: 0.5, y: 0.36 }} vignette={0.3} />
        </AbsoluteFill>
      </Freeze>
      <AbsoluteFill style={{ alignItems: 'center', justifyContent: 'center' }}>
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            transform: `translateY(${rise}px)`,
          }}
        >
          <div
            style={{
              opacity: eyebrow,
              fontSize: 34,
              fontWeight: 600,
              letterSpacing: '0.18em',
              color: BRAND.amber,
              marginBottom: 30,
            }}
          >
            SAME BUG · C VS RUST
          </div>
          <div
            style={{
              opacity,
              fontFamily: BRAND.font,
              fontWeight: 800,
              fontSize: 132,
              lineHeight: 1,
              color: '#f4f6fb',
              letterSpacing: `${track.toFixed(4)}em`,
              textAlign: 'center',
              whiteSpace: 'nowrap',
            }}
          >
            One bug. Two outcomes.
          </div>
          <div
            style={{
              opacity: sub,
              marginTop: 38,
              fontSize: 40,
              fontWeight: 500,
              color: '#aab3c5',
              letterSpacing: tracking(40),
            }}
          >
            Measured on QNX OS 8.0
          </div>
        </div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};
