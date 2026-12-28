// 사용: node kit/next.mjs <번호>
// 답변 끝에 붙일 "다음에 입력할 프롬프트" 칸을 출력하고 kit/next.md에도 쓴다. 문장은 prompts/prompts.json 원문 그대로.
// Windows PowerShell은 터미널 출력의 한글을 깨뜨릴 수 있어서, Codex는 kit/next.md 파일을 읽어 붙인다.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { KIT, LAST } from './common.mjs';

const n = Number(process.argv[2]);
const NEXT = join(KIT, 'kit', 'next.md');
if (n > LAST) { writeFileSync(NEXT, '프로그램 제작 완료\n', 'utf8'); console.log('프로그램 제작 완료'); process.exit(0); }
const prompts = JSON.parse(readFileSync(join(KIT, 'prompts', 'prompts.json'), 'utf8'));
const item = prompts.find((p) => p.n === n);
if (!item) { console.error(`${n}번 프롬프트가 없습니다.`); process.exit(2); }
const images = {
  11: 'images/11_위쪽메뉴.png', 14: 'images/14_파일명제목.png', 16: 'images/16_제목색.png',
  18: 'images/18_메타데이터.png', 24: 'images/24_노션복사.png',
};
const fence = item.text.includes('```') ? '````' : '```';
const lines = ['**다음에 입력할 프롬프트**'];
if (images[n]) lines.push(`📷 키트 폴더의 \`${images[n]}\` 이미지를 함께 첨부해 주세요.`);
lines.push(`${fence}text`, item.text, fence);
writeFileSync(NEXT, lines.join('\n') + '\n', 'utf8');
console.log(lines.join('\n'));
