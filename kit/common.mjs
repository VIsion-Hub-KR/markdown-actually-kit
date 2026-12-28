// 키트 공용: 경로, 진행 기록, 파일 해시.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

export const KIT = dirname(dirname(fileURLToPath(import.meta.url)));
export const APP = join(KIT, 'app');
export const STAGES = join(KIT, 'kit', 'stages');
export const PROGRESS = join(KIT, 'kit', 'progress.json');
export const LAST = 25;

export function readProgress() {
  if (!existsSync(PROGRESS)) return { done: 0 };
  return JSON.parse(readFileSync(PROGRESS, 'utf8'));
}

export function writeProgress(done) {
  writeFileSync(PROGRESS, JSON.stringify({ done, updated: new Date().toISOString() }, null, 2) + '\n', 'utf8');
}

export function stageDir(n) {
  return join(STAGES, String(n).padStart(2, '0'));
}

export function sha256(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}

// 슬래시로 통일한 상대 경로. Windows에서도 manifest와 비교할 수 있게 한다.
export function rel(from, file) {
  return relative(from, file).split(sep).join('/');
}

export function walk(dir, skip = new Set(['node_modules', 'target', 'dist', '.git'])) {
  const out = [];
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    if (skip.has(name)) continue;
    const full = join(dir, name);
    if (statSync(full).isDirectory()) out.push(...walk(full, skip));
    else out.push(full);
  }
  return out;
}

export function ensureDir(file) {
  mkdirSync(dirname(file), { recursive: true });
}

export function parseStage(arg) {
  const n = Number(arg);
  if (!Number.isInteger(n) || n < 1 || n > LAST) {
    console.error(`번호는 1~${LAST} 사이여야 합니다: ${arg}`);
    process.exit(2);
  }
  return n;
}
