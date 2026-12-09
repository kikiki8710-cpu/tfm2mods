"""상세전술 지점 표 생성기 — targets/knobs_<버전>.json + targets/subjects_<버전>.json + 게임 exe → src/sites.rs

하는 일(지점마다):
  1. exe 바이트에서 지점 명령을 디스어셈해 표의 asm·즉치(=기본값 변환)와 대조. 다르면 중단.
  2. 창 = 지점 명령부터 5바이트 이상이 될 때까지의 명령들(E9 rel32 가 들어갈 자리).
     창 안 명령 제약: RIP 상대 메모리·call·ret 금지. 상대 분기(jcc/jmp)는 허용(변형 코드에서 절대 분기로 다시 짠다).
  3. 창 안(첫 바이트 제외)으로 뛰어드는 분기가 없어야 한다:
     ① 포함 함수(.pdata) 전체 선형 디스어셈의 직접 분기 ② 그 함수가 lea 로 가리키는 점프 표(LLVM 상대형·RVA 형 둘 다)
     ③ .text 전체의 rel32 분기 바이트 패턴(E9 / 0F 8x) — 우연 일치도 거절(보수적).
  4. 판단 주체 위치(subjects)를 붙인다. unsupported 지점이 하나라도 있는 전술은 통째로 뺀다(전술 단위 all-or-nothing).

사용: python -X utf8 tools/gen_sites.py --exe <TeamfightManager2.exe> [--ver 0.6.5]
  (-I 는 스크립트 폴더 import 를 막아 gen_extras 를 못 찾는다 — 쓰지 말 것)
패치 대응: 새 버전 knobs/subjects/extra_*_<ver>.json 을 만든 뒤 이 스크립트만 다시 돌린다(소스에 RVA 리터럴을 직접 쓰지 않는다).
  --ver 는 knobs/subjects 뿐 아니라 gen_extras 의 extra_*_<ver>.json 에도 쓰인다.
  ★targets 어디든 "review" 키(track_update.py 초안의 검토 미완 표시)가 있으면 아무것도 쓰지 않고 중단한다.
"""
import argparse, hashlib, json, re, struct, sys
from pathlib import Path

import numpy as np
from capstone import Cs, CS_ARCH_X86, CS_MODE_64, CS_GRP_JUMP, CS_GRP_CALL, CS_GRP_RET
from capstone.x86 import X86_OP_IMM, X86_OP_MEM, X86_REG_RIP

ROOT = Path(__file__).resolve().parent.parent
REGS = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"]
JCC = {"jo": 0, "jno": 1, "jb": 2, "jae": 3, "je": 4, "jne": 5, "jbe": 6, "ja": 7,
       "js": 8, "jns": 9, "jp": 10, "jnp": 11, "jl": 12, "jge": 13, "jle": 14, "jg": 15}


class PE:
    def __init__(self, path):
        self.data = Path(path).read_bytes()
        d = self.data
        pe = struct.unpack_from("<I", d, 0x3c)[0]
        nsec = struct.unpack_from("<H", d, pe + 6)[0]
        opt = pe + 24
        optsz = struct.unpack_from("<H", d, pe + 20)[0]
        self.secs = []
        for i in range(nsec):
            o = opt + optsz + i * 40
            name = d[o:o + 8].rstrip(b"\0").decode()
            vsz, va, rsz, raw = struct.unpack_from("<IIII", d, o + 8)
            self.secs.append((name, va, max(vsz, rsz), raw, rsz))
        # data directory 3 = exception(.pdata)
        ddir = opt + 112
        self.pdata_rva, self.pdata_size = struct.unpack_from("<II", d, ddir + 3 * 8)

    def off(self, rva):
        for _, va, sz, raw, rsz in self.secs:
            if va <= rva < va + sz:
                if rva - va >= rsz:
                    return None
                return raw + rva - va
        return None

    def read(self, rva, n):
        o = self.off(rva)
        return self.data[o:o + n]

    def sec(self, name):
        return next(s for s in self.secs if s[0] == name)

    def functions(self):
        o = self.off(self.pdata_rva)
        n = self.pdata_size // 12
        arr = np.frombuffer(self.data, dtype="<u4", count=n * 3, offset=o).reshape(n, 3)
        return arr[:, 0].astype(np.int64), arr[:, 1].astype(np.int64)


