"""Build and package both Windows variants of the in-game battle lab."""

import argparse
import json
import subprocess
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


PROJECT = Path(__file__).resolve().parent
MOD_PREFIX = "mods/tfm2_ingame_lab"
RUNTIME_FILES = (
    "Workbench.exe",
    "lab_worker.exe",
    "Microsoft.Web.WebView2.Core.dll",
    "Microsoft.Web.WebView2.WinForms.dll",
    "WebView2Loader.dll",
)


def build(cargo, project, target, feature):
    subprocess.run(
        [cargo, "build", "--offline", "--release", "--manifest-path", str(project / "Cargo.toml"),
         "--target-dir", str(target), feature],
        check=True,
    )
    return target / "release"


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
    sylas_metadata = json.loads((args.sylas_mod / "mod.mod_info").read_text(encoding="utf-8-sig"))
    if sylas_metadata.get("mod_id") != "sylas":
        parser.error("--sylas-mod must point to the Sylas mod folder")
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
            package_metadata["description"] += " 사일러스 궁 구경과 시전 구간 반복을 포함합니다."
        package = args.out / f"tfm2_ingame_lab-{variant}-v{metadata['version']}.zip"
        with ZipFile(package, "w", compression=ZIP_DEFLATED) as archive:
            archive.writestr(f"{MOD_PREFIX}/mod.mod_info", json.dumps(package_metadata, ensure_ascii=False, indent=2) + "\n")
            archive.writestr(f"{MOD_PREFIX}/config/ingame_lab.cfg", "Arena\n")
            archive.write(native / "tfm2_ingame_lab.dll", f"{MOD_PREFIX}/tfm2_ingame_lab.dll")
            archive.write(workbench / "battle_lab.exe", f"{MOD_PREFIX}/workbench/battle_lab.exe")
            for name in RUNTIME_FILES:
                archive.write(args.runtime / name, f"{MOD_PREFIX}/workbench/{name}")
            if variant == "sylas":
                for file in sorted(args.sylas_mod.rglob("*")):
                    if file.is_file():
                        archive.write(file, f"mods/sylas/{file.relative_to(args.sylas_mod).as_posix()}")
        print(package)


if __name__ == "__main__":
    main()
