// Draws the moving pictures of the README.
//
//   node assets/make/make.mjs            all of them
//   node assets/make/make.mjs hero arm   only these
//
// It needs Playwright with Chromium, and ffmpeg. PLAYWRIGHT can say where
// Playwright is. What stands in the terminals is in output.json: bearhug
// printed it, and nothing in it is made up.
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const { chromium } = createRequire(process.env.PLAYWRIGHT || import.meta.url)('playwright');
const here = fileURLToPath(new URL('.', import.meta.url));
const FPS = 20;
const browser = await chromium.launch({ args: ['--no-sandbox'] });
const page = await browser.newPage();
await page.goto('file://' + join(here, 'scenes.html'));
await page.evaluate((o) => { OUT = o; }, JSON.parse(readFileSync(join(here, 'output.json'), 'utf8')));
await page.evaluate(() => Promise.all(['500 40px "Instrument Sans"', '40px "Instrument Sans"', '40px "DM Mono"'].map((f) => document.fonts.load(f))));
const all = await page.evaluate(() => Object.fromEntries(Object.entries(S).map(([n, s]) => [n, [s.w, s.h, s.len]])));
for (const name of process.argv.length > 2 ? process.argv.slice(2) : Object.keys(all)) {
    const [w, h, len] = all[name];
    await page.setViewportSize({ width: w, height: h });
    if (!len) {
        await page.evaluate((n) => draw(n, 0), name);
        await page.screenshot({ path: join(here, '..', name + '.png') });
        console.log(name + '.png');
        continue;
    }
    const dir = mkdtempSync(join(tmpdir(), 'bearhug-'));
    for (let i = 0; i < Math.round(len * FPS); i++) {
        await page.evaluate(([n, t]) => draw(n, t), [name, i / FPS]);
        await page.screenshot({ path: join(dir, String(i).padStart(4, '0') + '.png') });
    }
    const r = spawnSync('ffmpeg', ['-y', '-v', 'error', '-framerate', String(FPS), '-i', join(dir, '%04d.png'), '-vf', 'split[a][b];[a]palettegen=max_colors=48:stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle', join(here, '..', name + '.gif')], { stdio: 'inherit' });
    rmSync(dir, { recursive: true });
    if (r.status) process.exit(1);
    console.log(name + '.gif');
}
await browser.close();
