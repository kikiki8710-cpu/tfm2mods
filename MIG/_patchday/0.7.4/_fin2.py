import re
p='_검증_체크리스트_0.7.4.md'; t=open(p,encoding='utf-8').read()
t=t.replace('AFTER_PLACEHOLDER','게임 메뉴 「게임 종료」(두 번 다) · `after074.ps1`: mods.json `6D46E28D3364` = 백업 · 첫 바이트 7b · transfer_fix 비활성 복귀 · base.json·두 cfg 백업과 동일 · crash 파일·WER 0 · 게임 로그 error·panic 0줄 · python 3 + adb 그대로. 세이브 두 개(`save_20261104_190000`·`save_20261118_203556`)는 자동저장으로 바뀜(테스트용 · 원복 안 함 · 후자는 이제 0.7.4 의 5/22). `save_20261123_055607`(전투재생기 기준)은 안 건드림')
t=t.replace('- EXCLUDE_PLACEHOLDER','- [x] **일정 넘겨서 확인**  ⟵ 3/21 세이브(미출시 71 · 제외 71)에서 검투사·결계사·곡예사 3명만 허용(제외 68 · 「이 세이브」) → 진행기로 5/22 까지(패치 3번) → **v2026.3.0 새 챔피언 = 검투사·곡예사·결계사 3명뿐**(추가 4명 설정인데 허용 3명만) · v2026.2.1·2.2 = 밸런스만 · 팝업 「미출시 68 · 제외 68」 ⟹ 제외 68종 0명 추가. 밴픽 목록 31→34명(`shots/x1`·`x2`·`w8`)')
t=t.replace('- [x] **위임 픽','- [x] **위임 픽')
t=t.replace('`aipos`(배경 리그) 40줄 모두 5/5','`aipos`(배경 리그) 850줄 모두 5/5')
t=t.replace('화면 경기 발화 0(장로 미등장)','1차 화면 경기 발화 0(장로 미등장) · 2차(3/25~5/22 · 「경기 결과 즉시 보기」) `[☠처형/화면] 화면경기 발화=12회`')
t=t.replace('`배율 호출=410474`(','`배율 호출=1148980 원래P 최대=1.7100 상한·하한 걸림 0`(')
t=t.replace('`patched=209`','`patched=641`')
t=t.replace('웨이브#0 「바다」','웨이브#0 「바다」(spawn 7200 = 2:00)')
body=t[:t.index('## 요약')]
c=lambda s:len(re.findall(r'^- \[%s\]'%re.escape(s),body,re.M))
n=(c('x'),c('~'),c(' '),c('-'))
s='확인 %d · 로그로만·일부만 %d · 미확인 %d · 해당 없음 %d. 크래시 0(crash 파일·WER 없음 · 게임 로그 오류 0) · 인게임 결함 1(banpick 글꼴) → 수정·재확인 완료.'%n
t=t.replace('SUMMARY_PLACEHOLDER',s+'''
- 남은 일부 1 = 맵 스프라이트(육안은 청록 = 바다와 맞음 · 색 평균 대조 안 함). 릴리스 전에 채우거나 유저 판단.
- 0.7.4 에서 고친 지점(comptest DRIVE · serpen MOBATICK·RET · ui_kit 4상수 · transfer_fix · level_cap)이 전부 런타임 근거로 확인됐다.
- 화면 스타일은 기존(Classic)만. 상세전술은 이 회차 밖(배포 뒤 따로).''')
assert 'PLACEHOLDER' not in t
open(p,'w',encoding='utf-8',newline='\n').write(t)
p='_0.7.4_마이그.md'; t=open(p,encoding='utf-8').read()
t=t.replace('RESULT_PLACEHOLDER','**'+s+'**')
t=t.replace('배율 410,474 · level 14','배율 1,148,980 · level 14 · 챔피언 추가 제한(v2026.3.0 = 허용 3명만)')
t=t.replace('- ⬜장로 칸·화면 처형(장로 미등장)','- ⬜장로 버프 칸(화면으로 본 경기에 장로 미등장 · 화면 처형은 즉시 결과 경기에서 12회 발화)')
assert 'PLACEHOLDER' not in t
open(p,'w',encoding='utf-8',newline='\n').write(t); print(n)
