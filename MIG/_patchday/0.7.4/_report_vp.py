# -*- coding: utf-8 -*-
import sys
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.4')
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2\.claude\worktrees\salary-transfer-fee-analysis-1bf168\mods_report' + '\\'


def app(p, s):
    b = open(R + p, 'rb').read()
    nl = b'\r\n' if b.count(b'\r\n') * 2 > b.count(b'\n') else b'\n'
    n = b.rstrip(b'\r\n') + nl + s.encode('utf-8').replace(b'\n', nl)
    assert not [c for c in n if c < 32 and c not in (9, 10, 13)], p
    open(R + p, 'wb').write(n)


def rep(p, pairs):
    b = open(R + p, 'rb').read()
    for x, y in pairs:
        x, y = x.encode('utf-8'), y.encode('utf-8')
        assert b.count(x) == 1, (p, x.decode(), b.count(x))
        b = b.replace(x, y)
    assert not [c for c in b if c < 32 and c not in (9, 10, 13)], p
    open(R + p, 'wb').write(b)


p = r'daram2_view_plus\02_구현정보.md'
rep(p, [('⬜인게임(0.7.4 통합판) · ⬜창작마당 업로드(유저 몫).', '~~⬜인게임(0.7.4 통합판)~~ → ✅1호기(아래) · ⬜창작마당 업로드(유저 몫).')])
app(p, '''
### 통합판 0.7.4 인게임 (2026-11-25 22:08~22:28 · 1호기 · 유저 「확인해」)
- 도구 = `MIG\\_patchday\\0.7.4\\subpc_stage\\vp074.ps1`(install = 단독판 7개 끔 · both = 같이 켬 · restore) · 로그 `logs\\vp_logs\\` · 화면 `shots\\vp*`·`vs*`·`vb*`. 세이브 = 2/22(Classic · 한국어). dll `BFA95A259B86` 확인.

| 항목 | 결과 |
|---|---|
| 로드(통합판만) | ✅ 경고 0 · `INIT daram2_view_plus 1.0.0 game 0.7.4 host_abi=11` · 모듈 확정 7개 전부 on · 설정 이관 6건 |
| 선수단 · 코치진 · 영입 능력치 열 | ✅ |
| 시설 추가 생산 | ✅ 「추가 130건 생산 완료 · 비용 35.10 억원」 재고 3,995→4,995 즉시 · 서버 이벤트 `fvp_result` |
| 나만의 티어 | ✅ 「티어 45개 적용: S9 A7 B13 C9 D7」 · `cta_result` |
| 훈련 일괄 | ✅ 역할 풀다운 8칸(끝 탱커) · 탑=탱커 「적용 완료: 설정 13명」 · `tvp_result` |
| 밴픽 격자·레이더·하단 스탯·설정 창(한국어) | ✅ |
| 밴픽 픽 카드 글꼴(0.7.4 수정분) | ✅ 「챔피언 숙련도」 제목·「+0%」 또렷 · 한글 □ 없음(툴팁·스왑 단계) |
| 빈 슬롯 「?」·일러스트 | ✅ 두 번째 실행부터(첫 실행은 `illust\\raw` 로 그림 캐시 복사만 — 0.7.2 와 같음) |
| 픽·밴 연출(카드) | ✅ 흑백 밴 카드 · 픽 카드가 슬롯으로 날아감(`shots\\mv10`) |
| 스왑 단계 상대 「?」 가림 | ✅ |
| ★단독판 7개와 같이 켬(0.7.2 때 ⬜) | ✅ 통합판 모듈 7개 전부 off(`단독판 …dll 이 이미 로드됨`) · 버튼 한 벌 · 추가 생산 +1000 한 번 · 밴픽 화면 정상(같은 경로 override 2개 공존) |
| 크래시 | ✅ crash·WER 0 · 게임 로그 error·panic 0 · 통합판 로그 패닉 0 |
| ⬜ | 실제 창작마당 폴더에서 로드 · 영어 화면(0.7.4) · 신규 화이트/다크 · 새 구독자 상태(`fresh` · 0.7.2 에서만 확인) · 일러스트를 단독판과 1:1 비교 |

- 그림이 없는 챔피언(괴력사 등)이 도트로 나오는 것은 그림 파일이 없어서다(단독판 폴더에도 `strongman*` 0개).
- 원복: mods.json `6D46E28D3364` = 백업 · 통합판 폴더 제거(링크 0 확인 뒤) · cfg·base.json 그대로 · 세이브 `save_20261104_190000` 은 자동저장으로 2/23(통합판·같이 켠 판에서 진행).
''')
rep('_0.7.4_마이그.md', [('묶음 검사 통과 · 인게임 ⬜ · `daram2_view_plus\\02`)', '묶음 검사 통과 · 인게임 ~~⬜~~ → ✅1호기 22:08~22:28(통합판만 7모듈 on · 단독판과 같이 켜면 7모듈 off · 크래시 0) · `daram2_view_plus\\02`)')])
print('ok')
