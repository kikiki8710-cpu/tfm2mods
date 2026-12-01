# XR 검은 화면 대응 · 2026-11-24

사용자 보고: Quest 3 + Meta Link + PC Chrome 157에서 검은 화면. 전달받은 Meta 로그에서는 세션 READY 뒤 약22초 후 swapchain 생성, 이후 FOCUSED가 관찰됐다. **기존 공백과 검은 화면의 실제 원인은 아직 확정하지 않았다.** 드라이버·Link·헤드셋·사용자 Chrome은 조작하지 않았다.

수정 사항:

- XR용 WebGL2 컨텍스트를 명시적으로 요청하고, 브라우저가 호환 표시를 주지 않으면 makeXRCompatible 진행 시각을 기록한다.
- 자산 준비 전에는 진입 버튼을 차단한다. 준비 전 3D HUD에도 불러오는 중 표시를 그린다.
- 세션 생성/렌더러 연결 실패·시간 초과 시 생성된 세션을 end하고 PC 화면에 원문 이유를 표시한다.
- 프레임 시간은 0~0.1초로 제한하고 NaN·시간 역행·세션 전환에서 기준 시계를 초기화한다. HUD에도 유한값 방어를 넣었다.
- VR에서는 밝은 하늘색 배경과 격자 바닥이 모든 방향에서 보인다.
- 첫 유효 local-floor 포즈의 수평 방향만 읽어 테이블을 정면1.4m에 둔다. A/X의 누름 시작에서 다시 배치한다. 유닛 빌보드는 회전된 맵의 로컬 좌표계에서 카메라를 향한다.
- contextlost에서 세션 종료, contextrestored에서 재진입 가능 상태 복원을 처리한다.
- 정적 응답은 no-store다. 로그는 POST /api/xr-log로 받아 `_tmp/logs/xr_client.ndjson`에 기록한다. 127.0.0.1 전용, 요청16KB·누적5MiB 상한, 같은 로컬 출처만 허용한다.

로그에는 페이지/버튼, 지원 확인, 세션 요청·생성, 호환 전환, setSession 시작·결과, 첫 XR 프레임과 첫 유효 포즈, visibility, 재배치, 오류·종료, 컨텍스트 손실/복원이 들어간다. XR 실행 중 5초마다 프레임·유효 포즈 수, 포즈, draw call, GL 오류를 남긴다. 각 페이지의 client ID로 시도별 로그를 나눌 수 있다.

최소 시험: **http://127.0.0.1:8793/viewer/xrtest.html**. 게임 자산 없이 하늘·격자·색 큐브·글자만 그린다. 여기서도 보이지 않으면 Chrome/Link와 페이지 진입 경로를 계속 구분해 조사할 수 있다. 여기서 보인다는 사실만으로 전체 Link 구성이 항상 정상이라고 단정하지 않는다.

## 이번 세션에서 확인한 것

IWER 2.8.0을 정확히 고정하고 전용 headless Chrome 157.0.8103.79에서 실제 requestSession → XR 프레임 → end를 실행했다. 에뮬레이터는 시험 브라우저에만 주입하며 실제 사용자 페이지는 native XR를 사용한다. 초기화와 입력 API는 [IWER 시작 문서](https://meta-quest.github.io/immersive-web-emulation-runtime/getting-started.html), [컨트롤러 API](https://meta-quest.github.io/immersive-web-emulation-runtime/api/xr-controller.html)를 확인했다. 현재 버전은 native XR가 있으면 기본 설치를 생략하므로 headless 시험에서만 forceInstall을 명시한다(설치 패키지 XRDeviceBase.js 근거).

`_tmp/logs/xr_emulator_validation.json`:

- 최소 페이지: 첫5초1196프레임, GL 오류0, 색 큐브·문자 스테레오 캡처, A 재배치와 종료 확인.
- 실제 뷰어: 첫5초733프레임, GL 오류0, yaw60도·이동 포즈에서 테이블 정면1.4m 배치 및 A 재배치, HUD 유한값, 종료 확인. 이 수치는 에뮬레이터의 프레임 수이며 실기기 성능값이 아니다.
- setSession 강제 실패의 세션 종료·오류 표시, 로딩 중 진입 차단·HUD, 음수 시간값 방어, 실제 WebGL 컨텍스트 손실 시 세션 종료와 복원 확인.
- HTTP 요청 초과413, no-store, 별도 시험 파일의 누적 로그 상한 확인.

캡처: `_tmp/shots/xr_minimal_session.png`, `xr_minimal_recenter.png`, `xr_viewer_session.png`, `xr_viewer_recenter.png`, `xr_failure_cleanup.png`, `xr_loading_gate.png`, `xr_context_lost.png`, `xr_context_restored.png`.

**수정 후 Quest 3 실기기 재확인은 미검증이다.** 새 진단 기록이 쌓이면 이전22초 공백이 세션 생성·WebGL 호환 전환·setSession·첫 포즈 중 어디에 해당하는지 확인할 수 있다.
