# 네이티브 뷰어 구조

```mermaid
flowchart LR
  A[로컬 저장 경기와 원본 자산] --> B[자료 준비 스레드]
  B --> C[Arc dyn FrameSource]
  B --> D[프레임 아틀라스와 고정 지형]
  C --> E[보간과 동작 및 중심 기준점]
  D --> F[D3D11 인스턴싱]
  E --> F
  G[컨트롤러 및 자체 창 입력] --> E
  F --> H[OpenXR 양안]
  F --> I[DXGI 일반 창]
  F --> J[오프스크린 PNG]
```

`native/src/viewer/source.rs`는 자료 계약이다. `Manifest`, `EntityMeta`, `Frame`, `MatchResult`, `EntityRow`를 렌더러와 분리했다. EntityRow의 순서는 id/x/y/hp/max/team/alive/level/shield이며 선수별 공격 쿨다운도 보존한다. 좌표는 현재 맵 정수 범위를 정확히 나타내는f64로 읽어 보간하고 GPU 행렬에서f32로 변환한다. 원본 정수 값과 실제 발 위치는 브라우저와 별도로 대조했다.

`FrameSource`는 manifest/pair/frame/max_id를 제공하는 읽기 전용 Send+Sync 경계다. Scene은 구체 SavedMatch 대신 `Arc<dyn FrameSource>`를 가진다. 현재 구현은 전체 gzip69청크를 로더 스레드에서 읽고40988개 연속 프레임을 검증한 SavedMatch뿐이다. 이후 게임 모드가 만든 불변 스냅샷/프레임 창을 이 경계에 전달할 수 있다. 실시간 전송·IPC·게임 모드 자체는 구현하지 않았다. 실시간의 종료시간/탐색 정책도 그때 별도로 정해야 한다.

`assets.rs`는 필요한 원본 셀만 읽어6페이지 아틀라스 배열로 묶는다. `visual_assets.rs`에서 ~~로딩 중 실제 불투명 발 바닥을 구하고 동작별 고정 피벗/공통 캔버스로 정렬한다.~~ → 원본 프레임의 캔버스 중심에 맞추고 바닥선은 스프라이트당 하나만 쓴다(2026-11-25, `중심고정_몬스터공격.md`). 벽 옆면은 원본 앞면 조각의 어두운 윤곽선을 제거해 타일로 연결한다. 생성 재질은 선택 사항이고 없으면 이 원본 타일을 쓴다. 바닥/그림자 레이어는 원본의(0,96,1280,1088)만 잘라 폭2.4m·깊이2.04m로 놓고 테이블도2.52×2.16m로 줄였다. 원본 경기 좌표는 그대로다. `geometry.rs`는 고정 메시와 인스턴스 자료, `scene.rs`는 재생 상태·보간·추정 동작·사체·체력·HUD 배치, `facing.rs`는 공통 기울임 설정을 맡는다. `gpu.rs`는 파일을 읽지 않고 이미 준비된 자료만 업로드한다.

`xrflow.rs`는 런타임 요구 LUID의 D3D11 장치, 세션, 양안 스왑체인을 만든다. 머리 중심으로 Scene을 한 번 갱신한 뒤 같은 인스턴스 변환을 양안에 재사용한다. STOPPING은 앱 종료 요청이 없으면 EndAndWait이며 READY에서 다시 begin한다. EXITING/손실의 새 세션에서도 재생 위치/배속/상대 높이/크기를 유지한다. 컨트롤러는 `input.rs`, 자체 HWND는 `window.rs`, 일반 창은 `desktop.rs`다. 다른 프로세스나 창을 조작하지 않는다.

`hud.rs`는 메모리 GDI DC와 맑은 고딕으로 한글 HUD 텍스처를 만든다. 점수/시간/원본 도트 머리 초상/체력 막대가 기본이고 안내10초·조절값2초가 지나면 투명한 부분으로 접는다. 체력바 방향은 테이블 역회전을 적용한 머리 회전으로 정해 화면 수평을 유지한다. 사용자 화면을 캡처하거나 폰트를 설치하지 않는다. `perf.rs`는 GPU query와 현재 프로세스의 메모리를 읽는다. 프레임 버퍼/작업 벡터/인스턴스 용량은 준비 후 재사용하며 지속적인 파일 읽기는 없다. `capture.rs`/`validation.rs`/`visual_validation.rs`는 세션 없는 검증 전용이다.

