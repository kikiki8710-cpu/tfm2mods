# 네이티브 TFM2 VR 뷰어 1차

사용자가 Quest3 Link에서 큐브 표시를 확인한 OpenXR/D3D11 경로로 저장 경기 뷰어를 옮겼다. **뷰어의 VR 세션은 Codex가 실행하지 않았다.** 사용자/Claude는 이전 화면 수정본의 표시·재생·탐색 정상과120fps(CPU0.7/GPU0.3ms)를 확인했다. 이번 화질·잡기 수정본의 VR/손 위치/진동/120fps는 실기기 미검증이다. [화질·잡기 설정과 검증](../docs/native_화질과잡기.md) 참조.

## 실행

PC Link와 헤드셋을 준비한 뒤 **run_viewer.bat를 더블클릭**한다. 실행 파일은 `native/target/release/tfm2_vr_viewer.exe`다. 00:30 일시정지로 시작한다. 자동60초 종료가 없고 STOPPING에서는 세션을 끝낸 뒤 다시 READY를 기다린다. 런타임이 세션 자체를 종료/손실시키면 자료와 세션을 다시 준비하며 재생 위치·배속·테이블 크기·상대 높이를 유지한다. Ctrl+C 또는 자체 창 닫기로 종료한다. 배치 창은 종료 후 키 입력을 기다린다.

헤드셋 없이 보려면 **run_desktop.bat** 또는 `tfm2_vr_viewer.exe --desktop`을 사용한다. 진단용 큐브는 run_cube.bat에 그대로 남겼다. 기존 브라우저 서버는 별도이며 이 프로그램에 필요하지 않다.

| 조작 | Touch | 일반 창 |
|---|---|---|
| 재생/정지 | 트리거 짧게 눌렀다 떼기 | Space |
| 테이블 평행 이동 | 트리거 누른 채 한 손 이동 | VR 전용 |
| 중점 이동·확대·회전 | 양손 트리거 누른 채 이동 | VR 전용 |
| 10초 뒤/앞 | 왼쪽/오른쪽 그립 | ←/→ |
| 처음 배치(크기 유지) | X/A | R로 기본 카메라 |
| 배속 0.5/1/2/4 | Y/B | B |
| 테이블 높이 | 왼쪽 스틱 위/아래 | PageUp/PageDown |
| 테이블 크기 | 오른쪽 스틱 위/아래 | +/− |
| 테이블 회전 | 오른쪽 스틱 좌/우 | VR 전용 |
| 테이블 당기기/밀기 | 왼쪽 스틱 좌/우 | VR 전용 |
| 둘러보기/확대 | 머리 이동 | 왼쪽 드래그/휠 |

Touch, Khronos simple_controller, Microsoft motion_controller 프로필에 바인딩을 제안한다. 단순 컨트롤러는 선택 버튼으로 재생/잡기, 메뉴로 처음 배치를 제공한다. WMR은 메뉴로 처음 배치, 스틱 누름으로 배속을 조절한다. 스틱이 없는 장치의 나머지 조작은 PC 키보드를 사용한다. 새 잡기/진동 바인딩은 아직 실기기 미검증이다.2cm 이동 또는0.25초 유지하면 잡기로 판정하며 잡은 뒤 놓아도 재생 상태는 바뀌지 않는다. 추적/집중/세션이 끊기면 잡기를 취소한다.

## 표시와 설정

투사체 위치는 공식 SDK에서 읽으며 최대 동시15개인 저장 경기를 포함한다. 시전자별 원본 투사체 태그를 사용하고 없으면 팀 빛을 표시한다. **그림 종류·프레임·높이0.035m는1단계 추정**이다. 실제 종류가 없는 SDK이므로 같은 시전자의 기본공격/스킬/궁극기를 아직 구분하지 않는다. [투사체1단계](../docs/native_투사체1단계.md) 참조. v2가 준비되면 우선 읽고 `--legacy-data`로 옛v1을 고를 수 있다. 기존 캐시는 보존한다. 이번 투사체 수정본의 실기기는 미검증이다.

