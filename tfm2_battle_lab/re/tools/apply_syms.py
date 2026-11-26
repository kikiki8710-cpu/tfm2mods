import json, sys, requests
from collections import Counter

SRV = "http://127.0.0.1:8081/"
LEDGER = sys.argv[1]
OUT = sys.argv[2]
SKIP_FIRST = sys.argv[3] if len(sys.argv) > 3 else ""

def get(ep, params):
    r = requests.get(SRV + ep, params=params, timeout=180)
    r.encoding = "utf-8"
    return r.text.strip()

def post(ep, data):
    r = requests.post(SRV + ep, data=data, timeout=180)
    r.encoding = "utf-8"
    return r.text.strip()

def parse_func(cur):
    first = cur.splitlines()[0] if cur else ""
    if not first.startswith("Function: "):
        return None, None
    parts = first[len("Function: "):].split(" at ")
    if len(parts) != 2:
        return None, None
    return parts[0].strip(), parts[1].strip()

led = json.load(open(LEDGER, encoding="utf-8"))
base = int(led["image_base"], 16)
res = []
for s in led["symbols"]:
    addr = "0x%x" % (base + int(s["rva"], 16))
    rec = {"addr": addr, "name": s["name"], "kind": s["kind"]}
    if s["kind"] == "func":
        cur = get("get_function_by_address", {"address": addr})
        rec["before"] = cur.splitlines()[0] if cur else ""
        curname, entry = parse_func(cur)
        if curname is None:
            rec["status"] = "no_func"
        else:
            rec["entry"] = entry
            if int(entry, 16) != int(addr, 16):
                rec["status"] = "entry_mismatch"
                rec["existing"] = curname
            elif curname == s["name"]:
                rec["status"] = "already"
            elif curname.startswith("FUN_"):
                r = post("rename_function_by_address", {"function_address": addr, "new_name": s["name"]})
                rec["rename_resp"] = r
                rec["status"] = "renamed" if "successfully" in r else "rename_failed"
            else:
                rec["status"] = "conflict"
                rec["existing"] = curname
    else:
        r = post("renameData", {"address": addr, "newName": s["name"]})
        rec["rename_resp"] = r
        rec["status"] = "data_attempted"
    cmt = "[battle_lab 0.7.3 · 확신도 %s] %s" % (s["confidence"], s["evidence"])
    if rec["status"] not in ("no_func", "entry_mismatch", "conflict"):
        rec["comment_resp"] = post("set_disassembly_comment", {"address": addr, "comment": cmt})
    res.append(rec)

json.dump(res, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print(len(res), Counter(r["status"] for r in res))
print(Counter(r.get("comment_resp", "-") for r in res))
for r in res:
    if r["status"] not in ("renamed", "data_attempted"):
        print(r)
