# XR 어댑터 전환 사전 준비

**폐기된 방식이다.** 15:25 실기기 실패 보고로 사전 준비와 자동새로고침을 제거했다. ‘다른 어댑터를 사용했다’는 해석도 정정한다. 현재 동작은 [명시적인 PC Link 시도](xr_PCLink_명시시도.md)에 있다. 아래는 이전 시도의 기록이다.

2026-11-24 15:12 우편함 지시에 따른 수정이다. 수정 후 실기기는 미검증이다.

## 근거와 판단

로컬 진단의 client `0a72c8d0-0ac5-4565-baa2-37f2714affc8`은 06:07:26Z에 세션을 요청했고 06:07:59Z에 생성했다. 직후 `make_xr_compatible_start`에서 InvalidStateError와 컨텍스트 손실이 발생하고 세션을 종료했다. 06:08:00Z에 컨텍스트가 복원됐다. 요청 옵션은 true였지만 실제 WebGL 속성의 xrCompatible은 false였다.

Claude가 전달한 같은 시각의 GPU 프로세스 재시작, 어댑터 LUID `0,75262`, 두 개의 RTX 3060 Ti LUID 관측은 헤드셋 어댑터 전환과 컨텍스트 손실의 관련 근거다. 코드에서 직접 확인한 것은 위 이벤트 순서이며, 14:37 검은 화면도 같은 원인이라는 판단은 추정이다. 드라이버·가상 모니터·Meta 설정·사용자 Chrome은 변경하지 않았다.

## 현재 동작

최소 시험 페이지와 실제 뷰어는 주 WebGL 컨텍스트 생성 전에 지원 여부를 최대120초 확인한다. 지원하면 8×8 임시 WebGL2 컨텍스트에서만 makeXRCompatible을 호출한다. 거절·오류·손실·복원을 기록하고, 최소750ms 안정 대기 및 손실 시 최대5초 복원 대기 후 임시 컨텍스트를 해제한다. 주 컨텍스트는 xrCompatible:true로 새로 만든다.

VR 버튼은 자산 준비, 사전 준비 수행, 실제 주 컨텍스트의 xrCompatible=true를 모두 만족해야 켜진다. false면 이유와 ‘VR 준비 다시 하기’를 표시한다. 자동 새로고침은 탭의 sessionStorage에서1회로 제한하며 사용자의 수동 준비 버튼은 다시 시도할 수 있다.

진입 클릭에서는 사전 비동기 작업 없이 requestSession을 직접 호출한다. 세션 생성 뒤 makeXRCompatible은 호출하지 않는다. 주 속성을 다시 검사하고 기록한 뒤 three의 setSession을 호출한다. three는 생성 시 확보한 호환 속성이 true면 자체 makeXRCompatible 호출을 생략한다. 세션 생성과 렌더러 연결의120초 제한은 유지했다.

나중에 헤드셋을 연결하거나 ‘헤드셋 다시 확인’을 누르면 지원 상태를 조회한 뒤 새로고침하여 사전 준비부터 수행한다. 진입 중 컨텍스트 손실은 세션 종료로 정리하며 복원 후 ‘한 번 더 눌러 주세요’를 표시한다. 종료 Promise와 종료 완료 세션을 기억해 중복 종료를 막는다.

## 검증 범위

`tools/verify_xr_adapter.mjs`에서 임시 컨텍스트에 실제 WEBGL_lose_context 손실·복원을 강제하고 최소 페이지/뷰어의 다음 XR 진입을 확인했다. 본 세션 손실·복원 후 재진입도 확인했다. 모든 makeXRCompatible 호출은 임시 컨텍스트에서만 발생했고 GL 오류와 페이지 오류는0이었다. 주 컨텍스트의 호환 속성을 false로 유지한 시험은 VR 진입 차단·수동 준비 버튼 표시·자동 새로고침 정확히1회를 확인했다.

헤드리스 IWER는 native XR 호환 상태를 변경하지 않으므로 시험 전용 `tools/xr_emulation.mjs`가 호환 속성과 어댑터 준비 상태를 모델링한다. 제품 페이지에는 이 코드가 주입되지 않으며 실제 속성을 검사한다. 실제 GPU 프로세스 전환을 재현한 시험으로 해석하면 안 된다. 손실 시 IWER 자체 화면 지우기가 null COLOR_CLEAR_VALUE를 읽는 예외를 두 번 관측하여 같은 전체 검사를 중단하고, IWER의 frameClearEnabled만 시험에서 끄고 three의 화면 지우기를 사용했다.

기록은 `_tmp/logs/xr_adapter_validation.json`, 캡처는 `_tmp/shots/xr_adapter_recovered_minimal.png`, `xr_adapter_recovered_viewer.png`, `xr_adapter_retry.png`, `xr_adapter_reload_once.png`다. 기존 XR 진입·A 재배치·실패 정리·로딩 게이트·컨텍스트 복원과 일반 화면 검사도 다시 수행했다. 지연 검사는35초에도 요청 유지,46505ms 뒤 세션 생성·38프레임·GL오류0·종료를 확인했다. 설정한40초 요청 지연 외에 IWER 내부 지원조회6.5초가 더해진 값이다. devicechange와 명시적 재확인 후 새 클라이언트로 새로고침되는 것도 확인했다. `_tmp/logs/xr_wait_regression.json` 참조.

지형은 정면/좌우60도/위쪽 행렬 불변·321draw calls·29188삼각형, 벽 가림 픽셀 차329·부쉬 안 챔피언 표시·XR 이동에서 지형/인스턴스 행렬 불변·GL오류0을 다시 확인했다. `_tmp/logs/terrain_browser.json`, `terrain_details.json` 참조. 수정 후 헤드셋 확인은 사용자 실기기 시험이 필요하다.