def find_func(starts, ends, rva):
    i = int(np.searchsorted(starts, rva, side="right")) - 1
    if i < 0 or not (starts[i] <= rva < ends[i]):
        return None
    return int(starts[i]), int(ends[i])


def text_rel32_hits(pe, targets):
    """.text 안 E9 rel32 / 0F 8x rel32 패턴 중 target 집합에 닿는 것(우연 일치 포함)."""
    name, va, sz, raw, rsz = pe.sec(".text")
    buf = np.frombuffer(pe.data, dtype=np.uint8, count=rsz, offset=raw)
    tset = np.array(sorted(targets), dtype=np.int64)
    hits = []
    for oplen, mask in ((1, buf == 0xE9), (2, None)):
        if oplen == 1:
            pos = np.nonzero(mask[:-5])[0]
        else:
            pos = np.nonzero((buf[:-6] == 0x0F) & ((buf[1:-5] & 0xF0) == 0x80))[0]
        if pos.size == 0:
            continue
        b = [buf[pos + oplen + k].astype(np.int64) for k in range(4)]
        rel = b[0] | (b[1] << 8) | (b[2] << 16) | (b[3] << 24)
        rel = np.where(rel >= 1 << 31, rel - (1 << 32), rel)
        tgt = va + pos + oplen + 4 + rel
        sel = np.isin(tgt, tset)
        for p, t in zip(pos[sel], tgt[sel]):
            hits.append((int(va + p), int(t)))
    return hits


def parse_tactics_order():
    src = (ROOT / "src" / "tactics.rs").read_text(encoding="utf-8")
    order = re.findall(r'^\s*[vt]\("([a-z0-9_]+)",\s*"([a-z0-9_]+)"', src, re.M)
    return {knob: i for i, (_id, knob) in enumerate(order)}, [k for _i, k in order]


def parse_src(s, caller_depth=0):
    if s is None:
        return "Src::None"
    if isinstance(s, dict) and s.get("kind") == "cache_player":
        # 0.8.0: entity 는 레지스터 이름(구 형식) 또는 src 문자열(stack:0x180 등 · #23 hazard_avoid_padding)
        ent = s['entity']
        ent = f"Src::Reg({REGS.index(ent)})" if ent in REGS else parse_src(ent)
        return f"Src::CachePlayer {{ operation: {REGS.index(s['operation'])}, entity: &{ent}, team_stack: {int(s['team_stack'],16):#x} }}"
    if isinstance(s, dict) and s.get("kind") == "cache_slot":
        fields=[]
        for field in ('cache','team','pos','entity'):
            val=s.get(field)
            if isinstance(val,dict):
                raise SystemExit("cache_slot은 scalar source만 허용")
            if field!='entity' and val is None:
                raise SystemExit(f"cache_slot {field} 누락")
            fields.append(f"{field}: &{parse_src(val)}")
        return f"Src::CacheSlot {{ {', '.join(fields)} }}"
    if isinstance(s, dict) and s.get("kind") == "caller":
        if caller_depth>=2:
            raise SystemExit("caller source는 최대2단계")
        cases = []
        for case in s["cases"]:
            cases.append(f"Caller {{ ret_rva: {int(case['ret_rva'], 16):#x}, src: {parse_src(case['src'],caller_depth+1)} }}")
        return f"Src::Caller({int(s['return_off'], 16):#x}, &[{', '.join(cases)}])"
    p = s.split(":")
    if p[0] == "const":
        return f"Src::Const({int(p[1],0):#x})"
    if p[0] == "reg":
        return f"Src::Reg({REGS.index(p[1])})"
    if p[0] == "stack":
        return f"Src::Stack({int(p[1], 16):#x})"
    if p[0] == "mem":
        return f"Src::Mem({REGS.index(p[1])}, {int(p[2], 16):#x})"
    if p[0] == "stackmem":
        return f"Src::StackMem({int(p[1], 16):#x}, {int(p[2], 16):#x})"
    if p[0] == "mem2":
        return f"Src::Mem2({REGS.index(p[1])}, {int(p[2],16):#x}, {int(p[3],16):#x})"
    raise SystemExit(f"알 수 없는 src 형식: {s}")


