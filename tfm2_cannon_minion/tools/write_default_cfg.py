"""src/lib.rs 의 CFG_DEFAULT 문자열을 그대로 꺼내 cfg 파일로 쓴다(게임을 켜기 전에 설정을 고칠 수 있게).
사용: python -I tools/write_default_cfg.py <출력 경로>   (이미 있으면 덮어쓰지 않음)
"""
import io, os, sys

sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # 콘솔이 cp949 면 '—' 출력에서 죽던 것 방지(파일 쓰기는 그 전에 끝남)
BS = chr(92)
src = io.open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "src", "lib.rs"), encoding="utf-8").read()
a = src.index('const CFG_DEFAULT: &str = "') + len('const CFG_DEFAULT: &str = "')
b = src.index('";', a)
raw = src[a:b]
# Rust 문자열 규칙: 줄 끝 역슬래시 = 줄바꿈과 다음 줄 앞 공백을 버림 / \n = 줄바꿈 / \\ = 역슬래시 / \" = 따옴표
out, i = [], 0
while i < len(raw):
    ch = raw[i]
    if ch == BS:
        nx = raw[i + 1]
        if nx == "\n":
            i += 2
            while i < len(raw) and raw[i] in " \t":
                i += 1
            continue
        out.append({"n": "\n", "t": "\t", BS: BS, '"': '"'}[nx])
        i += 2
        continue
    out.append(ch)
    i += 1
text = "".join(out)
dst = sys.argv[1]
if os.path.exists(dst):
    sys.exit("이미 있음(덮어쓰지 않음): " + dst)
os.makedirs(os.path.dirname(dst), exist_ok=True)
io.open(dst, "w", encoding="utf-8", newline="\n").write(text)
print(dst, len(text.encode("utf-8")), "B")
print(text)
