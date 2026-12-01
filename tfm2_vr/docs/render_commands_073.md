# 원본 그리기 명령 구조 · 0.7.3 정적 확인

이 문서는 복사 덤프와 설치0.7.3 정본 exe의 명령어/문자열만 읽어 작성했다. 원본 뷰 함수를 실행하거나 Skia/GL을 초기화하지 않았다. 실행 파일 SHA256은629609b59ba96a918fbad40ba7bc5694a31a28f8e9fccf3ec3e7156df4cfd846이다. 구버전memory의주소/오프셋을현행값으로쓰지않았다. DONE의범위검색에서0.7.3헤드리스금지항목은없었으며,구버전임시캔버스재사용금지교훈은그대로지킨다.

## 명령과 버퍼 위치

- 개별명령 소비: **RVA0xf5390**,renderer.rs.c:739~3865의src_engine_backend_skia_renderer_L1251. 프로파일 래퍼0xf26d0(renderer.rs.c:517),전체프레임처리0xfc7e0(:3868)에서호출된다. 이전조사의0xfc7e0는개별명령dispatcher가아니다.
- 원소 크기는 **0xd0=208바이트**,26개의u64다. renderer.rs.c의0xfc7e0함수에서26×len/208증가로순회하고 gunner.rs.c의0x2a50a20함수는memcpy(...,0xD0)로append한뒤24바이트Vec를숨은반환버퍼a1에돌려준다. 구버전문서의“48+208”을총크기로쓰면안된다.
- Vec는capacity+0/pointer+8/length+16이다.0xfc7e0의세번째R8프레임입력에노드별명령맵이있다.맵은+0x68,ctrl pointer+0x78/mask+0x80/items+0x90로조회하며48바이트entry는String24+Vec24다. 명령Vec는entry끝−24.원소는Vec.pointer+208×index다. “GameView+0xe0가전역단일명령버퍼”라고확정할근거는없다. 실제코드는노드이름별Vec와렌더캐시/정렬단계를사용한다.
- 태그는첫u64를signed로봐서음수면high bit를xor한값,양수면Text(tag7)다. 문자열의capacity를niche로쓰므로태그를단순u8로만읽지않는다.0xf540f~0xf5427의명령어로도확인했다.

정적읽기행과태그별payload오프셋은 `_tmp/logs/render_command_layout_073.json`/`render_payload_reads.json`,명령어는 `render_dispatcher_073.asm`이다.변수의원래Rust이름이없는경우아래이름은관측동작설명이다.

| 태그 | 관측 내용 | 주요 payload / layer 오프셋 |
|---|---|---|
|0|사각영역상태|+8원점xy,+16크기xy;원점+크기로영역끝계산|
|1|불투명도상태|+8 f32;초기값1|
|2|Svg|+0x10/18자산ptr/len,위치/색;layer+0x88|
|3|Sprite|아래상세;layer+0x80|
|4|NinePatch|자산/UV/위치/테두리분할;layer+0x88|
|5|텍스처정점목록|자산,+0x28정점ptr/+0x30수,요소stride32;layer+0xa8|
|6|SpriteInstance|자산/인스턴스목록;layer+0x80|
|7|Text|niche문자열/스타일/위치;layer+0xb8|
|8|두색선|RGBA0+8/RGBA1+24/두끝점+40/폭+56;layer+60|
|9|점목록선|점목록ptr+16/수+24/선설정;layer+48|
|10|RoundingBox|색/사각형/rounding/stroke/gradient설정;layer+104|
|11|알파마스크그림|bytes ptr+16/len+24,width,height+48,위치+56/scale+64;layer+68|
|12|Circle|원형/색설정;RGBA+80;layer+108|
|13|원형고리경로|RGBA+8/중심+24/안팎반경+32,+36;layer+48|
|14|FilledPath|경로점/색/변환;layer+100|
|15/16|정렬범위시작|0xfc7e0에서범위/중첩스택에수집,두종류flag0/1|
|17|정렬범위끝|정렬스택범위종료|
|18/19|캔버스저장/복원|개별dispatcher에서Skia상태함수호출|

위layer는소비루프가읽는32비트정렬키오프셋이다.본래Rust타입의이름/정렬키해석은확정하지않고raw bits로보존한다.예를들어12/14의색외세부모양과shaderStyle의중첩항목은정적readmap으로확정한offset/type을opaque로보존하며완전한범용재렌더러를구현한것은아니다.실제시연에사용할Sprite/선의필드는아래범위로분리했다.

## Sprite(tag3) 상세

| 오프셋 | 내용 |
|---|---|
|+0x00|태그/niche|
|+0x08/+0x10/+0x18|자산키capacity/pointer/length|
|+0x20..0x67|선택shader/style72바이트;내부타입은opaque|
|+0x68|UV(u,v,du,dv),f32×4|
|+0x78|dst x/y,f32×2|
|+0x80|layer32비트값|
|+0x84|회전rad|
|+0x88/+0x8c|피벗계수x/y|
|+0x90/+0x91|flip x/y바이트|
|+0x92|샘플링플래그|

renderer.rs.c:1449이후asset조회에+16/+24,UV×실제texture W/H로크기를만드는코드,132/136/140의회전/피벗과144/145/146플래그를확인했다.색은style의color항목과선택셰이더경로를통하므로Sprite공통고정RGBA오프셋을임의로만들지않는다.선(tag8)의폭은디컴파일러가숨긴XMM인자였지만 **RVA0xf5dda의movss xmm1,[rdi+0x38]→0xf5de2 strokeWidth호출**로확인했다.

## 소유권과 수집 경계

명령은자산String/스타일/Vec/참조객체를포함하고원본drop경로가있다.208바이트memcpy만해서반환프레임해제후보관하면포인터가살아있다고보장할수없다.현재단계에서는생성된Vec가살아있을때필요한키/수치/프레임을별도직렬화하거나,확정한개별규칙으로뷰어용명령을새로만드는방식을선택한다.원본Vec를가짜zeroed상태에넣거나원본drop을호스트임의버퍼에호출하지않는다.
