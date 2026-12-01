import * as THREE from 'three';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
import {Replay} from './replay.mjs';
import {chooseAnimation,animationTag,sampleAnimation,disappearedRows} from './animation.mjs';
import {createDiagnostics,FrameClock,XRFlow} from './xr-diagnostics.mjs';
import {buildTerrain} from './terrain.mjs';
import {defaults as pitchDefaults,updateSpriteFacing} from './sprite-pitch.mjs';

const $=s=>document.querySelector(s),TABLE=.76,MAP=2.4,PIXEL=MAP/1280;
const diagnostics=createDiagnostics('viewer'),clock=new FrameClock();
const canvas=$('#scene'),gl=canvas.getContext('webgl2',{antialias:true,alpha:false,xrCompatible:true});
if(!gl)throw new Error('WebGL2 컨텍스트를 만들지 못했습니다.');
const renderer=new THREE.WebGLRenderer({canvas,context:gl,antialias:true,alpha:false});
renderer.setPixelRatio(Math.min(devicePixelRatio,2));renderer.xr.enabled=true;renderer.xr.setReferenceSpaceType('local-floor');renderer.outputColorSpace=THREE.SRGBColorSpace;
const scene=new THREE.Scene(),camera=new THREE.PerspectiveCamera(42,1,.01,40);
const world=new THREE.Group();scene.add(world);
const rig=new THREE.Group();scene.add(rig);rig.add(camera);
const controls=new OrbitControls(camera,renderer.domElement);controls.enableDamping=true;controls.minDistance=1.2;controls.maxDistance=4.5;controls.minPolarAngle=.15;controls.maxPolarAngle=1.42;controls.minAzimuthAngle=-Math.PI/2+.05;controls.maxAzimuthAngle=Math.PI/2-.05;controls.enablePan=false;
function resetView(){rig.position.set(0,0,0);world.position.set(0,0,0);world.rotation.y=0;camera.position.set(0,2.9,2.8);camera.updateProjectionMatrix();controls.target.set(0,TABLE,0);controls.update();}
resetView();
const ambient=new THREE.HemisphereLight(0xd4eee7,0x17252a,2.1);scene.add(ambient);
const sun=new THREE.DirectionalLight(0xffe9c6,2.5);sun.position.set(-2,5,2);scene.add(sun);
const box=(w,h,d,color,x,y,z)=>{const m=new THREE.Mesh(new THREE.BoxGeometry(w,h,d),new THREE.MeshStandardMaterial({color,roughness:.75}));m.position.set(x,y,z);world.add(m);return m;};
box(2.52,.12,2.52,0x334b4a,0,TABLE-.065,0);box(2.4,.035,2.4,0x354b42,0,TABLE-.025,0);box(.62,.66,.62,0x1a3035,0,.33,0);
const floor=new THREE.Mesh(new THREE.PlaneGeometry(40,40),new THREE.MeshStandardMaterial({color:0x071116,roughness:1}));floor.rotation.x=-Math.PI/2;floor.position.y=-.015;scene.add(floor);
scene.fog=new THREE.Fog(0x0e191f,4,11);
scene.background=new THREE.Color(0x0e191f);
const xrGround=new THREE.Group();scene.add(xrGround);xrGround.visible=false;
const brightFloor=new THREE.Mesh(new THREE.PlaneGeometry(40,40),new THREE.MeshBasicMaterial({color:0x9eb6bf}));brightFloor.rotation.x=-Math.PI/2;brightFloor.position.y=-.012;xrGround.add(brightFloor);
const grid=new THREE.GridHelper(40,80,0x3c667c,0x7895a3);grid.position.y=-.01;xrGround.add(grid);
const environment=new THREE.Group();world.add(environment);
const textureLoader=new THREE.TextureLoader(),texturePromises=new Map();
function texture(url){if(!texturePromises.has(url))texturePromises.set(url,textureLoader.loadAsync(url).then(t=>{t.colorSpace=THREE.SRGBColorSpace;t.magFilter=THREE.NearestFilter;t.minFilter=THREE.NearestFilter;t.generateMipmaps=false;return t;}));return texturePromises.get(url);}
async function flat(url,height){const tex=await texture(url),mesh=new THREE.Mesh(new THREE.PlaneGeometry(MAP,MAP),new THREE.MeshBasicMaterial({map:tex,transparent:true,depthWrite:false}));mesh.rotation.x=-Math.PI/2;mesh.position.y=height;mesh.renderOrder=Math.round((height-TABLE)*10000);world.add(mesh);}
const state={ready:false,time:1800,playing:false,speed:1,loading:false,lastTick:-1,visible:0,estimated:true,fixedStructures:false,pitchEnabled:true};
let pitchConfig={...pitchDefaults};fetch('/viewer/sprite_pitch.json').then(r=>r.json()).then(c=>pitchConfig={...pitchDefaults,...c}).catch(()=>{});
const avatars=new Map(),healthMembers=new Map(),errors=[];
const fail=e=>{const message=e?.message||String(e);errors.push(message);state.lastError=message;$('#error').textContent=message;$('#error').hidden=false;diagnostics.log('application_error',{message});console.error(e);};
window.addEventListener('unhandledrejection',e=>fail(e.reason));
const clockText=t=>`${String(Math.floor(t/3600)).padStart(2,'0')}:${String(Math.floor(t/60)%60).padStart(2,'0')}`;
let replay,assets;
function keyFor(meta,team){
 if(meta.kind==='champion')return 'champions/'+meta.name;
 if(meta.name==='small_jiangshi')return 'champions/jiangshi';
 if(meta.kind==='tower'||meta.name==='nexus')return 'ingame/'+(team===0?'blue':'red')+'_'+meta.name;
 if(meta.kind==='minion')return 'UI_aseprite/minion';
 return 'ingame/'+meta.name.replace('_monster','').replace('epic','epic');
}
function makeAvatar(id,meta,team){
 const key=keyFor(meta,team),sprite=assets.sprites[key];if(!sprite)throw Error('스프라이트 키 누락: '+key);
 const atlas=loadedTextures.get(sprite.sheet).clone();atlas.needsUpdate=true;
 const root=new THREE.Group();world.add(root);
 const mesh=new THREE.Mesh(new THREE.PlaneGeometry(1,1),new THREE.MeshBasicMaterial({map:atlas,alphaTest:.15,side:THREE.DoubleSide}));mesh.rotation.x=0;root.add(mesh);
 const shadow=new THREE.Mesh(new THREE.CircleGeometry(meta.kind==='minion'?.012:.022,20),new THREE.MeshBasicMaterial({color:0x02070a,transparent:true,opacity:.30,depthWrite:false}));shadow.rotation.x=-Math.PI/2;shadow.scale.y=.52;world.add(shadow);
 const ring=new THREE.Mesh(new THREE.RingGeometry(.018,.021,24),new THREE.MeshBasicMaterial({color:team===0?0x8dc8ed:team===1?0xf1a09b:0x9fa688,transparent:true,opacity:.75,side:THREE.DoubleSide,depthWrite:false}));ring.rotation.x=-Math.PI/2;world.add(ring);ring.visible=meta.kind==='champion';
 const barGroup=new THREE.Group();root.add(barGroup);const bg=new THREE.Mesh(new THREE.PlaneGeometry(.055,.004),new THREE.MeshBasicMaterial({color:0x17252b}));barGroup.add(bg);
 const bar=new THREE.Mesh(new THREE.PlaneGeometry(.051,.002),new THREE.MeshBasicMaterial({color:team===0?0x9bd3ef:team===1?0xe9a4a0:0x9bcb8d}));bar.position.z=.001;barGroup.add(bar);
 const v={id,meta,team,root,mesh,atlas,sprite,shadow,ring,bar,barGroup,anim:{state:'idle',start:0},lastRow:null};avatars.set(id,v);return v;
}
const loadedTextures=new Map();
async function prepare(){
 diagnostics.log('assets_loading_start');
 [replay,assets]=await Promise.all([fetch('/cache/replay/manifest.json').then(r=>r.json()).then(m=>new Replay(m)),fetch('/cache/assets/manifest.json').then(r=>r.json())]);
 state.time=Math.min(state.time,replay.meta.result.ticks);$('#seek').max=replay.meta.result.ticks;
 await Promise.all(['background_5v5','wall_shadow_5v5','bush_shadow_5v5'].map((key,i)=>flat(assets.maps[key].url,TABLE+i*.0003)));
 await buildTerrain({group:environment,texture,tableHeight:TABLE});
 const keys=new Set();for(const meta of Object.values(replay.meta.catalog)){keys.add(keyFor(meta,0));keys.add(keyFor(meta,1));}
 await Promise.all([...keys].map(async key=>{const s=assets.sprites[key];if(!s)throw Error('자산 연결 누락 '+key);loadedTextures.set(s.sheet,await texture(s.sheet));}));
 for(let team=0;team<2;team++)for(const [i,name] of replay.meta.roster[team].entries()){
  const member=document.createElement('div');member.className='member';const img=document.createElement('canvas');img.className='portrait';img.width=28;img.height=28;
  const s=assets.sprites['champions/'+name],f=s.anims.idle.frames[0].data;const ctx=img.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.drawImage(loadedTextures.get(s.sheet).image,f.x,f.y,f.w,f.h,0,0,28,28);
  const info=document.createElement('div');info.className='member-info';const line=document.createElement('div');line.className='member-name';const label=document.createElement('span');label.textContent=({archer:'궁수',dual_blader:'쌍검사',soldier:'군인',gambler:'도박사',knight:'기사',ice_mage:'얼음술사',gunner:'총잡이',lancer:'창기사',jiangshi:'강시',pole_warrior:'봉술가'})[name]||name;
  const number=document.createElement('small');number.textContent='—';line.append(label,number);const bg=document.createElement('div');bg.className='bar';const fill=document.createElement('i');bg.append(fill);info.append(line,bg);member.append(img,info);$(team===0?'#blue-team':'#red-team').append(member);healthMembers.set(team+':'+name,{number,fill});
 }
 await replay.seek(state.time);state.ready=true;$('#loading').hidden=true;window.__viewerReady=true;diagnostics.log('assets_ready',{textures:loadedTextures.size});$('#xr-status').textContent='일반 화면 모드 · 고정된 3D 지형';xr.refresh();
}
function updateAvatar(v,row,next,alpha,tick,previous,nearEnemy){
 const [id,x,y,hp,max,team,alive]=row;
 const nx=next?.[1]??x,ny=next?.[2]??y,teleport=Math.hypot(nx-x,ny-y)>40000;
 const px=THREE.MathUtils.lerp(x,teleport?x:nx,alpha),py=THREE.MathUtils.lerp(y,teleport?y:ny,alpha);
 v.root.position.set((px*.001-480)*PIXEL,TABLE+.002,(py*.001-480)*PIXEL);
 v.shadow.position.set(v.root.position.x,TABLE+.001,v.root.position.z);v.ring.position.set(v.root.position.x,TABLE+.0013,v.root.position.z);
 v.anim=chooseAnimation({row,next,previous,avatar:v,tick,players:previousPlayers,currentPlayers,nearEnemy,discontinuity:Math.abs(tick-state.lastTick)>120});
 const tag=animationTag(v.sprite,v.meta,team,v.anim.state),anim=v.sprite.anims[tag];
 const rect=sampleAnimation(anim,(tick-v.anim.start)/60,v.anim.state!=='dead');
 v.atlas.repeat.set(rect.w/v.sprite.width,rect.h/v.sprite.height);v.atlas.offset.set(rect.x/v.sprite.width,1-(rect.y+rect.h)/v.sprite.height);
 const w=rect.w*PIXEL,h=rect.h*PIXEL;v.mesh.scale.set(w,h,1);v.mesh.position.y=h/2;
 const facing=nx-x;if(Math.abs(facing)>30)v.facing=facing<0?-1:1;v.mesh.scale.x*=v.facing||1;
 const visible=alive||v.anim.state==='dead';v.mesh.visible=visible;v.shadow.visible=!!alive;v.ring.visible=!!alive&&v.meta.kind==='champion';
 v.barGroup.visible=$('#health').checked&&!!alive;v.barGroup.position.y=h+.008;const ratio=max?Math.max(0,hp/max):0;v.bar.scale.x=ratio;v.bar.position.x=-(1-ratio)*.0255;
 v.mesh.material.color.set(alive?0xffffff:0x829190);
 const health=healthMembers.get(team+':'+v.meta.name);if(health&&v.meta.kind==='champion'){health.number.textContent=`${hp} / ${max}`;health.fill.style.width=ratio*100+'%';}
}
let previousRows=new Map(),previousPlayers=new Map(),currentPlayers=new Map(),corpses=new Map();
function frame(pair){
 const {a,b,alpha}=pair,next=new Map(b.entities.map(e=>[e[0],e]));currentPlayers=new Map(a.players);
 if(a.tick!==state.lastTick&&Math.abs(a.tick-state.lastTick)<120)for(const row of disappearedRows(previousRows,a.entities))corpses.set(row[0],{row,tick:a.tick});
 for(const v of avatars.values()){v.root.visible=false;v.shadow.visible=false;v.ring.visible=false;}
 for(const row of a.entities){const id=row[0],meta=replay.meta.catalog[id],v=avatars.get(id)||makeAvatar(id,meta,row[5]);v.root.visible=true;const range=meta.name.startsWith('range')||meta.kind==='tower'?95000:45000;const nearEnemy=a.entities.some(e=>e[0]!==id&&e[6]&&e[5]!==row[5]&&e[5]>=0&&Math.hypot(e[1]-row[1],e[2]-row[2])<range);updateAvatar(v,row,next.get(id),alpha,a.tick,previousRows.get(id),nearEnemy);}
 for(const [id,corpse] of corpses){if(a.tick-corpse.tick>120||next.has(id)){corpses.delete(id);continue;}const v=avatars.get(id);if(v){v.root.visible=true;updateAvatar(v,corpse.row,null,0,a.tick,previousRows.get(id),false);}}
 if(a.tick!==state.lastTick){previousRows=new Map(a.entities.map(e=>[e[0],e]));previousPlayers=currentPlayers;state.lastTick=a.tick;}
 state.visible=a.entities.length;$('#blue-score').textContent=a.kills[0];$('#red-score').textContent=a.kills[1];$('#clock').textContent=clockText(state.time);$('#position').textContent=`${clockText(state.time)} / ${clockText(replay.meta.result.ticks)}`;if(!state.loading)$('#seek').value=state.time;
 updateHud(a);
}
const hudCanvas=document.createElement('canvas');hudCanvas.width=1024;hudCanvas.height=256;const hudTexture=new THREE.CanvasTexture(hudCanvas);hudTexture.colorSpace=THREE.SRGBColorSpace;
const hud=new THREE.Mesh(new THREE.PlaneGeometry(.66,.165),new THREE.MeshBasicMaterial({map:hudTexture,transparent:true,depthTest:false}));hud.renderOrder=1000;scene.add(hud);let hudStamp='';
function updateHud(a){
 if(!a){const message=state.lastError||'불러오는 중 · 로컬 경기 자산을 준비하고 있습니다.';if(hudStamp===message)return;hudStamp=message;const c=hudCanvas.getContext('2d');c.clearRect(0,0,1024,256);c.fillStyle='#16384cf0';c.fillRect(0,0,1024,256);c.fillStyle='#f3f8ff';c.font='bold 36px Malgun Gothic';c.textAlign='center';c.fillText(message.slice(0,48),512,140);hudTexture.needsUpdate=true;return;}
 const stamp=clockText(state.time)+'|'+a.kills.join(':')+'|'+Math.floor(state.time/10);if(stamp===hudStamp)return;hudStamp=stamp;
 const c=hudCanvas.getContext('2d');c.clearRect(0,0,1024,256);c.fillStyle='#12262beb';c.beginPath();c.roundRect(0,0,1024,256,28);c.fill();c.font='bold 38px Malgun Gothic';c.textAlign='center';c.fillStyle='#bce0ef';c.fillText('파랑  '+a.kills[0],220,65);c.fillStyle='#e5efea';c.fillText(clockText(state.time),512,65);c.fillStyle='#efc2bb';c.fillText(a.kills[1]+'  빨강',804,65);
 for(let t=0;t<2;t++){const rows=a.entities.filter(e=>e[5]===t&&replay.meta.catalog[e[0]].kind==='champion');for(let i=0;i<rows.length;i++){const e=rows[i],x=60+t*520+i*87;c.fillStyle='#30454a';c.fillRect(x,100,68,14);c.fillStyle=t===0?'#9ccce5':'#dfa7a1';c.fillRect(x,100,68*(e[4]?e[3]/e[4]:0),14);}}
 c.fillStyle='#baccc7';c.font='25px Malgun Gothic';c.fillText((state.playing?'재생 중':'일시정지')+' · 트리거: 재생/정지 · A/X: 정면 배치 · 쥐기: 10초',512,199);hudTexture.needsUpdate=true;
}
const targetPosition=new THREE.Vector3(),cameraPosition=new THREE.Vector3(),localCamera=new THREE.Vector3(),look=new THREE.Quaternion(),offset=new THREE.Vector3(0,-.23,-.9);
const otherEyePosition=new THREE.Vector3(),otherEyeLook=new THREE.Quaternion();
function followHud(dt){
 const active=renderer.xr.isPresenting?renderer.xr.getCamera():camera;
 if(renderer.xr.isPresenting&&active.cameras.length>=2){active.cameras[0].getWorldPosition(cameraPosition);active.cameras[1].getWorldPosition(otherEyePosition);cameraPosition.add(otherEyePosition).multiplyScalar(.5);active.cameras[0].getWorldQuaternion(look);active.cameras[1].getWorldQuaternion(otherEyeLook);look.slerp(otherEyeLook,.5);}else{active.getWorldPosition(cameraPosition);active.getWorldQuaternion(look);}
 if(![cameraPosition.x,cameraPosition.y,cameraPosition.z,look.x,look.y,look.z,look.w].every(Number.isFinite))return;
 targetPosition.copy(offset).applyQuaternion(look).add(cameraPosition);const blend=1-Math.exp(-Math.max(0,Math.min(.1,Number.isFinite(dt)?dt:0))*5);
 if(![hud.position.x,hud.position.y,hud.position.z,hud.quaternion.x,hud.quaternion.y,hud.quaternion.z,hud.quaternion.w].every(Number.isFinite)){hud.position.copy(targetPosition);hud.quaternion.copy(look);}
 hud.position.lerp(targetPosition,blend);hud.quaternion.slerp(look,blend);hud.visible=renderer.xr.isPresenting;world.updateMatrixWorld(true);localCamera.copy(cameraPosition);world.worldToLocal(localCamera);
 for(const v of avatars.values()){
  if(!v.root.visible)continue;const structure=v.meta.kind==='tower'||v.meta.name==='nexus',delta={x:localCamera.x-v.root.position.x,y:localCamera.y-v.root.position.y,z:localCamera.z-v.root.position.z};
  v.facingState=updateSpriteFacing(v.facingState,delta,dt,{...pitchConfig,sprite_pitch_factor:state.pitchEnabled?pitchConfig.sprite_pitch_factor:0},structure);
  const f=v.facingState,pitch=state.fixedStructures&&structure?0:f.pitch,h=v.mesh.scale.y;
  v.root.rotation.y=state.fixedStructures&&structure?0:f.yaw;v.mesh.rotation.x=-pitch;v.mesh.position.set(0,Math.cos(pitch)*h/2,-Math.sin(pitch)*h/2);
  v.barGroup.position.set(0,Math.cos(pitch)*h+.008,-Math.sin(pitch)*h+.002);v.barGroup.rotation.x=-f.elevation;
 }
}
window.__spritePitch={get config(){return {...pitchConfig};},setConfig:c=>{pitchConfig={...pitchConfig,...c};for(const v of avatars.values())v.facingState=null;},setEnabled:enabled=>{state.pitchEnabled=enabled;for(const v of avatars.values())v.facingState=null;},head:()=>cameraPosition.toArray()};
let seekVersion=0;
async function seek(tick){if(!replay)return;const version=++seekVersion;state.loading=true;try{const target=Math.max(0,Math.min(replay.meta.result.ticks,tick));await replay.seek(target);if(version!==seekVersion)return;state.time=target;state.lastTick=-2;previousRows.clear();previousPlayers.clear();corpses.clear();for(const v of avatars.values()){v.anim={state:'idle',start:target};v.sampleTick=-1;v.attackUntil=0;}}catch(e){fail(e);}finally{if(version===seekVersion)state.loading=false;}}
function toggle(){state.playing=!state.playing;$('#play').textContent=state.playing?'일시정지 Ⅱ':'재생 ▶';hudStamp='';}
$('#play').onclick=toggle;$('#back').onclick=()=>seek(state.time-600);$('#forward').onclick=()=>seek(state.time+600);$('#seek').oninput=e=>seek(Number(e.target.value));$('#speed').onchange=e=>state.speed=Number(e.target.value);$('#reset').onclick=resetView;$('#environment').onchange=e=>environment.visible=e.target.checked;
for(let i=0;i<2;i++){const controller=renderer.xr.getController(i);controller.addEventListener('select',toggle);controller.addEventListener('squeeze',()=>seek(state.time+(i===0?-600:600)));rig.add(controller);}
function placeTable(pose,reason){const q=new THREE.Quaternion(...pose.orientation),direction=new THREE.Vector3(0,0,-1).applyQuaternion(q);direction.y=0;if(direction.lengthSq()<.0001)direction.set(0,0,-1);direction.normalize();world.position.set(pose.position[0]+direction.x*1.4,0,pose.position[2]+direction.z*1.4);world.rotation.y=Math.atan2(-direction.x,-direction.z);world.updateMatrixWorld(true);diagnostics.log('table_placed',{reason,position:world.position.toArray(),yaw:world.rotation.y,distance:1.4});hud.position.copy(offset).applyQuaternion(q).add(new THREE.Vector3(...pose.position));hud.quaternion.copy(q);}
const xr=new XRFlow({renderer,button:$('#xr'),diagnostics,isReady:()=>state.ready,clock,onError:fail,onStatus:message=>{$('#xr-status').textContent=message;},onEnter:()=>{rig.position.set(0,0,0);camera.position.set(0,0,0);camera.quaternion.identity();controls.enabled=false;scene.background.set(0xb9dcf0);scene.fog.color.set(0xb9dcf0);scene.fog.near=12;scene.fog.far=35;floor.visible=false;xrGround.visible=true;hudStamp='';},onExit:()=>{floor.visible=true;xrGround.visible=false;scene.background.set(0x0e191f);scene.fog.color.set(0x0e191f);scene.fog.near=4;scene.fog.far=11;resetView();},onPose:placeTable});
updateHud(null);xr.checkSupport();
const resize=()=>{if(renderer.xr.isPresenting)return;const s=$('#stage');renderer.setSize(s.clientWidth,s.clientHeight,false);camera.aspect=s.clientWidth/s.clientHeight;camera.updateProjectionMatrix();};new ResizeObserver(resize).observe($('#stage'));resize();
renderer.setAnimationLoop((now,xrFrame)=>{const dt=clock.step(now);try{if(xr.contextLost)return;xr.beforeFrame(now,xrFrame);controls.enabled=!renderer.xr.isPresenting&&!xr.busy;if(controls.enabled)controls.update();if(state.ready){if(state.playing&&!state.loading){const proposed=Math.min(replay.meta.result.ticks,state.time+dt*60*state.speed);if(replay.pair(proposed))state.time=proposed;if(state.time>=replay.meta.result.ticks&&state.playing)toggle();}const pair=replay.pair(state.time);if(pair)frame(pair);}else updateHud(null);if(renderer.xr.isPresenting)renderer.xr.updateCamera(camera);followHud(dt);renderer.render(scene,camera);xr.afterFrame();}catch(e){fail(e);xr.end('render_error');}});
function setView(degrees,polar=48,distance=3.7){const az=degrees*Math.PI/180,theta=polar*Math.PI/180;camera.position.set(Math.sin(az)*Math.sin(theta)*distance,TABLE+Math.cos(theta)*distance,Math.cos(az)*Math.sin(theta)*distance);controls.target.set(0,TABLE,0);controls.update();}
window.__viewer={state,seek,toggle,errors,xr,clock,diagnostics,world,setView,controls,get renderer(){return renderer;},get camera(){return camera;},get hud(){return hud;},get avatars(){return avatars;},get environment(){return environment;},get replay(){return replay;}};
prepare().catch(e=>{fail(e);xr.refresh();});
