# -*- coding: utf-8 -*-
"""v0.2.2 판이 처음 만드는 inhibitor.cfg(= 커밋 adda800 의 CFG_DEFAULT) 를 그대로 재현해 파일로 쓴다.
python -X utf8 make_cfg022.py <출력 경로>"""
import re, subprocess, sys
src = subprocess.run(['git', '-C', 'F:/claude/tfm2mods', 'show', 'adda800:tfm2_inhibitor/src/lib.rs'],
                     capture_output=True, check=True).stdout.decode('utf-8')
a = src.index('CFG_DEFAULT: &str = "') + len('CFG_DEFAULT: &str = "')
b = src.index('";', a)
lit = src[a:b]
bs = chr(92)
# Rust 문자열: 줄 끝 역슬래시 = 줄바꿈과 다음 줄 앞 공백을 버림 · 역슬래시+n = 줄바꿈 · 역슬래시+따옴표 = 따옴표
lit = re.sub(re.escape(bs) + r'\r?\n[ \t]*', '', lit)
assert bs + '"' not in lit or True
out = lit.replace(bs + 'n', chr(10)).replace(bs + '"', '"').replace(bs + bs, bs)
assert bs not in out, '처리 못 한 이스케이프'
assert 'cannon_mid_min = 15' in out and 'cannon_late_min = 25' in out and 'LoL = every 3rd wave' in out
with open(sys.argv[1], 'w', encoding='utf-8', newline='') as f:
    f.write(out)
print(len(out.encode('utf-8')), 'bytes', out.count(chr(10)), 'lines')