def imm_limit(insn, imm_at, width):
    """즉치 자리에 넣을 수 있는 최대값(부호 확장 고려)."""
    b = insn.bytes
    op = b[1] if b[0] in (0x48, 0x49, 0x4c, 0x4d) else b[0]
    if width == 1:
        # 83 /x ib · 6B ib · disp8(lea) = 부호 확장 → 0..127
        if op in (0x83, 0x6B, 0x8D) or insn.mnemonic in ("cmp", "imul", "add", "lea"):
            return 127
        return 255
    if width == 4:
        return (1 << 31) - 1 if (b[0] & 0xF8) == 0x48 else (1 << 32) - 1
    return (1 << 63) - 1


def tf_of(s):
    # "'v', 0" / "'sq1'," / "'toggle', ..."
    s = s.strip()
    if s.startswith("'sq1'"):
        return ("sq1", 0)
    m = re.match(r"'v',\s*(-?\d+)", s)
    if m:
        return ("v", int(m.group(1)))
    if s.startswith("'toggle'"):
        m = re.fullmatch(r"'toggle',\s*b'\\x([0-9a-fA-F]{2})',\s*b'\\x([0-9a-fA-F]{2})'", s)
        if not m:
            raise ValueError(f"invalid branch toggle: {s}")
        return ("toggle", (int(m[1], 16), int(m[2], 16)))
    return ("other", s)


def dynamic_instruction(ins):
    """임시 레지스터(r11 · 피연산자가 r11 이면 r10)에 읽은 동적 즉치로 첫 명령을 실행. 임시/플래그/원래 rsp 보존."""
    from capstone.x86 import X86_OP_REG
    def regno(op):
        name = ins.reg_name(op.reg)
        aliases = {"eax": "rax", "ecx": "rcx", "edx": "rdx"}
        return REGS.index(aliases.get(name, name))
    ops = ins.operands
    used = {regno(o) for o in ops if o.type == X86_OP_REG}
    # 0.7.2 기지 방어 lane2 창이 `cmp r11,5` 라 r11 을 피연산자로 쓰는 창이 생겼다 → 그때만 r10 을 임시로.
    tmp = 10 if 11 in used else 11
    if tmp in used:
        raise ValueError("r10+r11 operands refused")
    # push tmp; mov tmp,[rsp-8] (진입 rsp-16의 콜백 결과)
    code = bytearray([0x41, 0x50 | (tmp & 7), 0x4c, 0x8b, 0x44 | ((tmp & 7) << 3), 0x24, 0xf8])
    def rr(opcode, dst, src=tmp, wide=True):
        code.extend([0x40 | (8 if wide else 0) | (4 if src >= 8 else 0) | (1 if dst >= 8 else 0),
                     opcode, 0xc0 | ((src & 7) << 3) | (dst & 7)])
    if ins.mnemonic in ("cmp", "add") and ops[0].type == X86_OP_REG:
        rr(0x39 if ins.mnemonic == "cmp" else 0x01, regno(ops[0]))
    elif ins.mnemonic == "cmp" and ops[0].type == X86_OP_MEM:
        m = ops[0].mem
        if m.index or ins.reg_name(m.base) not in ("rbp", "rsp"):
            raise ValueError("unsupported cmp memory")
        base = ins.reg_name(m.base)
        code.extend([0x4c, 0x39, 0x80 | ((tmp & 7) << 3) | (5 if base == "rbp" else 4)])
        if base == "rsp": code.append(0x24)
        code.extend(struct.pack("<i", m.disp + (8 if base == "rsp" else 0)))
    elif ins.mnemonic in ("mov", "movabs"):
        rr(0x89, regno(ops[0]), wide=ops[0].size == 8)
    elif ins.mnemonic == "imul":
        dst, src = regno(ops[0]), regno(ops[1])
        if dst != src: rr(0x89, dst, src)
        code.extend([0x4d if dst >= 8 else 0x49, 0x0f, 0xaf, 0xc0 | ((dst & 7) << 3) | (tmp & 7)])
    elif ins.mnemonic == "lea":
        m = ops[1].mem
        if m.index or ins.reg_name(m.base) != "rdx": raise ValueError("unsupported lea")
        code.append(0x9c)  # lea는 플래그 불변
        rr(0x89, regno(ops[0]), 2)
        rr(0x01, regno(ops[0]))
        code.append(0x9d)
    else:
        raise ValueError(f"unsupported dynamic instruction: {ins.mnemonic}")
    code.extend([0x41, 0x58 | (tmp & 7)])
    return bytes(code)


