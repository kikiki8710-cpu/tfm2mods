# UI 배치 수정 · 2026-11-24

선수 패널은 테이블의 시선 방향 지지 경계 바깥18cm에 놓고 하단을 상판보다3cm 높였다. 양쪽을 같은 수평 방향으로 세워 개별 안쪽 회전을 없앴다. 패널 중심까지의 거리에 맞춰 폭을 정하며 테이블 이동·회전·확대 뒤에도 네 모서리의 경계 여백을 계산한다. 입력과 잡기 동작은 바꾸지 않았다. 미니맵의 가까운 변은 테이블 앞 가장자리보다8cm 바깥이다.

킬 로그는 실제 사건의 가로 폭과 유효 행수만 사용하고 상단 HUD 바로 위2cm에 붙였다. 빈 피드는 그리지 않는다. 선수 쿨다운은 작은 테두리 칸으로 표시한다. 준비된 칸은 밝게, 대기 중에는 어두운 칸과 남은 초를 표시한다. 명칭은 원본 `ko.stat.skill1/skill2/ult`의 ‘기술 1 / 기술 2 / 궁극기’다. 표시 슬롯은 이번 경기 전체에서 공식 API의 양수 쿨다운을 관측한 슬롯으로 제한한다. 소총수·총잡이의 첫 API 슬롯은 항상0이므로 숨긴다. 이것은 관측 기반 표시 정책이며 능력 자체가 없다는 증명은 아니다. 원본 info_sheet의 필드 이름만으로 공식 API 슬롯을 대응시키지 않는다.

패널 최소24px 글자와 골드 차40px 글자의 기준 각크기를 캡처 시점에서 각각1.031도, 최소1.047도로 확인했다. 이는 패널 중심 거리/해당 글자 영역 기준이며 실제 헤드셋 렌즈 가독성은 미검증이다. 기본 HUD 크기와 사용자 조작은 유지했다.

미니언·타워의 미확정 투사체는 시전자 종류와 팀에 해당하는 원본 투사체 태그가 하나뿐이면 그 그림을 사용한다. 미니언은 `UI_aseprite/minion`의 `blue_projectile/red_projectile`, 타워는 팀별 `ingame/blue_tower`, `ingame/red_tower`의 `attack_projectile`다. 데이터의 category=0은 그대로 두고 표시 단계에서만 적용한다. 공식 투사체 타입을 직접 확인한 것과는 근거 수준이 다르다. 미확정 챔피언 투사체는 기존 팀색 빛을 유지한다. 실제 기록에서 양 팀 미니언658틱·파랑 타워1183틱·빨강 타워1524틱, 챔피언3492틱을 캡처했다.

검증은 큐브4개와 뷰어25개 총29개 검사, 정면/좌우60도×3시각9장, 이동·회전·0.5~3배8개 상태, 공식 수치90개 선수 카드, NPC5사례, 전체 HUD 캔버스의 동기 전체/비동기 부분 업로드3사례다. GPU 픽셀 차이는 모두0이다. 전체 배치를 보는 캡처는 거리5.4m/FOV70의 별도 진단 카메라다. 이전 C 전체 캡처의 거리3.7m와 직접 같은 투영 비교가 아니며 실제 기본카메라나 OpenXR 시야각을 바꾸지 않았다. 패널은 시야 밖에 놓일 수 있지만 테이블 지형이 아래를 가리지 않도록 했다.

최종 실행 파일 SHA256은 `d7e96989a0193f83e4f6326eed6a7d465232223274db5b2ac026ed230f8143b0`다. 동일 파일의 별도 두 눈 부하 검사는60.009초/7173프레임, 평균119.532fps, CPU평균1.139ms·5초 구간 p95최대4.323ms, GPU draw+resolve평균0.953ms였다. CPU8.33ms 초과62프레임의 지연이 남는다. warm PrivateBytes 증가는102400바이트, 런타임 청크 디코드와 CPU mip 생성은0, atlas 업로드는 초기1회, UI 용량은 고정이었다. 이 검사는600초 장기검사를 대체하지 않으며 이전 C의600초 수치를 이번 수정본 결과로 사용하지 않는다. 실제 OpenXR120fps와 컨트롤러 확인은 사용자 검증 전 미검증이다.

근거는 `_tmp/logs/native_ui_layout_final.json`, `native_ui_layout_capture.json`, `native_ui_layout_npc_art.json`, `native_ui_layout_hud_validation.json`, `ui_layout_cooldown_resources.json`, `native_perf_combat_ui60.json`이다. 화면은 `_tmp/shots/native_ui_layout_t24600_front.png`, `native_ui_layout_t24600_left60.png`, `native_ui_layout_t24600_right60.png`, `native_ui_layout_panel_team0.png`, `native_ui_layout_panel_team1.png`, `native_ui_layout_yaw90_scale100.png`, `native_ui_layout_yaw0_scale300.png` 등을 참조한다.

재현은 `tools/prepare_combat_ui_assets.py` 다음 `tools/prepare_ui_layout_resources.py`로 슬롯 관측·용어를 추가한다. 후보 실행 파일의 `--ui-layout-compare`, `--npc-art-compare`, `--layout-hud-validate`와 `tools/run_native_combat_ui_perf.ps1 -Seconds 60`, `tools/verify_native_ui_layout.py`를 사용한다. 자동 실기기 세션은 시작하지 않는다.
