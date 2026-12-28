// 사용: node kit/stop.mjs — 개발 모드 앱을 끈다(25번 빌드 전).
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { KIT } from './common.mjs';

const PID = join(KIT, 'kit', 'dev.pid');
const pid = existsSync(PID) ? Number(readFileSync(PID, 'utf8')) : 0;
if (pid) {
  if (process.platform === 'win32') spawnSync('taskkill', ['/T', '/F', '/PID', String(pid)], { stdio: 'ignore' });
  else { try { process.kill(-pid, 'SIGTERM'); } catch {} }
  rmSync(PID, { force: true });
}
console.log('개발 모드 앱을 껐습니다.');
console.log('APP_STOPPED');
