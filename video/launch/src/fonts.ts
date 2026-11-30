// Load the packaged OFL fonts (public/fonts) before any frame renders.
import { continueRender, delayRender, staticFile } from 'remotion';

const FACES: [string, string, string][] = [
  ['Inter', 'Inter-Regular.ttf', '400'],
  ['Inter', 'Inter-Medium.ttf', '500'],
  ['Inter', 'Inter-SemiBold.ttf', '600'],
  ['Inter', 'Inter-Bold.ttf', '700'],
  ['Inter', 'Inter-ExtraBold.ttf', '800'],
  ['JetBrains Mono', 'JetBrainsMono-Regular.ttf', '400'],
  ['JetBrains Mono', 'JetBrainsMono-Medium.ttf', '500'],
  ['JetBrains Mono', 'JetBrainsMono-Bold.ttf', '700'],
];

if (typeof window !== 'undefined' && typeof FontFace !== 'undefined') {
  const handle = delayRender('Loading fonts');
  Promise.all(
    FACES.map(([family, file, weight]) => {
      const face = new FontFace(family, `url(${staticFile(`fonts/${file}`)})`, { weight });
      return face.load().then((f) => document.fonts.add(f));
    }),
  ).then(() => continueRender(handle), (err) => { console.error(err); continueRender(handle); });
}
