# -*- coding: utf-8 -*-
r"""chgdiff — 명세 하나의 0.5.8 함수(exe.addr_058)와 현행 함수(exe.addr)를 직접 대조해
사라진/생긴 소스 행 · 상수 · 필드 오프셋 · vtable 슬롯 변화를 뽑는다.

    python MIG\chgdiff.py 111 [205 ...] [--old 0.5.8] [--new 0.6.1]

EDITED 명세를 **전수 재작성하지 않고** 바뀐 행만 고치기 위한 작업 목록용.
"""
import argparse, io, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import aidiff as A  # noqa: E402

ARCH = r"C:\Users\jungs\Desktop\claude\tfm2"
SPEC = os.path.join(HERE, "_spec", "specs20.json")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("idx", nargs="+", type=int)
    ap.add_argument("--old", default="0.5.8"); ap.add_argument("--new", default="0.6.1")
    a = ap.parse_args()
    io_, fo = A.load(os.path.join(ARCH, "tfm2_" + a.old, "TeamfightManager2.exe"), "game-ai")
    in_, fn = A.load(os.path.join(ARCH, "tfm2_" + a.new, "TeamfightManager2.exe"), "game-ai")
    D = json.load(io.open(SPEC, encoding="utf-8"))
    for i in a.idx:
        s = D["specs"][i]; e = s["exe"]
        ko = io_.owner(int(e["addr_058"], 16)); kn = in_.owner(int(e["addr"], 16))
        print("=" * 80)
        print("#%d %s  %s %s → %s %s" % (i, s["name"], a.old, e["addr_058"], a.new, e["addr"]))
        if ko not in fo or kn not in fn:
            print("  Location 지문 없음 — 수동 대조"); continue
        vo, vn = fo[ko], fn[kn]
        v, ex = A.verdict(vo, vn)
        print("  판정 %s · 크기 %d → %d B · 명령 %d → %d" % (v, ko[1] - ko[0], kn[1] - kn[0], vo["n"], vn["n"]))
        for m, (d, n, lost, born) in sorted(A.mod_shifts(vo, vn).items()):
            if lost or born or d:
                mm = m.split("\\")[-1]
                print("  %s 시프트 %s" % (mm, d))
                if lost: print("    사라진 행: " + ", ".join("%d:%d" % x for x in sorted(lost)))
                if born: print("    생긴 행:   " + ", ".join("%d:%d" % x for x in sorted(born)))
        for nm, key in (("상수", "imms"), ("오프셋", "offs"), ("vtable", "vslots")):
            dd = [x for x in A.dcount(vo[key], vn[key]) if not (isinstance(x[0], int) and 0x140000000 <= x[0] < 0x150000000)]
            if key == "offs":
                dd = [x for x in dd if x[0] >= 0x40]          # 스택·작은 변위 잡음 제거
            if dd:
                print("  %s 변화(값: 구→신 횟수): %s" % (nm, ", ".join(
                    "%s:%d→%d" % (hex(k) if isinstance(k, int) and abs(k) > 9 else k, x, y) for k, x, y in dd[:40])))


if __name__ == "__main__":
    main()
