#!/usr/bin/env bash
# 2호기(192.168.11.63, subma): 0.8.0 정식 시험 폴더 C:\tfm2_stage\mig080 구성 — 메인 PC 는 읽기만.
# 1호기 setup080.ps1 + install080.ps1 과 같은 모양. 게임 본체 = 메인 PC 정식 설치본(exe 7AA5B130… · SDK 0.8.0)
# 빼는 것: mods(따로 · overlay080.tar + illust) · bundle_unpacked_full · TFM2.gg · 분석 부산물 txt/py
set -u
K=~/.ssh/subpc_ed25519
H=subma@192.168.11.63
S() { ssh -o ConnectTimeout=10 -i "$K" "$H" "$@"; }
INST="/c/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2"
HERE="$(cd "$(dirname "$0")" && pwd)"
SAV="$APPDATA/TeamSamoyed/TeamfightManager2/data"
echo "[1] dirs"; S "mkdir C:\\tfm2_stage\\mig080\\game\\mods C:\\tfm2_stage\\mig080\\logs C:\\tfm2_stage\\mig080\\_in C:\\Users\\subma\\AppData\\Roaming\\TeamSamoyed\\TeamfightManager2\\data 2>nul & echo ok"
echo "[2] game"; tar -cf - -C "$INST" --exclude=./mods --exclude=./bundle_unpacked_full --exclude=./TFM2.gg \
  --exclude=./plan_probe.txt --exclude=./probe_bundle.py --exclude=./scrim_pdd_diag.txt . \
  | S "tar -xf - -C C:/tfm2_stage/mig080/game"; echo "rc=${PIPESTATUS[*]}"
echo "[3] overlay"; S "tar -xf - -C C:/tfm2_stage/mig080/game/mods" < "$HERE/overlay080.tar"; echo "rc=$?"
echo "[4] illust"; tar -cf - -C "$INST/mods/banpick_view_plus" illust | S "tar -xf - -C C:/tfm2_stage/mig080/game/mods/banpick_view_plus"; echo "rc=${PIPESTATUS[*]}"
echo "[5] saves"; ( cd "$SAV" && tar -cf - save_20261203_062756.data save_20261125_231104.data save_20261104_190000.data save_20261123_055607.data ) \
  | S "tar -xf - -C C:/Users/subma/AppData/Roaming/TeamSamoyed/TeamfightManager2/data"; echo "rc=${PIPESTATUS[*]}"
echo done
