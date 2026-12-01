# TFM2 VR · 테이블 위의 경기

**현재 뷰어는 PC Link 네이티브 OpenXR/D3D11 프로그램이다.** VR은 [native/run_viewer.bat](native/run_viewer.bat), 일반 창은 [native/run_desktop.bat](native/run_desktop.bat)를 사용한다. [실행·조작·검증 안내](native/VIEWER_README.md) 참조. 원본만으로15draw calls, 동일시각 자료 비교·오프스크린·일반 창·10분 메모리 검사를 마쳤다. **뷰어의 실제 VR 세션과 컨트롤러는 미검증**이며 사용자가 실행한다. 진단 큐브는 [run_cube.bat](native/run_cube.bat)에 남겼고 Quest3 Link 표시는 사용자가 확인했다. 아래는 이전 브라우저 시제품의 기록이며 XR 수정은 중단했다. 추가 지시한 발 피벗 상하 기울임만 양쪽에 적용했다.

네이티브 화면 수정본은 벽 세로줄·실제 발 피벗·수평 체력바·초상 중심 HUD·테이블 빈 여백을 수정했다. 전후 캡처와 검증은 `_tmp/shots/native_visual_*_compare.png`, `_tmp/logs/native_visual_final.json`이다. 수정본은 별도 빌드 후 짧은 일반 창 검사를 통과했으며, 위10분 메모리 수치는 이전1차본의 기록이다.

사용자/Claude는 위 화면 수정본의 VR 표시·재생·탐색 정상 및120fps를 확인했다. **이번 추가 화질·잡기 수정본은 실기기 미검증**이다. 기본1.4배 렌더·셀 독립 mip·이방성16x·MSAA4x와 트리거 잡기/양손 확대·회전/스틱 거리·회전을 추가했다. 설정은 루트 viewer.toml, 안내와 측정은 [화질·잡기](docs/native_화질과잡기.md), 종합 검증은 `_tmp/logs/native_quality_grab_final.json`이다.

투사체1단계도 추가했다. 공식 API로 얻은 위치와 핸들/시전자/거리 기준 보간을 사용하고, 그림·프레임·높이는 시전자별 원본 자산으로 **추정**한다. 새 v2는 기존 v1과 분리해 보관하며 두 형식을 모두 읽는다. [투사체 범위와 검증](docs/native_투사체1단계.md), `_tmp/shots/native_projectile_compare.png`, `_tmp/logs/native_projectile_final.json` 참조. 이번 투사체 수정본의 VR 실기기는 미검증이다.

**실행: 이 폴더에서 `npm start` → <http://127.0.0.1:8793/>.**

게임 0.7.3 바닐라 저장 경기 하나를 게임 프로그램을 켜지 않고 보는 로컬 시제품이다. 현재 준비된 경기는 `save_20261123_055607.data`의 key=0이며, 파랑 승리·40,987틱·선수 킬 26:7이다. 일반 화면을 이번 세션의 시스템 Chrome에서 확인했다. **실제 VR 헤드셋·컨트롤러는 미검증이다.**

처음에는 00:30에서 정지한 상태로 열린다. 처음부터 보려면 탐색 바를 왼쪽 끝으로 옮긴다. 드래그로 남쪽 반원 안에서 둘러보고, 휠로 확대한다. 아래의 재생·정지, ±10초, 배속, 탐색 바를 사용한다. 오른쪽에서 벽·부쉬와 유닛 체력 표시를 바꿀 수 있다.

자산 준비가 끝나고 PC에 연결된 WebXR 지원 헤드셋을 Chrome이 감지하면 ‘VR로 들어가기’ 버튼이 활성화된다. 테이블은 바닥에서 0.76m, 첫 유효 포즈의 정면1.4m에 놓인다. A/X로 다시 정면에 놓을 수 있다. HUD는 시선을 늦게 따라온다. 컨트롤러 트리거는 재생/정지, 좌·우 쥐기는 -/+10초다. 해당 동작의 실기기 검증은 사용자 확인이 필요하다.

