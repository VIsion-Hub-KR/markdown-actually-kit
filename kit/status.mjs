// 사용: node kit/status.mjs — 마지막으로 적용한 번호와 다음 번호를 보여 준다.
import { LAST, readProgress } from './common.mjs';

const { done } = readProgress();
console.log(`마지막으로 적용한 번호: ${done}`);
console.log(done >= LAST ? '모든 번호를 적용했습니다.' : `다음 번호: ${done + 1}`);