def review_hits(node, path, out):
    """targets JSON 안의 "review" 키 위치를 모은다(track_update.py 초안의 검토 미완 표시)."""
    if isinstance(node, dict):
        for k, v in node.items():
            if k == "review":
                out.append(f"{path}.review = {json.dumps(v, ensure_ascii=False)[:160]}")
            review_hits(v, f"{path}.{k}", out)
    elif isinstance(node, list):
        for i, v in enumerate(node):
            review_hits(v, f"{path}[{i}]", out)


def review_guard(ver):
    """검토가 안 끝난 초안(review 키)이 빌드로 새지 않게 — 하나라도 있으면 아무것도 쓰기 전에 중단."""
    tdir = ROOT / "tools" / "targets"
    names = [f"knobs_{ver}.json", f"subjects_{ver}.json"] + [f"extra_{p}_{ver}.json" for p in ("lane", "combat", "ops", "verified")]
    hits = []
    for nm in names:
        p = tdir / nm
        if p.exists():
            review_hits(json.loads(p.read_text(encoding="utf-8")), nm, hits)
    if hits:
        raise SystemExit(f"검토 미완(review 키) {len(hits)}건 — 사람 판정 후 review 키를 지우고 다시 실행:\n" + "\n".join(hits))


def main():
    import gen_extras
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True)
    ap.add_argument("--ver", default="0.6.5")
    ap.add_argument("--out", default=str(ROOT / "src" / "sites.rs"))
    a = ap.parse_args()
    review_guard(a.ver)
    gen_extras.write_catalog(a.ver)
    knobs = json.loads((ROOT / "tools" / "targets" / f"knobs_{a.ver}.json").read_text(encoding="utf-8"))
    subj = json.loads((ROOT / "tools" / "targets" / f"subjects_{a.ver}.json").read_text(encoding="utf-8"))
    pe = PE(a.exe)
    sha = hashlib.sha256(pe.data).hexdigest().upper()
    if sha != knobs["exe_sha256"].upper():
        raise SystemExit(f"exe sha 불일치: {sha} != {knobs['exe_sha256']}")
    order, order_list = parse_tactics_order()
    starts, ends = pe.functions()
    md = Cs(CS_ARCH_X86, CS_MODE_64)
    md.detail = True

    patches, unsupported, log = [], [], []
    interior_all = {}
    func_cache = {}
    for k in knobs["knobs"]:
        kid = k["id"]
        if kid not in order:
            raise SystemExit(f"tactics.rs 에 없는 노브: {kid}")
        t = order[kid]
        bad = [subj["sites"].get(s["rva"], {}).get("unsupported") for s in k["sites"]]
        missing = [s["rva"] for s in k["sites"] if s["rva"] not in subj["sites"]]
        if missing:
            raise SystemExit(f"{kid}: subjects 에 없는 지점 {missing}")
        if any(bad):
            unsupported.append((kid, next(b for b in bad if b)))
            log.append(f"[미지원] {kid}: {next(b for b in bad if b)}")
            continue
        tbv = subj.get("toggle_by_value", {}).get(kid)
        for s in k["sites"]:
            if s.get("form") == "extra":
                # 추가 검사 창(즉치 없는 자리에 검사를 더하는 창): extras 와 같은 검증(gen_extras.build_site) +
                # 첫 명령 asm 대조 + calc 필수. 판단 주체는 다른 노브 지점처럼 subjects 에서 읽는다.
                sj = subj["sites"][s["rva"]]
                if "calc" not in s["tf"]:
                    raise SystemExit(f"{kid} {s['rva']}: 추가 검사 창은 calc 변환만 허용")
                rv = int(s["rva"], 16)
                fi = next(md.disasm(pe.read(rv, 16), 0x140000000 + rv))
                if f"{fi.mnemonic} {fi.op_str}".strip() != s["first_asm"] or fi.size != s["first_len"]:
                    raise SystemExit(f"{kid} {s['rva']}: 첫 명령 불일치 '{fi.mnemonic} {fi.op_str}' != '{s['first_asm']}'")
                patches.append(gen_extras.build_site(pe, md, starts, ends, func_cache, interior_all, log, t,
                                                     f"{kid}@{s['rva']}", s, sj["src"], sj.get("team_chk"), f"[추가검사창] {kid}"))
                continue
            value_rva = int(s["rva"], 16)
            sj = subj["sites"][s["rva"]]
            rva=int(sj.get('patch_start',s['rva']),16)
            insns = list(md.disasm(pe.read(rva,64),0x140000000+rva))
            prefix_len=value_rva-rva
            first=next((i for i in insns if i.address==0x140000000+value_rva),None)
            if first is None or prefix_len<0:
                raise SystemExit(f"{kid}: immediate is not on a patch instruction boundary")
            prefix=b''.join(bytes(i.bytes) for i in insns if i.address<first.address)
            if prefix_len:
                # e3f의 공통 후속 e43은 다른 경로도 진입한다. 검증된 xor2B를
                # 앞에 포함하면 cmp4B 뒤의 공유 명령은 창 밖에 남는다.
                if prefix!=bytes.fromhex(sj.get('prefix_hex','')) or prefix!=b'\x31\xd2':
                    raise SystemExit(f"{kid}: only the verified xor edx,edx prefix is supported")
            asm = f"{first.mnemonic} {first.op_str}".strip()
            if first.group(CS_GRP_JUMP) and first.operands and first.operands[0].type==X86_OP_IMM:
                asm=f"{first.mnemonic} {first.operands[0].imm-0x140000000:#x}"
            if asm != s["asm"]:
                raise SystemExit(f"{kid} {s['rva']}: asm 불일치 '{asm}' != '{s['asm']}'")
            tf = tf_of(s["tf"])
            if tf[0] == "other":
                raise SystemExit(f"{kid} {s['rva']}: 지원하지 않는 변환 {s['tf']}")
            imm_at, width = s["imm_at"], s["width"]
            cur = int.from_bytes(first.bytes[imm_at:imm_at + width], "little")
            exp = (k["default"] + tf[1]) if tf[0] == "v" else (tf[1][0] if tf[0] == "toggle" else k["default"] ** 2 + 1)
            if cur != exp:
                raise SystemExit(f"{kid} {s['rva']}: 즉치 {cur} != 기본값 변환 {exp}")
            # 창
            win, ln = [], 0
            for ins in insns:
                win.append(ins)
                ln += ins.size
                if ln >= max(5,prefix_len+first.size):
                    break
            branches, fields = [], []
            off = 0
            for ins in win:
                for op in ins.operands:
                    if op.type == X86_OP_MEM and op.mem.base == X86_REG_RIP:
                        raise SystemExit(f"{kid} {s['rva']}: 창 안 RIP 상대 명령 {ins.mnemonic} {ins.op_str}")
                if ins.group(CS_GRP_CALL) or ins.group(CS_GRP_RET):
                    raise SystemExit(f"{kid} {s['rva']}: 창 안 call/ret {ins.mnemonic}")
                if ins.group(CS_GRP_JUMP):
                    if ins.mnemonic not in JCC and ins.mnemonic != "jmp":
                        raise SystemExit(f"{kid} {s['rva']}: 창 안 지원 안 되는 분기 {ins.mnemonic}")
                    if not ins.operands or ins.operands[0].type != X86_OP_IMM:
                        raise SystemExit(f"{kid} {s['rva']}: 간접 분기 {ins.op_str}")
                    cc = JCC.get(ins.mnemonic)
                    branches.append((off, ins.size, cc, ins.operands[0].imm - 0x140000000))
                off += ins.size
            winbytes = b"".join(bytes(i.bytes) for i in win)
            lim = imm_limit(first, imm_at, width)
            if tf[0] == "sq1":
                tfrs = "Tf::Sq1"
            elif tf[0] == "toggle":
                on, off = tf[1]
                if first.mnemonic not in JCC or first.size != 2 or off != 0xeb or on != (0x70 | JCC[first.mnemonic]):
                    raise SystemExit(f"{kid}: toggle must be a verified short Jcc -> JMP")
                tfrs = f"Tf::Map {{ on: {on}, off: {off} }}"
            elif tbv:
                tfrs = f"Tf::Map {{ on: {tbv['on']}, off: {tbv['off']} }}"
            else:
                tfrs = f"Tf::Add({tf[1]})"
            fields.append(f"Field {{ off: {prefix_len+imm_at}, width: {width}, tf: {tfrs}, max: {lim} }}")
            interior = set(range(rva + 1, rva + len(winbytes)))
            fn = find_func(starts, ends, rva)
            if fn is None:
                raise SystemExit(f"{kid} {s['rva']}: .pdata 함수 없음")
            # ① 함수 안 직접 분기 ② 점프 표
            if fn not in func_cache:
                body = pe.read(fn[0], fn[1] - fn[0])
                tg = set()
                for ins in md.disasm(body, 0x140000000 + fn[0]):
                    if ins.group(CS_GRP_JUMP) or ins.group(CS_GRP_CALL):
                        if ins.operands and ins.operands[0].type == X86_OP_IMM:
                            tg.add(ins.operands[0].imm - 0x140000000)
                    if ins.mnemonic == "lea" and len(ins.operands) == 2 and ins.operands[1].type == X86_OP_MEM \
                            and ins.operands[1].mem.base == X86_REG_RIP:
                        tb = ins.address + ins.size + ins.operands[1].mem.disp - 0x140000000
                        raw = pe.read(tb, 4 * 2048) if pe.off(tb) is not None else b""
                        # 표는 연속이다 — 첫 항목으로 해석(상대형/RVA형)을 정하고, 함수 밖 항목이 나오면 끝.
                        mode = None
                        for j in range(len(raw) // 4):
                            e = struct.unpack_from("<i", raw, 4 * j)[0]
                            rel_ok, abs_ok = fn[0] <= tb + e < fn[1], fn[0] <= e < fn[1]
                            if mode is None:
                                mode = "rel" if rel_ok else ("abs" if abs_ok else None)
                                if mode is None:
                                    break
                            cand = tb + e if mode == "rel" else e
                            if not (fn[0] <= cand < fn[1]):
                                break
                            tg.add(cand)
                func_cache[fn] = tg
            hit = interior & func_cache[fn]
            if hit:
                raise SystemExit(f"{kid} {s['rva']}: 창 안으로 분기 {sorted(hex(h) for h in hit)} (함수 {fn[0]:#x})")
            for h in interior:
                interior_all[h] = (kid, s["rva"])
            patches.append(dict(name=f"{kid}@{s['rva']}", tactic=t, rva=rva, win=winbytes, fields=fields,
                                branches=branches, src=parse_src(sj["src"]), chk=parse_src(sj.get("team_chk")),
                                asm=asm, func=fn[0], first_len=prefix_len+first.size, dynamic=b"" if tf[0] == "toggle" else prefix+dynamic_instruction(first)))
            log.append(f"[창] {kid} {s['rva']} len={len(winbytes)} {' ; '.join(f'{i.mnemonic} {i.op_str}' for i in win)}"
                       f" | 함수 {fn[0]:#x} | 주체 {sj['src']}")
    extra_patches, extra_unsupported = gen_extras.load(pe,sha,md,starts,ends,order,func_cache,interior_all,log,ver=a.ver)
    patches.extend(extra_patches)
    unsupported.extend(extra_unsupported)
    # ③ .text 전체 rel32 패턴
    hits = text_rel32_hits(pe, interior_all.keys())
    if hits:
        for src_rva, tgt in hits:
            log.append(f"[거절] rel32 패턴 {src_rva:#x} → {tgt:#x} ({interior_all[tgt]})")
        raise SystemExit("창 안으로 닿는 rel32 패턴 발견 — 로그 참조:\n" + "\n".join(l for l in log if l.startswith("[거절]")))
    # 창 겹침 검사
    spans = sorted((p["rva"], p["rva"] + len(p["win"]), p["name"]) for p in patches)
    for (a0, a1, an), (b0, b1, bn) in zip(spans, spans[1:]):
        if b0 < a1:
            raise SystemExit(f"창 겹침: {an} / {bn}")

    out = ["// 자동 생성 — tools/gen_sites.py (손으로 고치지 말 것). 원천 = tools/targets/knobs_{0}.json + subjects_{0}.json".format(a.ver),
           "#![allow(clippy::all)]",
           "use crate::micro::{Branch, Caller, Field, Patch, Src, Tf};",
           f'pub const GAME_VERSION: &str = "{a.ver}";',
           f'pub const EXE_SHA256: &str = "{sha}";',
           "pub static PATCHES: &[Patch] = &["]
    for p in patches:
        br = ", ".join(f"Branch {{ off: {o}, len: {l}, cc: {('Some(%d)' % c) if c is not None else 'None'}, target_rva: {tg:#x} }}"
                       for o, l, c, tg in p["branches"])
        out.append(f'    // {p["asm"]} (함수 {p["func"]:#x})')
        out.append(f'    Patch {{ name: "{p["name"]}", tactic: {p["tactic"]}, rva: {p["rva"]:#x}, '
                   f'win: &[{", ".join(f"0x{b:02x}" for b in p["win"])}], fields: &[{", ".join(p["fields"])}], '
                   f'branches: &[{br}], src: {p["src"]}, team_chk: {p["chk"]}, first_len: {p["first_len"]}, '
                   f'dynamic: &[{", ".join(f"0x{b:02x}" for b in p["dynamic"])}] }},')
    out.append("];")
    out.append("/// 이번 버전에서 판단 주체를 못 잡아 원본으로 두는 전술(노브 id, 이유).")
    out.append("pub static UNSUPPORTED: &[(&str, &str)] = &[")
    for kid, why in unsupported:
        out.append(f'    ("{kid}", "{why}"),')
    out.append("];")
    Path(a.out).write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    (ROOT / "tools" / f"gen_sites_{a.ver}.log.txt").write_text("\n".join(log) + "\n", encoding="utf-8", newline="\n")
    print(f"지점 {len(patches)} · 미지원 전술 {len(unsupported)} · 지원 전술 {len({p['tactic'] for p in patches})} → {a.out}")


if __name__ == "__main__":
    main()
