// 사용: node kit/run.mjs — 앱을 개발 모드로 켠다. 이미 켜져 있으면 그대로 둔다.
// 개발 모드는 코드가 바뀌면 화면을 자동으로 다시 그린다. Rust 코드가 바뀌면 자동으로 다시 빌드한다.
// 처음 켤 때는 node_modules가 없으면 npm ci를 먼저 한다. 마지막 줄: APP_RUNNING 또는 APP_STARTING 또는 APP_FAIL.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, openSync, readFileSync, writeFileSync } from 'node:fs';
import { createConnection } from 'node:net';
import { join } from 'node:path';
import { APP, KIT } from './common.mjs';

const LOG = join(KIT, 'kit', 'dev.log');
const PID = join(KIT, 'kit', 'dev.pid');
const WIN = process.platform === 'win32';
const READY = /Running `?.*markdown-actually/;
const WAIT_MS = 9 * 60 * 1000;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const portOpen = () => new Promise((resolve) => {
  const s = createConnection({ host: '127.0.0.1', port: 1420 });
  s.once('connect', () => { s.destroy(); resolve(true); });
  s.once('error', () => resolve(false));
});
const alive = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } };
// 앱 창 프로세스가 떠 있는지. 기록 파일과 별도로 확인한다(Windows에서는 기록이 늦게 쌓일 수 있다).
const appProcess = () => {
  const r = WIN
    ? spawnSync('tasklist', ['/FI', 'IMAGENAME eq markdown-actually.exe', '/NH'], { encoding: 'utf8' })
    : spawnSync('pgrep', ['-f', 'target/debug/markdown-actually'], { encoding: 'utf8' });
  return /markdown-actually|\d/.test(r.stdout || '');
};

if (!existsSync(join(APP, 'package.json'))) { console.log('app 폴더가 아직 없습니다. 2번을 먼저 적용하세요.'); console.log('APP_FAIL'); process.exit(1); }
const oldPid = existsSync(PID) ? Number(readFileSync(PID, 'utf8')) : 0;
if ((oldPid && alive(oldPid) && await portOpen()) || (await portOpen() && appProcess())) {
  console.log('앱이 이미 개발 모드로 켜져 있습니다. 바뀐 코드는 자동으로 반영됩니다.');
  console.log('APP_RUNNING');
  process.exit(0);
}
if (!existsSync(join(APP, 'node_modules'))) {
  console.log('패키지를 설치합니다(npm ci). 인터넷이 필요합니다.');
  const r = spawnSync(WIN ? 'npm.cmd' : 'npm', ['ci'], { cwd: APP, stdio: 'inherit', shell: WIN });
  if (r.status !== 0) { console.log('APP_FAIL'); process.exit(1); }
}
console.log('앱을 개발 모드로 켭니다. 처음에는 Rust 빌드로 3~10분 걸립니다.');
writeFileSync(LOG, '');
// Windows는 cmd의 > 로 기록을 남긴다(분리 실행 + 파일 연결이 Windows에서 비는 일이 있었다).
const child = WIN
  ? spawn('cmd.exe', ['/d', '/s', '/c', `npm run tauri dev > "${LOG}" 2>&1`], {
    cwd: APP, detached: true, stdio: 'ignore', windowsHide: true, windowsVerbatimArguments: true,
  })
  : spawn('npm', ['run', 'tauri', 'dev'], { cwd: APP, detached: true, stdio: ['ignore', openSync(LOG, 'a'), openSync(LOG, 'a')] });
child.unref();
writeFileSync(PID, String(child.pid));
const started = Date.now();
while (Date.now() - started < WAIT_MS) {
  await sleep(3000);
  const log = existsSync(LOG) ? readFileSync(LOG, 'utf8') : '';
  if (READY.test(log) || (await portOpen() && appProcess())) {
    console.log('앱 창이 열렸습니다.'); console.log('APP_RUNNING'); process.exit(0);
  }
  if (!alive(child.pid)) { console.log(log.split('\n').slice(-15).join('\n')); console.log('APP_FAIL'); process.exit(1); }
}
console.log('아직 빌드 중입니다. 잠시 뒤 창이 열립니다. 진행 기록: kit/dev.log');
console.log('APP_STARTING');
