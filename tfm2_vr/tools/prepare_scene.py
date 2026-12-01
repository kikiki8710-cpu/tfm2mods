"""로컬 원본 그림을 고정된 3D 지형으로 준비한다."""
from pathlib import Path
import runpy
runpy.run_path(str(Path(__file__).with_name("build_terrain.py")),run_name="__main__")