검은 화면 구분용 [XR 최소 시험 페이지](http://127.0.0.1:8793/viewer/xrtest.html)는 게임 자산 없이 밝은 배경·격자·색 큐브·글자를 표시한다. XR 진단 로그는 `_tmp/logs/xr_client.ndjson`(5MiB 상한)에 남는다. [수정 내역과 에뮬레이터 검증](docs/xr_검은화면_수정.md)을 참고한다.

Link 준비에 약33초가 걸린 보고가 있어 세션 연결과 지원 확인 대기는120초다. 일반 화면은 헤드셋 확인을 기다리지 않고 열린다. 주 그래픽 컨텍스트가 이미 XR 호환이면 ‘VR로 들어가기’ 클릭으로 세션을 요청한다. 호환이 아니면 첫 클릭에서 PC Link 그래픽 전환을 한 번 시도하며, 성공 안내 뒤 버튼을 다시 눌러 진입한다. 전환 중 그래픽이 잠깐 초기화될 수 있다. 실패하면 이유를 표시하고 재시도하지 않는다. 장치 재확인은 ‘헤드셋 다시 확인’을 사용한다. 페이지 로드 사전전환과 자동 새로고침은 제거했다. [현재 PC Link 흐름](docs/xr_PCLink_명시시도.md) 참고. 수정 후 실기기 성공은 미검증이다.

## 재료 다시 준비하기

Node.js, 기존 Rust 도구와 Python/Pillow가 설치된 현재 PC 기준이다. 프로그램을 새로 설치하지 않는다. npm 의존성은 three 0.180.0과 화면 검사 전용 playwright-core 1.56.1로 고정했다. 브라우저를 다운로드하지 않는다.

```powershell
npm ci --ignore-scripts --no-audit --no-fund --cache F:\claude\tfm2mods\tfm2_vr\_tmp\npm-cache
node tools/index_bundle.cjs
node tools/extract_assets.cjs
node tools/build_asset_manifest.cjs
python tools/prepare_scene.py
powershell -NoProfile -ExecutionPolicy Bypass -File tools/export_replay.ps1 -Save 'F:\claude\tfm2mods\tfm2_battle_lab\_tmp\subpc_saves\save_20261123_055607.data' -Key 0
npm start
```

번들 위치가 다르면 `index_bundle.cjs` 첫 인자로 번들 파일을 지정한다. 재생기의 SDK 경로는 `host/Cargo.toml`에 현재 설치 위치로 지정되어 있다. 내보내기 스크립트는 게임 실행 파일의 0.7.3 SHA256을 확인한 후 **독립 재생기**만 실행한다. 게임 진입점은 실행하지 않는다. 세이브와 설치 파일은 읽기만 한다. 모드를 켠 상태에서 기록한 경기는 재현 대상이 아니다.

추출한 그림과 재생 데이터는 `_cache/` 안에만 보관한다. 외부 업로드·배포물 포함은 하지 않는다. 참조 덤프와 원본 게임 코드도 이번 작업의 로컬 조사 자료다. 서버는 127.0.0.1에만 바인딩하며 프로젝트 전체를 공개하는 정적 서버를 사용하지 않는다.

## 검증과 한계

- 추출 전후의 승패·틱·킬 일치 및 40,988개 연속 프레임 확인: `_tmp/logs/stage1_validation.json`.
- 원본 그림 258개, 애니메이션 시트 100종, 5,793프레임 경계 검사: `stage2_validation.json`.
- 일반 화면의 재생·정지·탐색·끝점수 확인: `stage3_browser.json`.
- 상태 기반 동작 선택과 실제 공격·사망 화면 확인: `stage4_animation.json`, `stage4_browser.json`.
- 화면: `_tmp/shots/stage0.png`부터 `stage5.png`까지. 3·4단계에는 탐색/종료/공격/사망 별도 캡처가 있다.

도트의 프레임과 지속 시간은 원본이다. **동작 선택·좌우 방향·벽과 부쉬의 높이는 추정**이다. 원본 스킬·궁극기·이펙트를 정확하게 재현하지 않는다. 자세한 규칙과 탐색 시 사체 표시 한계는 [동작 추정](docs/animation_estimation.md)에 있다. 5단계의 원본 뷰 헤드리스 실행은 [정적 조사](docs/view_headless_조사.md)만 끝냈으며 구현하지 않았다.

지형은 맵 좌표에 고정된 실제3D 메시로 바꿨다. 부쉬는 반투명이며, 유닛·타워·넥서스는 기존 도트 빌보드다. [지형 방식·생성 텍스처·검증](docs/terrain_3d.md)에 정면/좌우60도/위쪽과 구조물 고정 비교 캡처가 있다. 텍스처는 승인된 API로1장 생성했으며 앱 실행 시 추가 유료 호출을 하지 않는다.

[구조](docs/01_구조.md) · [구현정보](docs/02_구현정보.md) · [시행착오](docs/03_시행착오.md) · [데이터 형식](docs/data_format.md) · [키·태그 표](docs/asset_keys.md)

화면 재검사는 서버가 실행된 상태에서 `npm run verify`, `node tools/verify_animation.mjs`, `node tools/capture_animation.mjs`로 수행한다. 이 명령들은 `_tmp/chrome-profile/`의 전용 headless Chrome만 사용한다. 사용자 Chrome 창·프로필·입력 장치는 조작하지 않는다.

## 2026-11-24 성능 비교 반영

[네이티브 성능 저하 확인](docs/native_성능저하_확인.md): HUD 준비를 비동기로 바꿔 재생 중 주기 CPU 지연을 줄였다. 수정본 두 눈 오프스크린600초 완주, 실제 VR120fps는 사용자 확인 전 미검증이며 산발적 제출 지연은 남아 있다.

## 2026-11-24 지형 윗면 반영

네이티브 지형은 [닫힌 윗면·수풀 점유 처리](docs/native_지형윗면.md)를 적용했다. 캐시는 `python tools/build_terrain_closed.py`로 별도 생성하며 기존 브라우저 지형을 보존한다.

## 2026-11-24 투사체 그림 반영

[투사체 그림 구분](docs/native_투사체그림.md): 소총수 일반은 원본 sprite/bullet, 총잡이 일반은 sprite/gunner_bullet을 사용한다. 일반/스킬/궁 종류는 공식 쿨다운 기반 추정이며 미확정은 팀색 빛이다. 형식3 별도 캐시를 우선 읽는다.

## 2026-11-24 전투 UI 반영

[전투 UI](docs/native_전투UI.md): 공식 읽기 값의 킬/보유 골드 차이·타워·부활, 킬과 도움 초상, 팀 패널의 레벨/HP·보호막/쿨다운/KDA/원본 아이템, 거리별 머리 위 정보와 미니맵을 추가했다. viewer.toml의 ui_* 여섯 항목으로 표시를 정한다. 조작 규칙은 유지했다.

현재 추가 수정은 [UI 배치 수정](docs/native_UI배치수정.md)이다. 선수 패널을 테이블 밖으로 옮기고 미니맵·킬 피드·쿨다운 칸·골드 글자를 조정했다. 미니언·타워는 종류/팀별 유일한 원본 투사체 태그로 표시한다. 조작은 유지하며 실기기는 미검증이다.

[이펙트2 작은 시연](docs/이펙트2_작은시연.md)은 후보 실행 파일의 `--effect-demo-compare`로 생성한다. 원본 자산·정적 시간식에 통제 입력을 넣은3종 시연이며 실제 경기 이펙트 이벤트 연결은 미검증이다. 기본 UI 배치 실행 파일은 유지한다. `_tmp/shots/effect_demo_3d.gif`와 `effect_demo_contact.png` 참조.

현재 기본 실행 파일은 [UI 후속 수정](docs/native_UI후속수정.md)까지 반영한 SHA256 `cefab814487080cce662ae38abf787f6d78f43625bb452c97bfe4bbc411006c6`이다. 실제 이펙트 입력 조사는 사용자 지시로1a에서 중단했다. 확정 근거·실패·빌드/실행 절차·프로세스 상태는 [인계 문서](docs/이펙트연결_인계.md)에 있다.1b 이후와 실제 경기 연결은 미착수다.
