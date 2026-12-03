# 인계: TFM2 VR 브리지(`tfm2_vr_bridge`)를 게임 0.8.0 베타(0.8.0b)로 마이그 (2026-12-03 · Claude 작성)

## 0. 세션 유지 규칙 (어떤 경우에도 지킬 것)
- **턴을 끝내지 말 것.** 과제를 다 했을 때, 단계 보고 때, 막혀서 물을 때도 마찬가지다. 보고를 쓴 뒤에는 우편함에서 다음 지시를 기다린다.
- 대기: `python -X utf8 F:\claude\tfm2mods\tfm2_vr\_tmp\codex080b\codex_wait.py --minutes 10`
  - 종료 코드 `3`(NO_MESSAGE) = 새 지시 없음 → 같은 명령을 다시 실행.
  - `0` = 새 지시가 출력됨 → 수행하고 다시 대기.
- 보고: `F:\claude\tfm2mods\tfm2_vr\_tmp\codex080b\codex_inbox\outbox.md` 에 `- YYYY-MM-DD HH:MM 내용` 한 줄씩 덧붙인다(큰 단계마다).
- 언어: 보고·문서 모두 한국어(코드·경로·식별자는 원문).

## 1. 상시 규칙 (범위가 바뀌어도 그대로)
- ⛔**게임을 켜지 말 것. 메인 PC·1호기(서브 PC) 어느 쪽도.** 유저 지시: 메인 PC 사용 금지, 1호기는 다른 세션이 시험 중. 이번 일은 **정적 재핀 + 빌드까지**. 인게임 확인은 나중에 따로 한다.
- ⛔**게임 설치 폴더(`C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\`)에 아무것도 복사하지 말 것.** `mods.json` 도 건드리지 말 것.
- ⛔릴리스 zip(`F:\claude\tfm2mods\release\`)·GitHub·구글 드라이브·창작마당을 건드리지 말 것.
- ⛔`git commit`·`git push` 하지 말 것(결과는 Claude 가 확인하고 정리한다).
- 뷰어(`viewer\`, `dist\TFM2_VR\TFM2_VR.exe` 등)는 0.7.4 때처럼 **고칠 일이 없을 것으로 예상**한다. 브리지만 바꾼다. 뷰어를 바꿔야 할 것 같으면 바꾸기 전에 보고하고 기다린다.
- 텍스트 파일에 역슬래시 경로를 쓸 때 셸 heredoc 을 쓰지 말 것(`\t`·`\b` 가 제어문자로 깨진 사고가 여러 번 있었다). 파일 편집 도구나 파이썬으로 쓴다.
- 주장에는 근거를 붙인다(바이트 대조 결과·디스어셈 주소 등). 근거 없으면 「추정」이라고 쓴다.

## 2. 배경
- 브리지 모드 소스 = `F:\claude\tfm2mods\tfm2_vr\bridge\`(`src\lib.rs` 한 파일 · `Cargo.toml` · `mod.mod_info`). 게임 프레임 처리 함수 진입에 훅을 걸어 그리기 명령을 공유 메모리로 복사만 한다. 명령 바이트가 안 맞으면 훅이 스스로 꺼지고 게임은 그대로 돈다.
- 하드코딩된 주소 4개(0.7.4 값 · `src\lib.rs` 9~15행):
  | 이름 | 0.7.4 RVA | 대조 바이트(소스 안) |
  |---|---|---|
  | `RVA` 프레임 처리 | `0xfc7e0` | `PROLOGUE` 32B |
  | `RVA_LOOKUP` 텍스처 찾기 | `0xf4f20` | `LOOKUP_BYTES` 12B |
  | `RVA_UNREF` SkImage 반납 | `0x3f4bb30` | `UNREF_BYTES` 10B |
  | `VT_LAZY` SkImage_Lazy vtable | `0x4eb35f0` | (vtable 앞 8슬롯 모양으로 확인했었음) |
- 0.7.3 → 0.7.4 때 한 방법과 결과 = `F:\claude\tfm2mods\tfm2_vr\docs\게임_0.7.4_대응.md`(UTF-8). 두 exe 를 명령 단위로 대조(호출·점프 대상과 rip 변위는 가림)하는 도구 = `F:\claude\tfm2mods\tfm2_vr\_tmp\cmp074.py`(있으면 참고 · 없으면 같은 생각으로 새로 작성). 그때는 2곳만 바뀌었다.
- 그림 명령 구조(프레임 입력 r8 의 Vec 배치 · 원소 112B/48B 등, `lib.rs` 3행 주석)가 바뀌었는지도 함께 봐야 한다. 이게 바뀌면 바이트가 맞아도 엉뚱한 걸 읽는다.

## 3. 재료
- 0.7.4 exe = `F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe`
- 0.8.0b exe = `F:\claude\tfm2\tfm2_0.8.0b\TeamfightManager2.exe` (image base `0x140000000` · RVA = 주소 − base)
- 0.8.0 SDK(stable) = `C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mod-sdk-stable\mod-api-stable` (**읽기만**). 지금 `bridge\Cargo.toml` 은 `../../sdk_073_stable/mod-api-stable`(0.7.3 사본)을 가리킨다(0.7.4 때도 이걸로 빌드). 0.8.0 SDK 를 `F:\claude\tfm2mods\sdk_080_stable\` 로 **복사**(robocopy `/E /SJ /SL` · 게임 폴더는 읽기만)해 두고 Cargo.toml 경로를 그쪽으로 바꿔 빌드한다(다른 0.8.0b 모드 예: `F:\claude\tfm2mods\tfm2_custom_playoffs\build.ps1` 은 SDK 를 모드 폴더 `.sdk\` 로 복사해 쓴다). 0.7.3 SDK 와 API 가 달라 컴파일이 깨지면 보고.

## 4. 할 일
1. **주소 4개 재탐색**: 0.8.0b exe 에서 같은 함수·vtable 을 찾는다. 바이트가 그대로인지, 바뀌었으면 명령 단위로 같은 함수인지(피호출 대상 모양·명령 수) 대조. 결과를 표로(0.7.4 → 0.8.0b · 대조 결과 · 근거).
2. **그림 명령 구조 확인**: 프레임 처리 함수가 r8 에서 읽는 오프셋(층 Vec · ctrl/mask/items 오프셋 · 원소 크기)이 0.8.0b 에서도 같은지 디스어셈으로 확인. 바뀌었으면 어디가 어떻게 바뀌었는지 보고하고 **고치기 전에 기다린다**(뷰어 쪽 파일 형식에도 영향이 갈 수 있음).
3. **소스 반영**: `bridge\src\lib.rs` 의 상수·대조 바이트, 1행 주석의 게임 버전, `mod.mod_info` 의 `dependencies` 를 `>=0.8.0, <0.8.1` 로, description 의 「Built for game 0.7.4」를 0.8.0 으로, `version` 을 `0.1.2` 로. `mod.mod_info` 는 **BOM 없는 UTF-8**(첫 바이트 `7b`).
4. **빌드**: 0.8.0 SDK 로 `cargo build --release`. 빌드 플래그는 기존 방식 그대로. 산출물 dll 의 크기·SHA256 을 보고.
5. **dist 에 넣지 말 것**: 산출물은 `bridge\target\release\` 에 둔 채로 보고만 한다(`dist\` 교체는 인게임 확인 뒤 Claude 가 한다).
6. **문서**: `F:\claude\tfm2mods\tfm2_vr\docs\게임_0.8.0b_대응.md` 를 새로 쓴다(0.7.4 문서와 같은 꼴: 요약 · 주소 표 · 대조 방법 · 산출물 · 남은 확인). 실패하거나 막힌 것도 적는다.
7. 끝나면 outbox 에 요약 한 줄 + 문서 경로를 쓰고 **대기**.

## 5. 완료 기준
- 주소 4개 모두 0.8.0b 값과 근거가 있다(또는 못 찾은 것이 무엇이고 왜인지).
- 그림 명령 구조가 같다는 근거, 또는 다른 점 보고.
- 빌드 성공 · dll 크기·SHA256 · `mod.mod_info` 첫 바이트 `7b`.
- `docs\게임_0.8.0b_대응.md` 작성.
- 게임·설치 폴더·릴리스·git 은 손대지 않음.
