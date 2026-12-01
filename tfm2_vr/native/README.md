# 네이티브 OpenXR/D3D11 큐브 시험

PC Link 전용 Rust 진단 프로그램이다. **사용자가 Quest3 Link에서 잘 보인다고 확인했다.** 로그 native_cube_20261124_064924_154_40856.log에서 세션 생성약86ms·약1.9초 FOCUSED·약119fps를 확인했다. Codex가 직접 실행한 것은 세션 없는 오프스크린/probe뿐이다. 현재 경기 뷰어는 [VIEWER_README.md](VIEWER_README.md)를 참고한다. 큐브는 게임 데이터와 브라우저를 사용하지 않는다.

사용자는 헤드셋을 착용하고 PC Link를 준비한 다음 이 폴더의 **run_cube.bat를 더블클릭**한다. 밝은 하늘색, 격자 바닥, 정면 약1.4m의 빨강·초록·파랑 큐브가 대상이다. 최초 유효한 스테레오 프레임 제출 후60초에 정상 종료를 요청한다. Ctrl+C도 정상 종료를 요청한다. 배치 창은 종료 코드와 로그 위치를 표시한 채 키 입력을 기다린다.

## 모드와 실행 파일

- `target/release/tfm2_vr_cube.exe --session`: 사용자 실기기 시험 전용. Codex는 실행하지 않았다.
- `target/release/tfm2_vr_cube.exe --probe`: OpenXR 인스턴스 생성·런타임 이름/버전 조회 후 해제. 세션·스왑체인·프레임을 만들지 않는다.
- `target/release/tfm2_vr_cube.exe --offscreen`: D3D11 오프스크린 PNG만 생성. OpenXR 인스턴스나 세션을 만들지 않는다.
- 인자가 없으면 사용법만 출력한다. 실제 세션을 자동 시작하지 않는다.

로그는 프로젝트 `_tmp/logs/native_cube_<UTC시각>_<PID>.log`, 그림은 `_tmp/shots/native_cube_offscreen.png`다. UTC시각은 한국시각보다9시간 이르다. 다른 작업 디렉터리에서 실행해도 프로젝트 안의 같은 위치에 저장한다.

## 구현

OpenXR0.22.0과 windows0.61.3을 고정하고 Cargo.lock을 보관했다. 이미 설치된 SteamVR의 `C:/Program Files (x86)/Steam/steamapps/common/SteamVR/bin/win64/openxr_loader.dll`을 절대 경로로 불러온다. 이 로더가 현재 활성 런타임을 선택한다. probe에서는 Oculus1.208.0을 확인했다. SteamVR 프로그램을 실행하거나 활성 런타임을 바꾸지 않는다. 로더DLL을 복사/배포하지 않는다.

세션 모드는 xrGetD3D11GraphicsRequirementsKHR가 반환한 LUID와 최소 기능수준으로 DXGI 어댑터를 선택한다. LUID가 없으면 다른 장치로 대체하지 않고 이유를 기록한다. 요구 어댑터/기능수준의 의미는 [Khronos 문서](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrGraphicsRequirementsD3D11KHR.html)에 따른다.

좌우 별도 스왑체인의 projection layer를 제출한다. Runtime의 시야각과 눈 pose로 RH 투영/뷰 행렬을 만들며 D3D 깊이는 near0/far1이다. [D3D11 OpenXR 좌표 규칙](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSwapchainImageD3D11KHR.html) 참조. 최초 유효 양안 위치의 중심과 수평 방향으로 큐브를 정면1.4m에 배치하고 이후 공간에 고정한다. STAGE가 있으면 실제바닥 기준, 없으면 LOCAL의 첫눈높이 아래1.6m를 바닥으로 추정한다. 컨트롤러 입력은 없다.

임시 픽셀 셰이더/정점 셰이더는 시스템 D3DCompile로 컴파일하며 같은 정점702개와 Draw::render를 XR/오프스크린에서 공유한다. 렌더타깃뷰의 형식을 명시하여 typeless 텍스처도 처리한다. 깊이 버퍼를 사용하고 런타임 이미지 포인터는 소유권 없이 빌린다. RTV/DSV를 스왑체인보다 먼저 해제한다.

헤드셋이 없으면 xrGetSystem을 재조회하며 최대120초 기다린다. 세션 READY도 기다리며 콘솔 상태를 표시한다. 각 OpenXR 호출의 시작/종료·소요시간, 상태 전이, 최초 WaitFrame/BeginFrame/EndFrame UTC, HRESULT를 기록한다. 5초 독립 진단은 주 스레드가 런타임 호출 안에 멈춰도 프레임 수·shouldRender·현재 단계·최근 HRESULT를 출력한다. Ctrl+C와 자동 타이머는 xrRequestExitSession을 요청하고 STOPPING에서 xrEndSession/자원해제를 수행한다. 런타임 자체가 호출에서 반환하지 않는 상황의 완전한 종료는 실기기 미검증이다. 호출 시작 로그와 독립 진단으로 어느 지점에 멈췄는지 구분한다.

## 이번 검증

- 릴리스 빌드 통과: `_tmp/logs/native_build.txt`.
- 비대칭 시야각/near0·far1/눈 pose 역행렬/첫눈 위치 정면배치/60·120초 경계의 순수 단위검사4개 통과: `native_tests.txt`. OpenXR 세션을 만들지 않는다.
- D3D11 typeless 오프스크린 텍스처에 같은 렌더 함수를 실행해1280×900 PNG 저장, 세 큐브·하늘·격자 육안 확인. HRESULT0, `native_offscreen_run.txt`.
- `--probe` 결과 Oculus1.208.0/D3D11지원, 세션 없음, 정상 종료: `native_probe_run.txt`.
- 그림 색상·크기·실행파일 SHA256 검증: `native_validation.json`.

실기기 표시는 사용자 확인이다. 첫 표시약9초 뒤 STOPPING으로 끝나60초 자동 종료와Ctrl+C의 실제 동작은 아직 미검증이다. 중도 STOPPING 원인은 헤드셋 벗음/종료로 추정하며 미확정이다.

## 다시 빌드

프로그램을 설치하지 않는다. 현재 PC의 기존 Rust 도구를 사용하며 내려받기는 crates.io 크레이트뿐이다. 출력은 native/target이다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File native/build.ps1
```

프로젝트 루트에서 순수 검사와 산출물 확인:

```powershell
$env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'native/target'
& "$env:USERPROFILE/.cargo/bin/cargo.exe" test --release --locked --manifest-path native/Cargo.toml
python tools/verify_native_artifacts.py
```

rustfmt 구성요소는 현재 도구체인에 없으며 설치하지 않았다. 드라이버·Meta·장치·OpenXR 설정·게임 파일은 변경하지 않는다.