폭2.4m·깊이2.04m 맵과2.52×2.16m 테이블에 원본 바닥·그림자·도트와 고정된 벽/부쉬/바위/나무를 표시한다. 원본 맵의 위아래 빈 부분만 잘라 경기 좌표는 유지한다. 벽 옆면은 원본 앞면 조각을 연결하고 어두운 윤곽선을 제거해 세로줄을 없앴다. 그림자와 고리는 바닥에 고정한다. 유닛은 틱 사이를 보간하고 이동/대기/공격/사망 동작을 **상태에서 추정**한다. 원본 이펙트/스킬 동작의 정확한 재현은 아니다. 직접 탐색하면 직전 사망 이력이 없으므로 사체를 만들지 않는 제한도 브라우저판과 같다.

빌보드는 실제 불투명 발 픽셀을 축으로 좌우 회전하며 올려본 각 e에 대해 t=min(0.45e,30도)만큼 위쪽이 뒤로 눕는다. 로딩할 때 동작별 공통 캔버스와 고정 피벗에 셀을 정렬해 투명 여백 때문에 발과 고리가 어긋나는 현상을 줄였다. 타워/넥서스 기울임은 절반이다. 두 눈의 중심으로 한 번 계산한 변환을 양안에 공유하고 약0.1초 부드럽게 따라온다. 정수리 부근에서는 이전 좌우 방향을 유지하며 yaw 속도도360도/초로 제한했다. 체력바는 머리 위에서 시점 화면의 수평 방향을 따르고, 지형은 회전하지 않는다.

공통 설정 파일은 `viewer/sprite_pitch.json`이다. `sprite_pitch_factor`, `sprite_pitch_max_deg`, `sprite_pitch_smoothing_seconds`, `sprite_yaw_zenith_hold_cos`, `sprite_yaw_max_speed_deg`를 바꾸고 프로그램을 다시 실행한다. 브라우저판도 같은 파일을 읽는다. HUD는 기본 폭1m, 거리1.1m이며 시선을 약0.2초 늦게 따라간다. 일반 창/검증 PNG에서는 경기장을 가리지 않도록 작게 표시한다.

기본 HUD는 점수·시간·양 팀 챔피언 초상과 체력 막대만 표시한다. 숫자 체력은 표시하지 않는다. 초상은 원본 대기 도트의 머리 부분을 잘랐으며 사망 중에는 어둡게 표시한다. 조작 안내는 처음10초 동안, 크기·높이는 조절 후2초 동안 표시한다.

자산은 실행 시 프로젝트 `_cache`에서 읽으며 exe에 게임 그림을 넣지 않는다. 기본은 원본 자산만 사용한다. 선택 인자 `--generated-textures`는 로컬에 생성 텍스처가 있을 때만 사용하며 없어도 원본 앞면에서 만든 옆면으로 동작한다. 실행 중 유료 API 호출은 없다.

## 구조와 실행 환경

기존 Rust/Windows 도구만 사용한다. OpenXR0.22.0, windows0.61.3 및 Cargo.lock을 고정했다. 설치된 SteamVR `openxr_loader.dll`을 절대 경로로 불러오고 활성 Oculus 런타임을 그대로 따른다. 드라이버·Meta·장치·활성 런타임은 바꾸지 않는다. 이 PC의 로더 경로에 맞춘 로컬 시제품이며 공개 배포물은 아직 만들지 않았다.

source.rs의 `Arc<dyn FrameSource>`와 별도 로더 스레드가 저장 경기/자산을 전부 준비한다. 화면 루프에서는 파일을 읽지 않는다. 프레임 구조체는 [데이터 형식](../docs/data_format.md)의9열 엔티티와 선수 쿨다운을 보존한다. 실시간 모드 연결은 구현하지 않았다. 소스 교체 경계는 [네이티브 구조](../docs/native_viewer_구조.md) 참조.

