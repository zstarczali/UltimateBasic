// MANUAL.md / README.md -> PDF with a headless Edge or Chrome (no Docker, no pandoc).
//   node scripts/make-pdf.mjs [MANUAL.md README.md …]      BROWSER=<path> overrides the browser
// Markdown is converted by `marked` (fetched by npx), the style is pdf.css.
import { execFileSync, execSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const files = process.argv.slice(2);
if (!files.length) files.push('MANUAL.md', 'README.md');

const browser = [
  process.env.BROWSER,
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome', '/usr/bin/chromium',
].find((p) => p && existsSync(p));
if (!browser) throw new Error('no Chrome / Edge found, set BROWSER');

const css = readFileSync(join(root, 'pdf.css'), 'utf8')
  .replaceAll('"DejaVu Sans Mono"', '"DejaVu Sans Mono", Consolas, Menlo')
  .replaceAll('"DejaVu Sans"', '"DejaVu Sans", "Segoe UI", Helvetica');

for (const file of files) {
  const md = resolve(root, file);
  const pdf = md.replace(/\.md$/i, '.pdf');
  const work = mkdtempSync(join(tmpdir(), 'ub-pdf-'));
  try {
    const body = execSync('npx --yes marked@15.0.12 --gfm', { input: readFileSync(md), encoding: 'utf8', maxBuffer: 1 << 26 });
    const html = join(work, 'page.html');
    writeFileSync(html, `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">
<base href="${pathToFileURL(root)}/"><title>Ultimate Basic ${basename(file, '.md').toLowerCase()}</title>
<style>${css}</style></head><body>${body}</body></html>`);
    const out = join(work, 'out.pdf');
    execFileSync(browser, ['--headless', '--disable-gpu', '--no-first-run', `--user-data-dir=${join(work, 'profile')}`,
      '--allow-file-access-from-files', '--no-pdf-header-footer', '--generate-pdf-document-outline',
      '--virtual-time-budget=20000', `--print-to-pdf=${out}`, pathToFileURL(html).href], { stdio: 'ignore', timeout: 120000 });
    writeFileSync(pdf, readFileSync(out));
    console.log(`${basename(pdf)}: ${statSync(pdf).size} bytes`);
  } finally {
    rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}
