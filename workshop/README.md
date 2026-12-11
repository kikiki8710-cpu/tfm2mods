# 스팀 창작마당 소개문구 (게임 ~~0.7.2 · 2026-11-11~~ → **0.7.4 · 2026-11-27 갱신** · 영어)

- 항목 폴더마다 `title.txt`(제목) + `description.bbcode.txt`(설명 · Steam BBCode · 이미지 태그 없음).
- 글자 수 = `description.bbcode.txt` 의 문자 수(창작마당 상한 8000). 전부 BOM 없는 UTF-8 · LF · 제어문자 0 · 태그 짝 검사 통과.
- ★0.7.4 갱신(2026-11-27) 경위·올리기 전 주의 = `F:\claude\tfm2\mods_report\_0.7.4_창작마당_준비.md`(문서 워크트리 브랜치 `claude/untitled-session-ff1861`). 아래 표의 출처 칸은 0.7.2 때 것이 섞여 있다.
- 사실 출처 = 아래 표의 파일(경로 약어: `MODS\` = `F:\claude\tfm2mods\` · `REPORT\` = `F:\claude\tfm2\mods_report\` · `GAME\` = 게임 설치 폴더 · `REL\` = `MODS\release\0.7.2\`). 영어 화면 용어는 게임 `ui.i18n`(`F:\claude\tfm2\bundle_unpacked_0826\text\`)·모드 `.i18n`·영어 화면 캡처(`workshop\_tools\raw\`)에서 땄다.

| 항목 | 제목 | 글자 수 | 출처 파일 |
|---|---|---|---|
| `tfm2_level_cap` | Champion Level Cap 18 | 2958 | `MODS\tfm2_level_cap\README.txt` · `REPORT\tfm2_level_cap\01_구조.md` · `REL\tfm2_level_cap.zip`(cfg) |
| `tfm2_champion_exclude` | Champion Additions Control | ~~2458~~ → 2465(0.7.4 · 클래스 필터 Tank) | `REPORT\tfm2_champion_exclude\01_구조.md`·`02_구현정보.md` · `MODS\tfm2_champion_exclude\assets\champion_exclude.i18n`(en) · `src\ui.rs`(검색) · `mod.mod_info` |
| `tfm2_comptest_unlock` | Composition Test Unlocked | 2425 | `REPORT\tfm2_comptest_unlock\01_구조.md`·`02_구현정보.md` · `src\tfm2_comptest_unlock.rs`(영어 문구 표) · `REL\tfm2_comptest_unlock.zip`(comptest_items.cfg) · `REPORT\_검증_체크리스트_0.7.2.md` |
| `tfm2_elemental_serpen` | Elemental & Elder Serpen | 3670 | `REPORT\tfm2_elemental_serpen\01_구조.md`·`02_구현정보.md`·`03_시행착오.md`(60틱=1초) · `REL\tfm2_elemental_serpen.zip`(README_en.md·config\*.cfg) · `GAME\mods\tfm2_elemental_serpen\text\serpen.i18n`(en) · `src\lib.rs`(툴팁 % 표기) |
| `tfm2_champ_pos_lock` | Champion Position Lock | 3849 | `REPORT\tfm2_champ_pos_lock\01_구조.md` · `MODS\tfm2_champ_pos_lock\assets\text\poslock.i18n`(en) · `REL\tfm2_champ_pos_lock.zip`(mod_info·cfg) · `REPORT\_검증_체크리스트_0.7.2.md` §5 |
| `tfm2_transfer_fix` | Transfer & Salary Fix | 3467 | `MODS\tfm2_transfer_fix\README.txt` · `src\lib.rs`(cfg 템플릿) |
| `Spectator_Chat` | Crowd Chat (Spectator Chat) | 2234 | `REPORT\Spectator_Chat\01_구조.md`·`02_구현정보.md`(2026-11-11 영어 지원 절) · `MODS\MIG\_patchday\0.7.2\i18n\spectator_chat_ko_en.md` · `MODS\Spectator_Chat\src\lib.rs`(cfg) |
| `tfm2_mod_order` | Mod List Reorder | 1643 | `MODS\tfm2_mod_order\README_설치안내.txt` · `REPORT\tfm2_mod_order\01_구조.md` |
| `tfm2_detail_tactics` | Detail Tactics | ~~5860~~ → 6305(0.7.4 · v0.2.9 새 전술 이름 63개) | `MODS\tfm2_detail_tactics\README.md` · `src\lang.rs`·`lang_en.rs`·`presentation.rs`(탭별 63개)·`values.rs` · `REPORT\tfm2_detail_tactics\24_0.7.2_마이그.md` · `REL\tfm2_detail_tactics.zip`(values cfg) |
| `tfm2_inhibitor` | Inhibitors & Super Minions | 3815(2026-11-27 · 게임 0.7.4 · 모드 v0.1.7) | `REPORT\tfm2_inhibitor\01_구조.md`·`02_구현정보.md` · `MODS\tfm2_inhibitor\src\lib.rs`(CFG_DEFAULT 영·한) · `mod.mod_info` · `MODS\release\0.7.4\tfm2_inhibitor.zip` |
| `tfm2_cannon_minion` | Cannon Minions | 3609(+업로더 [Code Mod Notice] = 3827 · 2026-12-05 v0.1.0 → **2026-12-08 v0.1.1**(그림 축소 · 1호기 스팀으로 올림) · 게임 0.7.4 · **창작마당 ID `3851174295`** · 공개 · 업로드 = Claude · 베타판 안 올림) | `tfm2_cannon_minion\package\tfm2_cannon_minion\`(= `MODS\release\0.7.4\tfm2_cannon_minion.zip` + preview.png · `mod.workshop_id` 지우지 말 것) · 붙인 글 사본 `tfm2_cannon_minion\_steam_description_final.txt` · preview = 모드 스프라이트 512x512(경기 캡처 아님 · images\ 없음) · `REPORT\tfm2_cannon_minion\` |
| `tfm2_vr` | TFM2 VR | 3728(2026-11-27 · 게임 0.7.4 · v0.1.1) | `F:/claude/tfm2mods/tfm2_vr/dist/TFM2_VR/README_en.txt` · `docs/02_구현정보.md` · `native/src/viewer/play/xr.rs`(컨트롤러 프로필) · `lang.rs` |
| `daram2_view_plus` | View Plus (Integrated) | ~~5659~~ → 4505(2026-11-25 밴픽뷰 제외 · 6종 · 0.7.4) | `REPORT\daram2_view_plus\01_구조.md`·`02_구현정보.md` · `MODS\banpick_view_plus\text\bvp.i18n`·`src\lib.rs`(illust 경로·embedded) · `MODS\training_view_plus\text\tvp.i18n` · `REPORT\_0.7.2_i18n_영어지원.md` §3 · `REL\daram2_viewplus.zip`(mod_info) |

- `daram2_view_plus\package\` 는 통합판 제작 쪽 산출물이라 이 표와 무관(건드리지 않았다).

## 이미지 (2026-11-12)
- 항목 폴더마다 `preview.png`(512x512 · 업로더 미리보기) + `images\NN_*.png`(갤러리 · 항목을 올린 뒤 스팀 페이지에서 추가). 전부 1MB 이하 · 1호기 실제 영어 화면.
- 다시 만들기: `python -X utf8 _tools\compose.py _tools\specs\<항목>.json` (원본 캡처 `_tools\raw\` 는 git 제외 — 메인 PC 에만 있다).
- ~~통합판 밴픽 화면~~(2026-11-25 밴픽뷰 제외 — 밴픽 그림 4장 삭제 · 미리보기 = 선수단 화면) 은 **새 구독자 상태**(사용자 그림 없음 · `_tools\vp_install.ps1 fresh`)로 찍은 v21~v25 를 쓴다.
- ⛔`Spectator_Chat` 은 **창작마당에 올리지 않는다**(유저 2026-11-12). 폴더는 참고용으로만 남긴다.
- `tfm2_inhibitor`(2026-11-27): 모드 자체에 게임 안 글자가 없어 새 영어 화면을 찍지 않고, 1호기 검증 3·5·6차 캡처(한국어 게임)에서 **맵 부분만** 잘라 썼다(관전 채팅·알림 문구·하단 버튼 제외 → 한국어 글자 0). 원본 = `_tools\raw\inh01~04_*.png`. 04 재생성 띠는 부활 20초 시험판이라 설명 띠에 그렇게 적었다. 「억제기 다 살아나면 쌍둥이 다시 잠김」은 코드 동작(화면 미확인).
- 세르펜 툴팁(`tfm2_elemental_serpen\images\02`)은 영어 「(x3)」 덮어쓰기가 들어간 1호기 화면 `raw\v31` — 올릴 세르펜 패키지에 `mod.override_info` · `text\serpen_object.i18n`(소스 = `F:\claude\tfm2mods\tfm2_elemental_serpen\`)이 있어야 화면과 같다.
- ★2026-11-27 재촬영(1호기 0.7.4 영어 화면 · 원본 `raw\x01~x06`): 상세전술 4장(v0.2.9 새 이름 · `03_team_wide_072` → `03_team_wide`) · 포지션 고정 01·미리보기(Tank 버튼) · 모드 순서 3장(창작마당과 같은 영어 모드 이름 — 촬영 동안만 소스 mod_info 를 넣었다). 조합테스트 03 은 강조 상자 위치만 고쳤다. 촬영·원복 스크립트 = `MIG\_patchday\0.7.4\subpc_stage\ws1127.ps1`.

## 헤드리스 업데이트 `_tools\ws_headless.py` (2026-12-08)
- ★2026-12-10 추가: `--desc <파일>` = 설명도 같은 업데이트에서 바꾼다(SetItemDescription). 파일 = 붙일 설명 **전체**(`description.bbcode.txt` + 지금 페이지 끝의 `[Code Mod Notice]` 블록 — 페이지 설명 = 로컬 파일 + 그 블록임을 12-10 15개로 확인 · 공개 API `GetPublishedFileDetails` 로 읽음). 블록이 없거나 8000자를 넘으면 멈춘다. 코드 파일 비교도 `.dll` → `.dll·.exe·.bat`(업로더 `tfm2_code_files` 실측: VR = dll+exe+bat 2 · 전투 재생기 = exe 2) → VR·전투 재생기도 헤드리스로 올라간다.
- ★12-10 **항목 교체**: 3846486155(옛 Transfer & Salary Fix) = 이제 **Transfer & Salary Rework**(`tfm2_salary_rework` 0.5.3 · 정상화 기능 포함). 항목 폴더 = `tfm2_salary_rework\`(`tfm2_transfer_fix\` 는 옛 기록용 · 같은 `mod.workshop_id`). 교체 = `ws_headless.py update <폴더> --retarget --title ... --preview ... --desc ...`(메타데이터 package_id·코드 파일을 패키지에 맞춰 다시 씀 · 업로더 없이).
  - ⚠**retarget 하면 구독자 쪽에 옛 id 가 남는다**(0.8.0 · 12-10 · exe 정적 분석 · 런타임 미확인): 게임은 `config\game\mods.json` 의 `known_workshop_items` 만 새 id 로 바꾸고 옛 id 는 `enabled_mods` 에 남겨 시작 시 `[WARN] <옛id>: Mod disabled: mod.mod_info not found`. 자동 정리는 다른 구독 항목이 미설치·업데이트 대기·mod_info 없음이면 막힌다. 새 id 가 코드 모드면 자동으로 안 켜진다(모드 화면에서 직접 켜기). 해결 안내 = 게임 끄고 `enabled_mods` 에서 옛 id 삭제(BOM 없이 저장) 또는 구독 다운로드가 다 끝난 뒤 재시작. ⟹ 다음 retarget 땐 공지에 이 안내를 넣거나 새 항목을 만든다. 근거 = `REPORT\tfm2_salary_rework\RE\2026-12-10_창작마당항목교체_옛id_경고.md`.
- 0.8.0 정식 일괄(12-10) = `_tools\ws080_batch.py`(15개 · 폴더 = `release\0.8.0\_stage080\` · 확인 = `_tmp\ws080\verify.py`). 대포 미니언 = `3851174295`(창작마당 있음).
- 이미 올린 항목(`mod.workshop_id` 있는 업로드 폴더)의 **파일과 변경 메모만** 바꾼다. 업로더 창·화면 제어 승인 없이, 이 PC 에서 로그인해 돌고 있는 스팀 클라이언트로 올린다(게임 폴더 `steam_api64.dll` · appid 3009300).
- **설명은 안 건드린다** → 업로더처럼 평문으로 되돌아가지 않아 BBCode 재적용이 필요 없다. 제목·태그·키-값 태그·메타데이터·미리보기·공개 범위도 그대로.
- 사용(출력이 한글이라 `-X utf8`):
  - 읽기만: `python -I -X utf8 _tools\ws_headless.py info <id>` — 태그·키-값 태그·메타데이터
  - 드라이런: `python -I -X utf8 _tools\ws_headless.py update <업로드 폴더> --note "<변경 메모>"`
  - 올리기: 위에 `--yes`
- 업로더처럼 임시 사본(`mod.workshop_id`·`src\`·`target\`·`Cargo.*` 제외)을 올린다. 패키지의 dll 목록·폴더명이 지금 항목 메타데이터(`tfm2_code_files`·`package_id`)와 다르면 멈춘다 — 새 dll·이름 변경·제목/설명 변경·새 항목은 업로더로.
- ⚠**12-08 사고(0.2.13·0.2.14 · 3849517702)**: 처음 판은 `mod.mod_info` 를 그대로 올려 구독자 PC 에서 「DLL registered mod_id 'tfm2_custom_playoffs' but asset path belongs to '3849517702'」 로 모드가 안 켜졌다. 창작마당 설치본은 파일이 `<숫자 id>\` 바로 아래에 깔리고, 게임은 `mod_id` 가 없으면 그 숫자 폴더명을 모드 id 로 본다. 공식 업로더는 올릴 때 `mod_id`(= 폴더명)를 넣어 다시 쓴다(남의 모드 설치본의 알파벳순 키 + `mod_id` 가 그 흔적). → 스테이징이 `mod_id` 를 넣도록 고침(`write_mod_info`).
- 첫 사용: 커스텀 플레이오프 0.2.13(3849517702) — 공개 API 로 `file_size`(= 폴더 합)·`time_updated`·설명 바이트 동일 확인(`REPORT\tfm2_custom_playoffs\02_구현정보.md` v0.2.13).
- 창작마당에 올리는 일은 공개 페이지가 바뀌므로 유저가 말할 때만.

## mod_info (2026-11-13)
- 올릴 9개 모두 **소스의** `mod.mod_info` 의 `name` = 위 표의 제목(`title.txt`), `description` = 영어 평문(ASCII · BBCode 없음 — 게임 모드 메뉴에 그대로 나오기 때문).
- 업로더는 mod_info 의 name·description 을 창작마당 제목·설명으로 쓴다(SDK `docs\workshop-upload.md`). `description.bbcode.txt` 는 **올린 뒤 스팀 항목 페이지에서 설명을 이것으로 바꿔 붙여 넣는다**. ~~업데이트할 때 업로더가 설명을 평문으로 되돌리는지는 미확인(추정: 되돌린다)~~ → **되돌린다(2026-12-08 대포 0.1.1 업데이트 실측)** — ~~업데이트 뒤엔 매번 다시 붙여 넣는다~~ → **업로더로 올렸을 때만** 다시 붙여 넣는다(위 `ws_headless.py` 로 올리면 설명이 그대로라 불필요 · 12-08). 업로더 화면이 「Waiting」 에 머물러도 이미 끝났을 수 있으니 항목 변경 기록·API `time_updated` 로 판정.
- 소스(`F:\claude\tfm2mods\<MOD_ID>\mod.mod_info`)만 바꿨다. 게임 폴더·릴리스 zip 사본은 영어판 배포 때 맞춘다(build_inj 는 mod_info 를 복사하지 않는다).
  - ⚠0.7.4 실측(11-27): 게임 폴더·0.7.4 zip 사본은 아직 옛 이름 5개(`tfm2_champion_exclude`·`tfm2_comptest_unlock`·`Elemental Serpen`·`Transfer & Salary Fix (0.7.4)`·`모드 목록 순서 변경 (Mod List Reorder)`) + level_cap 설명 한국어 ⟹ **업로드 패키지에는 소스 mod_info 를 넣을 것.**
  - 2026-11-27 `tfm2_champ_pos_lock` 소스 description 을 창작마당용 영어 평문으로 새로 씀(옛 클래스 이름 Fighter/Marksman·v0.7.4 변경 이력 제거 · 1178자).

- 경위·올리기 전 결정 사항 = `F:\claude\tfm2\mods_report\_0.7.2_창작마당_준비.md`(작업 워크트리 브랜치 `claude/0-7-2-migration-prep-2f74ee`).

## tfm2_vr (2026-11-27 · 게임 0.7.4 · v0.1.1)
- **업로드 폴더 = `tfm2_vr\package\`** (다른 항목과 달리 올릴 파일을 여기 다 모아 뒀다 — 뷰어 exe 가 같이 가야 해서). 업로더에서 이 폴더를 고른다. 첫 업로드 뒤 생기는 `mod.workshop_id` 는 지우지 말 것.
  - 들어 있는 것: `mod.mod_info`(name = TFM2 VR) · `tfm2_vr_bridge.dll` · `tfm2_vr_viewer.exe` · `openxr_loader.dat` · `viewer.toml` · `tfm2_vr.portable` · `TFM2_VR.bat` · `Make_Desktop_Shortcut.bat` · `README.txt`(영어) · `README_ko.txt` · `preview.png`.
  - ⚠**`openxr_loader.dll` 을 이 폴더에 그대로 두면 안 된다**: 게임 로더가 모드 폴더의 모든 .dll 을 모드로 읽다 실패해 모드 전체를 끈다(html_overlay 실사고). 그래서 `.dat` 로 바꿔 넣었고 뷰어가 `.dat` 도 찾는다(전체 경로 LoadLibrary 라 확장자 무관 — 파이썬 ctypes 로 로드 확인).
  - 업로더가 exe·bat·`.portable`(확장자 없는 형태)·`.dat` 까지 올리는지는 **미확인**. 구독 폴더 실측으로는 txt·md·toml·Zip·pdb·LICENSE 까지 올라가 있어 거의 다 올리는 것으로 보인다(추정). **올린 뒤 구독 폴더에 위 11개가 다 있는지 꼭 확인.**
- 그림: `preview.png`(경기 근접 · 글자 없음) + `images\01~10`. **01·04~08 = 1호기 영어 재촬영(2026-11-27)** — 영어 게임 + 바닐라 + VR 브리지만 켠 상태에서 장면(그리기 명령)·텍스처를 받아 메인 PC 에서 `--lang en` 으로 1920×1080 렌더(원본 = `F:\claude\tfm2mods\tfm2_vr\release_images\en\`). 02·03 = 기존 경기 근접·모르가드(한국어 글자 없음). 09·10 = 글자 카드. 다시 만들기 = `python -X utf8 _tools\compose.py _tools\specs\tfm2_vr.json` 뒤 1MB 넘는 것만 0.94배씩 줄이기.
- ~~⬜영어로 다시 찍을 것~~ → ✅2026-11-27 재촬영 완료(밴픽 휜 화면·픽 카드·밴 카드·선수단·타이틀·경기 테이블). 게이밍하우스 영어판도 `release_images\en\8_gaming_house.png` 에 있다(갤러리엔 안 넣음).
- 업로드할 때 설명은 `description.bbcode.txt` 를 붙여 넣는다(업로더는 mod_info description 평문을 쓴다).