현재 파일 루트는 이 로컬 프로젝트와 준비된 `_cache`다. 향후 공개판은 설치본에서 적법하게 자산을 준비하는 절차와 데이터/로더 경로 설정, 별도 배포 검토가 필요하다. 현재 시제품 자체를 공개 패키지로 취급하지 않는다.

투사체1단계는 Frame의기본값 있는projectiles/projectileCount와FrameSource.max_projectiles를추가해v1/v2를함께읽는다. `projectiles.rs`의Tracker는핸들/시전자/팀/종료/거리로연속성을확인하고재사용/탐색시기준시간을초기화한다. `assets.rs`는추가원본 `_cache/effects/manifest.json`과시전자투사체태그를준비하고Scene은한개의quad인스턴스배치로표시한다. 머리중심평면에진행방향을투영하며높이/태그선택은추정이다. 투사체배치1회추가로한눈최대16draw,손점까지17회다. 세션없는진단은 `projectile_capture.rs`,데이터계약은 [v2](data_format.md)다.

2026-11-24 화질·잡기 갱신: 위6페이지 아틀라스 설명은 이전1차 구조다. 현재는 셀별 독립 슬라이스의128/256/2048 배열3개와 셀별 선형 프리멀티 mip(`mips.rs`)을 사용한다. gpu.rs는 픽셀경계 보간/이방성16x/4x MSAA·공유color/depth resolve와 화면 최소 선 두께를 처리한다. `settings.rs`가 viewer.toml을 읽고 런타임 최대 크기 안에서 render_scale을 적용한다. `manipulation.rs`는 렌더러/OpenXR와 분리된 잡기 상태 기계와 안전 범위, `input.rs`는 손 action space/진동/스틱 연결이다. 손과 HUD는 테이블 world 역변환으로 세계 위치를 유지한다. `quality_capture.rs`는 세션 없는 눈 크기 비교/1.5mm 연속/4방향 회전/양안 상당 비용 검사다. [세부 설정과 검증](native_화질과잡기.md) 참조.

## 2026-11-24 성능 비교 반영

성능 경계: `hud_stream.rs`가 메모리 GDI 준비 전용 스레드와 최신 요청 슬롯/유한 프레임 채널/재사용 버퍼를 관리한다. D3D 호출은 렌더 스레드에서 변경 rect만 전송한다. `profile.rs`는20개 단계와 최대256개 구간을 보관한다. `--headset-pair`는 사용자 FOV/눈 크기의 두 눈 오프스크린 대조이며 OpenXR 세션을 만들지 않는다.

## 2026-11-24 지형 윗면 반영

지형 경계: `terrain_closed`는 브라우저 캐시와 분리된1px 닫힌 지형이다. `Assets.bush_cells`가 원본 픽셀→수풀 조각을 매핑하고 `Scene.bush_occupied`가 보간된 실제 유닛 발 좌표로 점유를 갱신한다. `Gpu.update_bush`는 상태가 달라질 때만1KB 상수를 보낸다. 정적 수풀 메시는 한 top/side 배치로 유지하며 조각별 draw를 추가하지 않는다.

## 2026-11-24 투사체 그림 반영

형식3 투사체 경계: Frame은 공식4종 cooldowns 및 별도 projectileKinds 추정 근거를 보존한다. Tracker는 현재 프레임의 handle+caster 근거를 Flight에 전달하여 탐색 후에도 동일 종류를 선택한다. Assets는 시전자+팀+category별 그림을 준비하며 category0은 그림을 고르지 않는다. 생성 시점·높이·동작 시간은 기존 추정 제한이 남는다.

## 2026-11-24 전투 UI 반영

전투 UI 경계: Frame.ui는 공식16열 선수 상태/8열 CC/이번 프레임의 새 킬과 목표 전환을 보존한다. Manifest.itemSets를 Assets의 고정 아이콘 인덱스로 변환한다. SavedMatch는 최근 사건 조회용 타임라인을 로딩 때 만든다. Scene의 고정 카드·피드 내용은 HUD 준비 스레드로 복사하며 전투 상태를 바꾸지 않는다. combat_hud.rs는 메모리 GDI/원본 아이콘, combat_scene.rs는 테이블 부착 패널·공유HUD 영역·머리위 LOD·원본바닥 미니맵을 담당한다. GPU의 고정5배치를 갱신하며 프레임 중 파일은 읽지 않는다.
