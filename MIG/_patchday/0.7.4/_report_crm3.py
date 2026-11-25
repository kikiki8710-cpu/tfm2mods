R='F:/claude/tfm2/.claude/worktrees/salary-transfer-fee-analysis-1bf168/mods_report/community_reaction_mod/01_구조.md'
b=open(R,'rb').read()
x='`management_events_after` 에 MatchFinished 외 이벤트(시즌 롤오버 등)가 오면 전체 재독'.encode(); assert b.count(x)==1
b=b.replace(x,'`management_events_after` 에 ~~MatchFinished 외~~ → TransferCompleted 외(= MatchFinished 포함) 이벤트가 오면 미종료 전체 재독'.encode())
x='Competition 은 finalized 만 영구.'.encode(); assert b.count(x)==1
b=b.replace(x,'Competition 은 finalized 만 영구. ★v0.6.1(11-26): 서버 시작(세이브 로드·새 게임)마다 캐시·하이라이트 전부 초기화 · 시리즈 종료 = 매치 `running_state=End`(승수 아님).'.encode())
assert not [c for c in b if c<32 and c not in(9,10,13)]; open(R,'wb').write(b)
R='F:/claude/tfm2mods/community_reaction_mod/EXPORT_FORMAT.md'; b=open(R,'rb').read(); nl=b'\r\n' if b'\r\n' in b else b'\n'
open(R,'wb').write(b.rstrip(b'\r\n')+nl+'- ★ **`is_series_finished` = 매치 기록 End (2026-11-26 · v0.6.1)**: 게임은 세트 결과를 관전 시작 때 넣으므로 승수로 판정하면 마지막 세트 하이라이트(8~14초 뒤)보다 먼저 true 가 된다. 위 팀 id 승수 집계는 매치 기록을 못 찾을 때만 쓴다.'.encode()+nl)
print('ok')
