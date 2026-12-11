# -*- coding: utf-8 -*-
r"""specdiff — 주간 업데이트 때 명세 원장(specs20.json)이 무엇을 다시 봐야 하는지 뽑는다.

    python MIG\specdiff.py                         # 기본: 최신 보관본(tfm2_<ver>) → 설치본
    python MIG\specdiff.py --old <구exe> --new <신exe> [--apply] [-o 리포트.md]

aidiff 의 Location 짝짓기(load/pair/verdict)를 그대로 쓰고, 원장의 `exe.addr`(구 exe RVA)마다
신 exe 의 짝과 판정을 붙인다.

  EDITED     소스가 바뀜 → **다시 분석**할 명세. 사라진/생긴 소스 행을 같이 보여 준다.
  SHIFTED    행번호만 밀림 → 주소·src_line 만 갱신하면 된다.
  IDENTICAL  무변경 → 주소만 갱신.
  SKEL       Location 이 없는 작은 함수 — 골격(니모닉 열)·크기가 똑같은 함수가 신 exe 에 하나뿐이면 그것으로 본다.
  GUESS      쌍둥이 중 호출 그래프로 못 가른 것 — 추정 주소만 보여 주고 `--apply` 는 건드리지 않는다.
  LOST       짝을 못 찾음 → 손으로 찾아야 한다.
  CODECHG    Location 은 같지만 레지스터를 지운 골격 일치율 < 0.95 — 기계어가 바뀜(인라인 콜리·게이트) → 다시 분석.

`--apply` 뒤에는 remap061(`--key addr_prev`)로 SHIFTED/IDENTICAL 명세의 구조체 오프셋 이동을 옮긴다
(소스가 같아도 구조체 필드가 늘면 displacement 가 바뀐다 — 0.6.1 의 TeamPlan·LegacyPlanHandler 가 그랬다).

`--apply` 는 EDITED 를 포함한 모든 짝의 `exe.addr` 를 신 주소로 옮기고(구 주소는 `addr_prev`),
`exe.repin` 에 판정을 남긴다. EDITED 는 `exe.stale` 에 버전을 적어 표시만 한다(내용은 손대지 않는다).
"""
import argparse, bisect, collections, datetime, glob, hashlib, io, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import aidiff as A   # noqa: E402  (stdout 래핑·capstone 확인은 aidiff 가 한다)

SPEC = os.path.join(HERE, "_spec", "specs20.json")
ARCH = r"C:\Users\jungs\Desktop\claude\tfm2"
INSTALLED = r"C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe"