원본의 필요한 프레임을128/256/2048 크기 배열의 셀별 독립 슬라이스에 넣고 선형 프리멀티 mip을 만든다. 확대는 픽셀 경계만 보간, 축소는 이방성16x로 필터링하며 MSAA4x를 적용한다. 도트·그림자·고리·체력을 인스턴싱해 한 눈15draw calls, 손 점이 표시되면16회다. GPU 업로드 후 CPU 픽셀은 해제한다. 고정 프레임/인스턴스 용량과 재사용 버퍼를 쓰며 성공한 OpenXR 호출별 로그는 남기지 않는다. 오류·상태 전이·5초 CPU/GPU/프레임/메모리 요약만 기록한다. 루트 viewer.toml의render_scale은 기본1.4이며 실제 눈 크기는 런타임 최대 안에서 정하고 로그에 남긴다. HUD 기본 해상도2048×640도 이 파일에서 바꾼다.

로그는 `_tmp/logs/native_viewer_<UTC시각>_<PID>.log`다. GPU 시간은 비동기 D3D11 timestamp/disjoint query 구간이며 xrWaitFrame/Present 대기는 CPU 측정에서 제외한다. 8.3ms/120Hz가 목표다. 일반 창의 Windows 타이머/표시 속도와 VR 프레임율은 같지 않으므로 실제 VR120Hz는 미검증이다.

## 이번 검증

- 00:30/06:50/종료: 점수0:0/11:7/26:7, 유닛67/74/63. 브라우저의9열 상태와 실제 렌더링 발 위치 비교: `_tmp/logs/native_replay_browser_comparison.json`.
- 정면/좌우60도/위쪽: `_tmp/shots/native_viewer_front.png`, `left60.png`, `right60.png`, `top.png`(모두 native_viewer_ 접두사). 두 눈은 `native_viewer_stereo_left.png`, `right.png`.
- 기울임10/30/45/60/80도 켬/끔 나란히: `_tmp/shots/native_pitch_e10_compare.png`부터 e80까지. 화면 높이·발 고정·벽 가림·부쉬 안 봉술가·지형 불변: `_tmp/logs/native_viewer_geometry.json`. 브라우저 비교는 `sprite_pitch_browser.json`.
- 자체 창 리사이즈와 재생/탐색/크기 조작: `native_viewer_desktop.json`. CPU/GPU 5초 요약 포함.
- 실제600.018초/46,472프레임 일반 창 재생: `native_viewer_soak.json`. 30초 이후 Private Bytes 순변화−147,456바이트로 순증가 없음. 개발 중 다른 검사와 병행한 부하 측정이며 렌더/자료 버퍼를 검사한 전용 복사본의 SHA는 `native_viewer_soak_exe_sha.txt`에 있다. 이후 변경은 자료 인터페이스·VR 상태/조작·진단 검사 연결이 중심이며 최종 실행 파일도 짧은 창 검사를 다시 수행했다.
- 1차 이후 화면 수정본은 큐브4개, 뷰어4개의 순수 단위검사 통과: `native_visual_next_tests.txt`. VR 세션을 만들지 않는다.
- 화면 수정5항목 전후: `_tmp/shots/native_visual_wall_compare.png`, `native_visual_feet_compare.png`, `native_visual_feet_dual_compare.png`, `native_visual_health_compare.png`, `native_visual_hud_compare.png`, `native_visual_table_compare.png`. 상세 검증은 `_tmp/logs/native_visual_final.json`, 재검사는 `python tools/verify_native_visual.py`다. 수정본은 별도 `native/target_next`에서 빌드·검증하고 사용자 실행 중에는 기존 exe를 덮어쓰지 않는다. 이번 수정본의10분 재생·VR 실기기는 미검증이며 위10분 수치는 이전1차본의 기록이다.

## 다시 빌드/검사

