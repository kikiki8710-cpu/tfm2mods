"""Build and package both Windows variants of the in-game battle lab.

zip 규격(v0.7.2~ · 2026-12-02 tfm2mods 관례에 맞춤):
- 기본판   = <out>/tfm2_ingame_lab.zip        루트 `tfm2_ingame_lab/` 한 겹
- 사일러스판 = <out>/tfm2_ingame_lab_sylas.zip  루트 `tfm2_ingame_lab/` + `sylas/`
  (사용자는 zip 을 게임의 `mods/` 폴더에 풀면 된다)
★공개 배포 = 기본판만(`release\<게임버전>\tfm2_ingame_lab.zip`). 사일러스판은 유저 개인용이라
  release 폴더·드라이브·창작마당에 올리지 않는다(유저 지시 2026-12-02).
동봉 사일러스 검사: mod_id 가 sylas 인지 · deps 가 비어 있으면 이 모드의 base 의존성을 넣고, 다른 값이면 중단 ·
백업(`_bak*` 폴더·`*.bak*` 파일)과 로그는 넣지 않는다. 기본 설정 `Arena` 는 기록 파일을 만들지 않는다.
"""

import argparse
import json
import subprocess
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


PROJECT = Path(__file__).resolve().parent
MOD_ID = "tfm2_ingame_lab"
RUNTIME_FILES = (
    "Workbench.exe",
    "lab_worker.exe",
    "Microsoft.Web.WebView2.Core.dll",
    "Microsoft.Web.WebView2.WinForms.dll",
    "WebView2Loader.dll",
)
SKIP_SUFFIXES = (".log", ".pdb")


def build(cargo, project, target, feature):
    subprocess.run(
        [cargo, "build", "--offline", "--release", "--manifest-path", str(project / "Cargo.toml"),
         "--target-dir", str(target), feature],
        check=True,
    )
    return target / "release"


def skipped(rel):
    parts = rel.parts
    if any(part.lower().startswith("_bak") for part in parts):
        return True
    name = parts[-1].lower()
    return ".bak" in name or name.endswith(SKIP_SUFFIXES)


def sylas_files(folder, base_deps):
    info = json.loads((folder / "mod.mod_info").read_text(encoding="utf-8-sig"))
    if info.get("mod_id") != "sylas":
        raise SystemExit(f"--sylas-mod is not the Sylas mod folder: {folder}")
    deps = info.get("dependencies") or []
    if not deps:
        info["dependencies"] = base_deps
    elif deps != base_deps:
        raise SystemExit(f"Sylas dependencies {deps} do not match {base_deps}")
    files, dropped = [], []
    for file in sorted(folder.rglob("*")):
        if not file.is_file():
            continue
        rel = file.relative_to(folder)
        if rel.as_posix() == "mod.mod_info":
            continue
        (dropped if skipped(rel) else files).append(rel)
    return info, files, dropped


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--runtime", required=True, type=Path, help="Folder with Workbench, worker and WebView2 binaries")
    parser.add_argument("--sylas-mod", required=True, type=Path, help="Game-version-matched Sylas mod folder")
    parser.add_argument("--cargo", default="cargo")
    parser.add_argument("--project", default=PROJECT, type=Path)
    parser.add_argument("--workbench", type=Path, help="Workbench app crate, defaults to workbench/app under the project")
    args = parser.parse_args()

    metadata = json.loads((args.project / "mod.mod_info").read_text(encoding="utf-8-sig"))
    wb_project = args.workbench or args.project / "workbench" / "app"
    sylas_info, sylas_rel, sylas_dropped = sylas_files(args.sylas_mod, metadata["dependencies"])
    for rel in sylas_dropped:
        print(f"skip sylas/{rel.as_posix()}")
    for name in RUNTIME_FILES:
        if not (args.runtime / name).is_file():
            parser.error(f"Runtime file missing: {args.runtime / name}")

    args.out.mkdir(parents=True, exist_ok=True)
    for variant, feature in (("basic", "--no-default-features"), ("sylas", "--features=sylas-showcase")):
        target = args.out / "build" / variant
        native = build(args.cargo, args.project, target / "native", feature)
        workbench = build(args.cargo, wb_project, target / "workbench", feature)
        package_metadata = dict(metadata)
        if variant == "sylas":
            package_metadata["name"] += " (사일러스)"
            package_metadata["description"] += (
                " 사일러스 궁 구경과 시전 구간 반복을 포함합니다."
                " 함께 든 sylas 폴더는 설치된 사일러스 모드를 이 판으로 바꿉니다."
            )
        package = args.out / (f"{MOD_ID}.zip" if variant == "basic" else f"{MOD_ID}_sylas.zip")
        with ZipFile(package, "w", compression=ZIP_DEFLATED) as archive:
            archive.writestr(f"{MOD_ID}/mod.mod_info", json.dumps(package_metadata, ensure_ascii=False, indent=2) + "\n")
            archive.writestr(f"{MOD_ID}/config/ingame_lab.cfg", "Arena\n")
            archive.write(native / f"{MOD_ID}.dll", f"{MOD_ID}/{MOD_ID}.dll")
            archive.write(workbench / "battle_lab.exe", f"{MOD_ID}/workbench/battle_lab.exe")
            for name in RUNTIME_FILES:
                # The game discovers native mod DLLs recursively under the mod.
                packaged_name = f"{name}.payload" if name.endswith(".dll") else name
                archive.write(args.runtime / name, f"{MOD_ID}/workbench/{packaged_name}")
            if variant == "sylas":
                archive.writestr("sylas/mod.mod_info", json.dumps(sylas_info, ensure_ascii=False) + "\n")
                for rel in sylas_rel:
                    archive.write(args.sylas_mod / rel, f"sylas/{rel.as_posix()}")
        print(package)


if __name__ == "__main__":
    main()
