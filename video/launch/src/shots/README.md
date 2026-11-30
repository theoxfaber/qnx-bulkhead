# Shot components from video-shotcraft (Apache-2.0)

Everything under `src/shots/` was copied from
[video-shotcraft](https://github.com/Vincentwei1021/video-shotcraft) at commit
`28c4648da7ad101cfdce7dd0576d646dca8dc439` (licence: `LICENSE-video-shotcraft-Apache-2.0`)
and **modified** for the qnx-bulkhead video. Each file carries a header saying so.

Changes made here:

- `_fixtures/Brand.tsx`: the skill's own brand (name, mark, colours, slogans) replaced
  with qnx-bulkhead's name, a new two-compartment mark, and a green accent.
- `_fixtures/Polish.tsx`: font stacks point to the bundled Inter / JetBrains Mono (OFL).
- `rhythm/trailer-grammar-moves/TrailerBumper.tsx`: the three fast cuts show real
  recorded terminal footage (`public/clips`) instead of a mock dashboard; new title text.
- `typography/brace-expand/BraceExpand.tsx`: eyebrow text.
- `camera/terminal-3d/Terminal3D.tsx`: windows show the recorded `rustecho` session
  verbatim (read from `src/clips/echo.events.json`); retimed and resized.
- `transition/card-flip-reveal/CardFlipReveal.tsx`: cards show the measured fault-study
  outcomes from `compare/FAULTS.md`; flips are timed to the voiceover.
- `effects/scan-bracket-sweep/ScanBracketSweep.tsx`: the document is PROOF.md's claim
  table with quote counts computed from PROOF.md and the checker's real output line.
- `outro/logo-shrink-wordmark-lockup/LogoShrinkWordmarkLockup.tsx`: recoloured, new tagline.
- `ui-entrance/bezier-source-converge-merge/`: kept for reference; its curve geometry was
  re-used in `src/scenes/Problem.tsx`.
