from pathlib import Path
root=Path(__file__).resolve().parents[1]
p=root/'viewer/main.mjs'
s=p.read_text(encoding='utf-8')
if "from './terrain.mjs'" in s:raise SystemExit('이미 고정 지형이 연결되어 있습니다.')
s=s.replace("import {createDiagnostics,FrameClock,XRFlow} from './xr-diagnostics.mjs';","import {createDiagnostics,FrameClock,XRFlow} from './xr-diagnostics.mjs';\nimport {buildTerrain} from './terrain.mjs';")
s=s.replace('visible:0,estimated:true','visible:0,estimated:true,fixedStructures:false')
s=s.replace('let replay,assets,landscape;','let replay,assets;')
s=s.replace('[replay,assets,landscape]=','[replay,assets]=')
s=s.replace(",fetch('/cache/scene/manifest.json').then(r=>r.json())",'')
start=s.index(' await Promise.all(landscape.cards.map(')
end=s.index(' const keys=new Set();',start)
s=s[:start]+" await buildTerrain({group:environment,texture,tableHeight:TABLE});\n"+s[end:]
s=s.replace('for(const root of environment.children)root.rotation.y=Math.atan2(localCamera.x-root.position.x,localCamera.z-root.position.z);','')
s=s.replace('v.root.rotation.y=Math.atan2(localCamera.x-v.root.position.x,localCamera.z-v.root.position.z);',"v.root.rotation.y=state.fixedStructures&&(v.meta.kind==='tower'||v.meta.name==='nexus')?0:Math.atan2(localCamera.x-v.root.position.x,localCamera.z-v.root.position.z);")
s=s.replace('window.__viewer={state,seek,toggle,errors,xr,clock,diagnostics,world,',"function setView(degrees,polar=48,distance=3.7){const az=degrees*Math.PI/180,theta=polar*Math.PI/180;camera.position.set(Math.sin(az)*Math.sin(theta)*distance,TABLE+Math.cos(theta)*distance,Math.cos(az)*Math.sin(theta)*distance);controls.target.set(0,TABLE,0);controls.update();}\nwindow.__viewer={state,seek,toggle,errors,xr,clock,diagnostics,world,setView,controls,")
p.write_text(s,encoding='utf-8')
(root/'tools/prepare_scene.py').write_text('"""로컬 원본 그림을 고정된 3D 지형으로 준비한다."""\nfrom pathlib import Path\nimport runpy\nrunpy.run_path(str(Path(__file__).with_name("build_terrain.py")),run_name="__main__")\n',encoding='utf-8')
print('고정 지형 연결 완료')
