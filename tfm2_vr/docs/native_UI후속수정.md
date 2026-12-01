# 이펙트 연결 전 UI 후속 수정 · 2026-11-24

선수 패널은 수평 회전만 맞추던 방식에서 카메라의 시선 평면과 평행한 방향으로 바꿨다. 피치와 롤도 포함해 정면·좌우60도에서 안쪽으로 꺾이는 원근 형태를 없앴다. 회전된 패널의 가로·세로 축으로 네 모서리의 실제 범위를 계산하므로 테이블 외곽18cm/상판 위3cm 여백을 유지한다. 이동·회전·0.5~3배 확대8개 상태와 순수 기하 검사에서 확인했다.

미니맵은 가로0.4→0.8m, 세로0.34→0.68m로 각각2배이며 점 크기와 좌표도 같은 비율로 바꿨다. 중심은 테이블 앞1.50m로 옮겨 가까운 변과 테이블의8cm 간격을 유지한다.

HUD 아래의 파랑·빨강 얇은 선은 내용이 없는 HUD 사각형이 텍스처320행까지 그려지면서 바로 다음 선수 패널의 첫 테두리 행을 샘플링한 누출이었다. HUD를 실제 내용 높이로 자르고 같은 비율로 기하 높이·중심도 맞춰 글자의 크기와 상단 위치를 유지했다. 초기 조작 안내 두 줄과 조절 중 표시 기능은 유지한다. 동일 구간의 배경 외 픽셀은 수정 전374개→수정 후0개다. 비교 화면은 `_tmp/shots/native_ui_finish_hud_bleed_compare.png`다.

31개 검사, 지정9시점·8개 변환, 전체 HUD 캔버스의 동기 전체/비동기 부분 업로드3사례 픽셀 차이0을 확인했다. 별도 두 눈2285×2464/MSAA4/비동기 HUD의25.001초3000프레임은119.993fps, CPU평균0.729ms·구간 p95최대2.003ms, GPU draw+resolve평균0.987ms, CPU8.33ms 초과3프레임이었다. 실제 OpenXR와 이번 수정본의 실기기는 미검증이다. 입력·잡기·XR·설정·데스크톱5개 파일의 해시는 유지됐다.

검증 실행 파일 SHA256은 `cefab814487080cce662ae38abf787f6d78f43625bb452c97bfe4bbc411006c6`이다. 근거는 `_tmp/logs/native_ui_finish_final.json`, `native_ui_finish_capture.json`, `native_ui_finish_hud_validation.json`, `native_perf_ui_finish25.json`이다. 캡처는 `_tmp/shots/native_ui_finish_t24600_front.png`, `native_ui_finish_t1800_left60.png`, `native_ui_finish_t24600_right60.png`, `native_ui_finish_yaw90_scale100.png`, `native_ui_finish_yaw0_scale300.png` 등을 참조한다. 전체 배치 캡처는 기존 진단 거리5.4m이며 실제 기본 카메라와 조작은 바꾸지 않았다.

재현은 후보의 `--ui-finish-compare`, `--ui-finish-hud-validate`, 별도25초 부하 기록 후 `tools/verify_ui_finish.py`다. 이펙트 연결 조사 전에 표시 수정만 마쳤으며, 실제 이펙트 입력을 확인하기 위한 게임 객체의 메모리 읽기·형식5 작업은 다음 단계다.
