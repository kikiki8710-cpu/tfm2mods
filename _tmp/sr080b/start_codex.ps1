# Codex 세션 시작: Summoner's Rift 0.7.4 이식판(port074v2r1) → 0.8.0 베타 이식 (2026-12-02, Claude 작성)
# 지시문은 codex_prompt.txt(UTF-8) - 한글을 인자에 직접 넣지 않는다(11-28 교훈).
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$prompt = 'Read the file F:\claude\tfm2mods\_tmp\sr080b\codex_prompt.txt (UTF-8, Korean) in full first. It is your complete task instruction, including the rule that you must never end your turn. Follow it exactly and reply in Korean.'
$codex = (Get-ChildItem 'C:\Users\jungs\AppData\Local\OpenAI\Codex\bin\*\codex.exe' | Select-Object -First 1).FullName
# 서브 PC SSH 를 위해 전체 권한(11-28 유저 승인 방식과 같음) · 위험 명령은 승인 요청
& $codex --no-daemon -C 'F:\claude\tfm2mods\_tmp\sr080b' -s danger-full-access -a on-request $prompt