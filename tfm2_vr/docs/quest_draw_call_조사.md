# 퀘스트 직접 접속 전 draw call 감소 조사

조사만 수행했다. 퀘스트 접속·서버 외부노출·HTTPS·실기기 접근과 렌더링 최적화 구현은 하지 않았다.

## 현재 비용

`node tools/inspect_draw_calls.mjs`로 동일24000틱·일반 화면을 측정했다. 실제321draw calls/29188삼각형, 유닛73개·원본시트17종이며 페이지 로드의 makeXRCompatible 호출은0이다. `_tmp/logs/draw_call_study.json`에 객체 분류를 남겼다. 아래 추정합도321로 실제계수와 일치하지만 다른틱/카메라의 비용은 달라진다.

| 분류 | 보이는 객체 | draw call |
|---|---:|---:|
| 체력 막대 배경/전경 |146|146|
| 유닛 도트 |73|73|
| 발밑 그림자 |73|73|
| 선택 링 |7|14|
| 고정 지형 |6|8|
| 배경·테이블 |7|7|

주 병목 후보는 지형보다 엔티티별 부속물이다. 지형은 이미 바위102개/나무가지 인스턴싱을 포함해6객체다. 원본 도트는 유닛별Texture clone의 offset/repeat로 애니메이션을 고르고 각자PlaneGeometry/Material을 만든다. 같은맵을 단순 합치면 프레임별UV가 사라진다.

## 우선순위와 예상

1. 체력 막대를 인스턴싱한 사각형 한장으로 합친다. 인스턴스별 체력비율·팀색·크기를 받아 fragment에서 배경/전경을 그리면146→1call을 목표로 할 수 있다. 가림과 빌보드방향은 유지해야 한다.
2. 그림자73개를 같은 원/사각형 geometry와 material의 InstancedMesh로 합친다. 위치/크기만 인스턴스 행렬로 갱신하면73→1call 후보가 된다. 반투명 겹침/깊이 순서는 비교해야 한다.
3. 선택 링은 인스턴스색으로 팀을 구분하고 한 묶음으로 합친다. 평평한 링의 transparent+DoubleSide가 현재2pass이므로 forceSinglePass 또는 FrontSide를 검토하면14→1~2call 후보가 된다. 부쉬 옆면은 입체 투명 겹침이 있으므로 같은 변경을 일괄 적용하면 안 된다. double-sided transparent의2pass와 forceSinglePass 동작은 [three Material 문서](https://threejs.org/docs/pages/Material.html#forceSinglePass)에 명시돼 있다.
4. 유닛 도트는 원본 시트17종별 InstancedMesh와 인스턴스 UV offset/scale 속성으로 묶는다. 빌보드 회전/뒤기울임/좌우반전/사망색/프레임 크기·앵커를 모두 속성으로 전달해야 한다. 73→최대17call 후보지만 포탑/넥서스 등 다른재질·가림 조건으로 더 나뉠 수 있다. 시트별 batching 후에도 그림을 nearest와 alphaTest로 표시한다. 같은 geometry/material의 반복물을 합치는 목적은 [InstancedMesh 공식 문서](https://threejs.org/docs/pages/InstancedMesh.html)에 부합한다.

현재 시점에서 모두 적용될 경우 일반 화면 약35~50calls는 산술 목표이며 측정결과가 아니다. XR은 양안 렌더링·시야별 가림으로 호출이 달라진다. Quest3의 프레임율을 이PC headless 결과로 보장할 수 없다. BatchedMesh는 같은재질의 서로다른geometry를 묶는 대안이지만, 이뷰어의 반복사각형에는 InstancedMesh가 우선이다. [BatchedMesh 공식 문서](https://threejs.org/docs/pages/BatchedMesh.html) 참조. 실제 배포판0.180.0의 구현도 node_modules/three/src에서 확인했다.

## 향후 검증 항목

승인 후 구현한다면 기존24000틱 정면/좌우60도/위쪽·벽가림 픽셀·부쉬 안 챔피언·빌보드방향·체력비율·공격/사망·끝점수26:7을 비교하고 호출수와CPU/GPU 프레임 시간을 함께 측정한다. 현재 nearEnemy의 엔티티별 전체순회, 누적Avatar 객체, 동적UV/행렬 업로드도 모바일 CPU 비용 후보다. 투명그림자의 겹침과 양안에서의 정렬, 인스턴스 바운딩 영역 갱신을 별도로 확인해야 한다.
