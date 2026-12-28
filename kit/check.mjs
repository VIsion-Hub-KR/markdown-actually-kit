// 사용: node kit/check.mjs <번호>
// app/의 파일이 그 번호의 기준(manifest.json)과 같은지 확인한다. 마지막 줄이 CHECK_OK <번호>면 통과.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { APP, parseStage, readProgress, sha256, stageDir } from './common.mjs';

const n = parseStage(process.argv[2]);
const fail = (why) => { console.log(why); console.log(`CHECK_FAIL ${n}`); process.exit(1); };

const { done } = readProgress();
if (done < n) fail(`아직 ${n}번을 적용하지 않았습니다(마지막 적용 ${done}). node kit/apply.mjs ${n}을 먼저 실행하세요.`);

const manifestFile = join(stageDir(n), 'manifest.json');
if (!existsSync(manifestFile)) fail(`기준 파일이 없습니다: kit/stages/${String(n).padStart(2, '0')}/manifest.json`);
const manifest = JSON.parse(readFileSync(manifestFile, 'utf8'));
const problems = [];
for (const [path, hash] of Object.entries(manifest.files)) {
  const file = join(APP, path);
  if (!existsSync(file)) problems.push(`없음: ${path}`);
  else if (sha256(file) !== hash) problems.push(`다름: ${path}`);
}
for (const path of manifest.absent ?? []) {
  if (existsSync(join(APP, path))) problems.push(`남아 있음: ${path}`);
}
if (problems.length) fail(problems.slice(0, 20).join('\n'));
console.log(`파일 ${Object.keys(manifest.files).length}개가 ${n}번 기준과 같습니다.`);
console.log(`CHECK_OK ${n}`);