프로젝트 루트에서:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File native/build.ps1
native/target/release/tfm2_vr_viewer.exe --offscreen
native/target/release/tfm2_vr_viewer.exe --desktop
```

오프스크린 검사는 게임 자산을 로컬에서 읽어 PNG와 검증 JSON을 만든다. 서브PC·게임 실행·프로그램 설치는 하지 않는다. [공개 제외 목록](../docs/native_공개제외.md)을 따르며 현재 캐시/진단 결과를 공개 배포하지 않는다.

## 2026-11-24 성능 비교 반영

[성능 저하 확인](../docs/native_성능저하_확인.md): 최신 기본 HUD는 전용 준비 스레드·유한 버퍼·변경 영역 전송이다. 진단용 `--sync-hud`로 종전 경로와 대조할 수 있다. 검사 창에는 [검사] 제목을 붙인다. 조작 규칙은 유지했다. 최신600초 오프스크린 기록과 남은 제출 지연을 위 문서에 분리 기록했다.

## 2026-11-24 지형 윗면 반영

네이티브는 `_cache/terrain_closed`의1px 윤곽·닫힌 표면을 읽는다. 준비는 `python tools/build_terrain_closed.py`, 검사는 `--terrain-compare` 및 `python tools/verify_native_terrain_closed.py`다. 비어 있는 수풀은 불투명하고 실제 점유 조각만 옅어진다. [지형 윗면 근거·제한](../docs/native_지형윗면.md) 참조.

## 2026-11-24 투사체 그림 반영

[투사체 그림 확인](../docs/native_투사체그림.md): `--bullet-art-compare`로 일반3종·소총수 궁·미확정5사례를 검사한다. 로더는 v3→v2→v1 순이며 기존 캐시를 보존한다. 스킬·궁 그림으로 일반 총알을 대체하지 않는다. [72챔피언 점검표](../docs/투사체_챔피언별그림표.md) 참조.

## 2026-11-24 전투 UI 반영

[전투 UI 자료·배치·검증](../docs/native_전투UI.md): `--combat-ui-compare`는 지정9시점, 실제CC/보호막/목표 소멸, 6토글과 테이블 부착을 검사한다. 자료는 v4→v3→v2→v1로 선택한다. 형식4는 아이템 조합을 공유하고 실제 킬/목표 타임라인을 초기 로딩 때 구성한다. 원본 수치가 없는 선수 이름·처치자·보상은 만들지 않는다. UI 토글 변경은 재실행 시 반영된다.

## 2026-11-24 UI 배치 수정

[배치·쿨다운·NPC 그림·검증](../docs/native_UI배치수정.md): 패널은 테이블 바깥18cm/상판 위3cm, 미니맵은 앞8cm 바깥, 킬 피드는 실제 내용만 HUD 바로 위에 표시한다. 준비된 쿨다운 칸은 밝게 표시하며 이번 기록에서 관측되지 않은 API 슬롯은 숨긴다. 조작은 유지했다. 실기기 미검증이다.

## 원본 규칙3종 시연

후보 `target_next/release/tfm2_vr_viewer.exe --effect-demo-compare`는 별도 오프스크린 시연 파일을 만든다. 기본 실행 파일은 UI 배치 수정본이다. [선택3종·원본 키/태그/시간식·통제 입력 한계](../docs/이펙트2_작은시연.md)를 참조한다. 실제 저장 경기의 이펙트 발생 시각 연결과 실기기는 미검증이다. 전체 챔피언이나 실시간 연결로 확장하지 않았다.

현재 기본/후보는 [UI 후속 수정](../docs/native_UI후속수정.md)을 반영한 같은 SHA256 `cefab814487080cce662ae38abf787f6d78f43625bb452c97bfe4bbc411006c6`이며 통제 시연 모드도 포함한다. 실제 이펙트 입력 조사는1a에서 중단했다. [인계 문서](../docs/이펙트연결_인계.md)의 실행/교체 절차와 미확정 범위를 먼저 확인한다.
