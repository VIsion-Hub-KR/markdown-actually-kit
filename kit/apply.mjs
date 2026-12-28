// 사용: node kit/apply.mjs <번호>
// 그 번호의 단계 파일을 app/에 덮어쓴다. 앞 번호가 빠졌으면 차례로 먼저 적용한다.
import { copyFileSync, existsSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { APP, ensureDir, parseStage, readProgress, rel, stageDir, walk, writeProgress } from './common.mjs';

const target = parseStage(process.argv[2]);
const { done } = readProgress();

function applyOne(n) {
  const dir = stageDir(n);
  const files = join(dir, 'files');
  const changed = [];
  for (const src of walk(files, new Set())) {
    const path = rel(files, src);
    const dest = join(APP, path);
    ensureDir(dest);
    copyFileSync(src, dest);
    changed.push(path);
  }
  const deletedList = join(dir, 'deleted.txt');
  const deleted = existsSync(deletedList)
    ? readFileSync(deletedList, 'utf8').split('\n').map((s) => s.trim()).filter(Boolean)
    : [];
  for (const path of deleted) rmSync(join(APP, path), { force: true, recursive: true });
  return { changed, deleted };
}

if (target <= done) {
  console.log(`${target}번은 이미 적용했습니다. 마지막으로 적용한 번호: ${done}`);
  process.exit(0);
}
for (let n = done + 1; n <= target; n += 1) {
  const { changed, deleted } = applyOne(n);
  writeProgress(n);
  console.log(`== ${n}번 적용: 바뀐 파일 ${changed.length}개, 지운 파일 ${deleted.length}개`);
  for (const path of changed.slice(0, 40)) console.log(`  + ${path}`);
  if (changed.length > 40) console.log(`  … 외 ${changed.length - 40}개`);
  for (const path of deleted) console.log(`  - ${path}`);
}