def sha16(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()[:16]


def ver_of(p):
    m = re.search(r"tfm2_([0-9][\w.]*)", p)
    return m.group(1) if m else os.path.basename(os.path.dirname(p)) or "?"


def default_pair():
    new = INSTALLED
    hn = sha16(new)
    arch = []
    for d in glob.glob(os.path.join(ARCH, "tfm2_*")):
        e = os.path.join(d, "TeamfightManager2.exe")
        if os.path.isfile(e):
            arch.append((os.path.getmtime(e), e))
    arch.sort(reverse=True)
    # 설치본과 같은 해시의 보관본 = 신 버전 이름표 · 해시가 다른 것 중 가장 최신 = 구 버전
    new_name = next((ver_of(e) for _, e in arch if sha16(e) == hn), None)
    old = next((e for _, e in arch if sha16(e) != hn), None)
    return old, new, new_name


def skel_of(img, k):
    blob = img.code(k[0], k[1] - k[0])
    md = A.Cs(A.CS_ARCH_X86, A.CS_MODE_64)
    return hashlib.md5(" ".join(i.mnemonic for i in md.disasm(blob, A.BASE + k[0])).encode()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--old"); ap.add_argument("--new")
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("-o", "--out")
    a = ap.parse_args()
    if a.old and a.new:
        old, new, new_name = a.old, a.new, ver_of(a.new)
    else:
        old, new, new_name = default_pair()
        if not old:
            sys.exit("보관본을 못 찾았다: %s" % ARCH)
    ov, nv = ver_of(old), (new_name or ver_of(new))
    print("[*] %s → %s" % (ov, nv), file=sys.stderr)
    io_, fo = A.load(old, "game-ai")
    in_, fn = A.load(new, "game-ai")
    pairs, gone, added = A.pair(fo, fn)
    ps = sorted((ko[0], kn[0] - ko[0]) for ko, (kn, _, _) in pairs.items())
    pstarts, pdelta = [x[0] for x in ps], [x[1] for x in ps]
    callers_old = collections.defaultdict(set)      # 구 callee 시작주소 → 짝이 있는 구 호출자
    for ko in pairs:
        for c in fo[ko]["callees"]:
            callers_old[c].add(ko)

    D = json.load(io.open(SPEC, encoding="utf-8"))
    rows = collections.defaultdict(list)
    skel_new = None
    for i, s in enumerate(D["specs"]):
        e = s.get("exe") or {}
        ad = (e.get("addr") or "").replace("0x", "")
        if not ad:
            rows["NOADDR"].append((i, s, None, None, None)); continue
        r = int(ad, 16)
        k = io_.owner(r)
        if k is None:
            rows["LOST"].append((i, s, None, "구 exe 에 함수 없음", None)); continue
        if k in pairs:
            kn, d, n = pairs[k]
            v, ex = A.verdict(fo[k], fn[kn])
            key = "EDITED" if v == "EDITED" else ("SHIFTED" if v.startswith("SHIFTED") else "IDENTICAL")
            rows[key].append((i, s, kn[0], v, ex))
        elif k in fo:
            rows["LOST"].append((i, s, None, "짝 없음(삭제?)", None))
        else:   # Location 없는 함수 — 골격 완전일치로 찾는다
            if skel_new is None:
                skel_new = collections.defaultdict(list)
                for kk in in_.funcs:
                    skel_new[kk[1] - kk[0]].append(kk)
            so = skel_of(io_, k)
            hit = [kk for kk in skel_new.get(k[1] - k[0], []) if skel_of(in_, kk) == so]
            if len(hit) > 1:
                # 쌍둥이 — ⓪ 호출 그래프: 이 함수를 부르는 구 함수의 짝(신)이 부르는 후보만 남긴다
                via = set()
                for ko in callers_old.get(k[0], ()):
                    via |= set(fn[pairs[ko][0]]["callees"])
                viah = [kk for kk in hit if kk[0] in via]
                if len(viah) == 1:
                    rows["SKEL"].append((i, s, viah[0][0], "골격+호출자 일치", None))
                    continue
                if viah:
                    hit = viah
            if len(hit) > 1:
                # ① 구 exe 에서도 같은 골격·크기 함수가 같은 수만큼 있으면 주소 순위로 짝짓는다
                twins = sorted(kk for kk in io_.funcs if kk[1] - kk[0] == k[1] - k[0] and skel_of(io_, kk) == so)
                if len(twins) == len(hit):
                    hit.sort()
                    rows["GUESS"].append((i, s, hit[twins.index(k)][0], "쌍둥이 %d개 · 주소 순위 추정" % len(hit), None))
                    continue
                # ② 아니면 가장 가까운 짝지어진 함수의 이동량으로 예상 주소를 잡고, 가장 가까운 후보가
                #    두 번째보다 확실히 가까울 때만 채택한다
                j = bisect.bisect_right(pstarts, k[0]) - 1
                if j >= 0:
                    pred = k[0] + pdelta[j]
                    hit.sort(key=lambda kk: abs(kk[0] - pred))
                    if abs(hit[0][0] - pred) * 4 < abs(hit[1][0] - pred):
                        hit = hit[:1]
                        rows["GUESS"].append((i, s, hit[0][0], "쌍둥이 · 근접 이동량 추정", None))
                        continue
            if len(hit) == 1:
                rows["SKEL"].append((i, s, hit[0][0], "골격 일치", None))
            else:
                rows["LOST"].append((i, s, None, "골격 후보 %d개" % len(hit), None))

    # 같은 신 주소를 서로 다른 구 함수가 가져가면 추측이 틀린 것 — 둘 다 LOST 로 돌린다
    claim = collections.defaultdict(set)
    for k in ("EDITED", "SHIFTED", "SKEL", "IDENTICAL"):
        for i, s, na, v, ex in rows[k]:
            claim[na].add((s.get("exe") or {}).get("addr"))
    bad = {na for na, olds in claim.items() if len(olds) > 1}
    if bad:
        keep = []
        for r in rows["SKEL"]:
            if r[2] in bad:
                rows["LOST"].append((r[0], r[1], None, "신 주소 0x%x 를 여러 구 함수가 가리킴" % r[2], None))
            else:
                keep.append(r)
        rows["SKEL"] = keep

    # ★소스 Location 이 같아도 기계어가 달라질 수 있다(인라인된 콜리 변경·새 게이트) — 2026-09-24 0.5.8→0.6.1 에서
    #   Location 무변경 192개 중 53개가 골격 일치율 < 0.95 였다. 레지스터를 지운 골격으로 한 번 더 거른다.
    import offmap as OM
    OM.use(old, new)
    for k in ("SHIFTED", "IDENTICAL"):
        keep = []
        for r in rows[k]:
            i, s, na, v, ex = r
            sim = OM.pairs(int(s["exe"]["addr"], 16), na)[2]
            if sim < 0.95:
                rows["CODECHG"].append((i, s, na, "%s · 골격 일치율 %.3f" % (v, sim), None))
            else:
                keep.append(r)
        rows[k] = keep

    order = ("EDITED", "CODECHG", "LOST", "GUESS", "SHIFTED", "SKEL", "IDENTICAL", "NOADDR")
    out = ["# specdiff %s → %s  (%s)" % (ov, nv, datetime.date.today()), ""]
    out.append(" · ".join("%s %d" % (k, len(rows[k])) for k in order))
    out.append("")
    for k in order:
        if not rows[k]:
            continue
        out.append("## %s (%d)" % (k, len(rows[k])))
        for i, s, na, v, ex in rows[k]:
            line = "- #%d %s  0x%s → %s  %s" % (i, s.get("name"), (s.get("exe") or {}).get("addr"),
                                                ("0x%x" % na) if na else "-", v or "")
            out.append(line)
            if k == "EDITED" and ex:
                lost, born = ex
                if lost:
                    out.append("    사라진 행: " + ", ".join("%s:%d" % (m.split("\\")[-1], l[0]) for m, l in lost[:12]))
                if born:
                    out.append("    생긴 행: " + ", ".join("%s:%d" % (m.split("\\")[-1], l[0]) for m, l in born[:12]))
        out.append("")
    txt = "\n".join(out)
    if a.out:
        io.open(a.out, "w", encoding="utf-8").write(txt)
        print("리포트: %s" % a.out)
    else:
        print(txt)

    if a.apply:
        today = str(datetime.date.today())
        n = 0
        for k in ("EDITED", "CODECHG", "SHIFTED", "SKEL", "IDENTICAL"):
            for i, s, na, v, ex in rows[k]:
                e = s["exe"]
                if na is None:
                    continue
                newad = "%x" % na
                if newad != e.get("addr"):
                    e["addr_prev"] = e.get("addr")
                    e["addr"] = newad
                e["repin"] = "specdiff %s→%s(%s) · %s" % (ov, nv, v, today)
                if k in ("EDITED", "CODECHG"):
                    e["stale"] = "%s %s — 재분석 필요" % (nv, k)
                n += 1
        io.open(SPEC, "w", encoding="utf-8", newline="").write(json.dumps(D, ensure_ascii=False, indent=1))
        print("적용: %d개 명세 주소 갱신 (EDITED %d · CODECHG %d 는 exe.stale 표시)" % (n, len(rows["EDITED"]), len(rows["CODECHG"])))
        print(u"다음: python MIG\\remap061.py --old \"%s\" --new \"%s\" --key addr_prev --apply   (구조체 오프셋 이동 반영)" % (old, new))


if __name__ == "__main__":
    main()
