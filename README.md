# 마크다움 키트

프롬프트 25개를 Codex에 차례로 붙여 넣으면 Notion처럼 편집하는 마크다운 앱 **마크다움**이 만들어지는 실습 키트입니다. Mac과 Windows에서 씁니다.

![키트로 만드는 마크다움. 왼쪽은 최근 연 파일, 오른쪽은 문서입니다](.github/images/app.jpg)

위 그림은 24번까지 만든 앱의 Mac 화면입니다.

## 무엇이 만들어지나요

- `.md` 파일을 더블클릭하면 바로 열리고, 보이는 그대로 고칩니다.
- 제목에 색이 들어가고 콜아웃, 토글, 표를 Notion처럼 씁니다.
- 문서 전체를 복사해 Notion에 붙여 넣습니다.
- 다크 모드, 최근 연 파일, 검색, 메타데이터 표가 있습니다.
- 완성하면 앱 파일이 됩니다. Mac은 `.app`, Windows는 설치 파일입니다.

## 내려받기

**[Markdown-Actually-kit.zip 내려받기](https://github.com/VIsion-Hub-KR/markdown-actually-kit/releases/latest/download/Markdown-Actually-kit.zip)**

이 주소는 항상 최신 판을 받습니다. 바뀐 내용은 [릴리스](https://github.com/VIsion-Hub-KR/markdown-actually-kit/releases)에서 봅니다.

앱만 쓰고 싶다면 [완성된 마크다움](https://github.com/VIsion-Hub-KR/markdown-actually)을 받으세요. 이 키트로 만드는 앱은 0.2.0이고, 완성된 앱에는 그 뒤에 더한 기능이 있습니다.

## 준비물

| 항목 | 조건 |
|---|---|
| 컴퓨터 | Mac(macOS 12 이상) 또는 Windows |
| Codex 앱 | 로그인까지 마친 상태 |
| 인터넷 | 준비할 때와 앱을 처음 켤 때 연결 |

Node.js, Rust 같은 개발 도구는 사전 준비 파일이 확인하고, 없으면 설치합니다.

## 시작하기

1. 압축을 풀고 폴더를 바탕화면이나 문서 폴더에 둡니다. iCloud, OneDrive 같은 동기화 폴더는 피합니다.
2. Mac은 `사전준비.command`, Windows는 `사전준비.bat`을 더블클릭합니다. Windows는 10~20분 걸릴 수 있습니다.
3. 끝에 `CHECK_OK P0`가 보이면 Codex 앱을 껐다가 다시 켭니다.
4. Codex 앱에서 압축을 푼 폴더를 작업 폴더로 열고, 권한을 "전체 액세스"로 바꿉니다.
5. [START_HERE.md](START_HERE.md)에 있는 첫 프롬프트를 붙여 넣습니다.
6. 답변 끝의 **다음에 입력할 프롬프트**를 복사해 붙여 넣습니다. 25번까지 반복합니다.

📷 표시가 있는 프롬프트에는 `images` 폴더의 그림을 함께 붙입니다.

## 프롬프트 25개

강사가 앱을 만들 때 입력한 문장 그대로입니다. 오타도 고치지 않았습니다. 전체는 [prompts/프롬프트.md](prompts/프롬프트.md)에 있습니다.

번호마다 완성된 코드가 들어 있어서 누가 해도 같은 앱이 나옵니다. Codex는 그 코드를 넣고, 무엇이 바뀌었는지 설명하고, 앱을 켜 보여 줍니다.

그림 14, 16, 18번은 개인 문서가 보여서 예시 화면으로 바꾸거나 일부를 지웠습니다.

## 문제가 생기면

[Issues](https://github.com/VIsion-Hub-KR/markdown-actually-kit/issues/new/choose)에 몇 번 프롬프트였는지와 화면 캡처를 남겨 주세요. 누구나 볼 수 있는 곳입니다. 올리기 전에 이름, 이메일, 폴더 이름이 보이지 않게 가려 주세요.

## 아직 확인하지 못한 것

- Mac에서는 Codex로 25번까지 만들어 봤습니다. Windows는 가상 컴퓨터(ARM)에서 단계 적용과 설치 파일 만들기까지만 확인했습니다. Windows의 Codex 앱으로 25번까지 대화해 보지는 않았습니다.
- Intel·AMD Windows 컴퓨터와 개발 도구가 하나도 없는 새 컴퓨터에서는 시험하지 못했습니다.

## 라이선스

- **프롬프트, 안내 문서, 그림, 도구:** 비상업적으로 쓸 때만 허용합니다. [PolyForm Noncommercial 1.0.0](LICENSE)을 따릅니다. 키트를 팔거나 회사 일, 사업에 쓰려면 먼저 허락을 받아 주세요.
- **앱 코드와 그 코드로 만든 앱:** [MIT](kit/stages/02/files/LICENSE)를 따릅니다. 이미 MIT로 공개한 마크다움과 같은 코드입니다.
- **`vendor/tao`:** Tauri 프로젝트의 부품이고 [Apache-2.0](kit/stages/02/files/vendor/tao/LICENSE)을 따릅니다.
