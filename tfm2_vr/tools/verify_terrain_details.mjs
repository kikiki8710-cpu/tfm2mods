import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/terrain-details',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1600,height:1100},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context);
try{
 const page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:8793/');await page.waitForFunction(()=>window.__viewerReady===true);await page.evaluate(async()=>__viewer.seek(24000));
 const depth=await page.evaluate(async()=>{
  const T=await import('/vendor/build/three.module.js'),v=__viewer,scene=v.world.parent;v.setView(0,65);v.controls.update();scene.updateMatrixWorld(true);
  const origin=new T.Vector3();v.camera.getWorldPosition(origin);const walls=v.environment.children.filter(c=>['wallTop','wallSide','edgeRocks'].includes(c.name));
  const pixels=()=>{v.renderer.render(scene,v.camera);const gl=v.renderer.getContext(),b=new Uint8Array(4);return {gl,b};};
  for(const avatar of v.avatars.values()){
   if(!avatar.root.visible||!avatar.mesh.visible)continue;
   const point=new T.Vector3();avatar.mesh.getWorldPosition(point);const ray=new T.Raycaster(origin,new T.Vector3().subVectors(point,origin).normalize()),hit=ray.intersectObjects(walls).find(h=>h.distance<origin.distanceTo(point)-.005);if(!hit)continue;
   const p=point.clone().project(v.camera);if(Math.abs(p.x)>.95||Math.abs(p.y)>.95)continue;
   let {gl,b}=pixels();const x=Math.round((p.x*.5+.5)*gl.drawingBufferWidth),y=Math.round((p.y*.5+.5)*gl.drawingBufferHeight);gl.readPixels(x,y,1,1,gl.RGBA,gl.UNSIGNED_BYTE,b);const covered=[...b];
   v.environment.visible=false;({gl,b}=pixels());gl.readPixels(x,y,1,1,gl.RGBA,gl.UNSIGNED_BYTE,b);const revealed=[...b];v.environment.visible=true;v.renderer.render(scene,v.camera);
   const difference=covered.slice(0,3).reduce((s,c,i)=>s+Math.abs(c-revealed[i]),0);if(difference<15)continue;
   const rect=v.renderer.domElement.getBoundingClientRect(),marker=document.createElement('div');marker.id='depth-probe';marker.style.cssText=`position:fixed;left:${rect.left+(p.x*.5+.5)*rect.width-8}px;top:${rect.top+(-p.y*.5+.5)*rect.height-8}px;width:16px;height:16px;border:2px solid #ffde79;border-radius:50%;pointer-events:none;z-index:50`;document.body.append(marker);
   return {unit:avatar.meta.name,id:avatar.id,occluder:hit.object.name,covered,revealed,pixelDifference:difference,depthTest:avatar.mesh.material.depthTest,wallDepthWrite:walls.every(w=>w.material.depthWrite)};
  }return null;
 });assert(depth&&depth.pixelDifference>=15&&depth.depthTest&&depth.wallDepthWrite,'벽 깊이 픽셀 검증 실패');await page.screenshot({path:'_tmp/shots/terrain_depth_probe.png',fullPage:true});await page.locator('#depth-probe').evaluate(e=>e.remove());
 const probe=JSON.parse(fs.readFileSync('_tmp/logs/terrain_bush_probe.json','utf8'));await page.evaluate(async p=>{await __viewer.seek(p.tick);__viewer.controls.target.set((p.position[0]/1000-480)*2.4/1280,.76,(p.position[1]/1000-480)*2.4/1280);__viewer.camera.position.copy(__viewer.controls.target).add({x:0,y:.9,z:1});__viewer.controls.update();},probe);await page.waitForTimeout(250);
 const bush=await page.evaluate(id=>{const v=__viewer,a=v.avatars.get(id),top=v.environment.getObjectByName('bushTop'),side=v.environment.getObjectByName('bushSide');return {unitVisible:a.root.visible&&a.mesh.visible,topOpacity:top.material.opacity,sideOpacity:side.material.opacity,topDepthWrite:top.material.depthWrite,sideDepthWrite:side.material.depthWrite};},probe.id);assert(bush.unitVisible&&bush.topOpacity<=.5&&!bush.topDepthWrite&&!bush.sideDepthWrite);await page.screenshot({path:'_tmp/shots/terrain_bush_visibility.png',fullPage:true});await page.close();
 const xrPage=await context.newPage();
 xrPage.on('pageerror',e=>errors.push(e.message));await xrPage.goto('http://127.0.0.1:8793/');await xrPage.waitForFunction(()=>window.__viewerReady===true&&__viewer.xr.supported);await xrPage.evaluate(()=>__xrDevice.quaternion.set(-Math.sin(.22),0,0,Math.cos(.22)));await xrPage.locator('#xr').click();await xrPage.waitForFunction(()=>__viewer.xr.hasPose&&__viewer.xr.renderedFrames>10);
 const before=await xrPage.evaluate(()=>{__viewer.environment.updateMatrixWorld(true);return {transforms:__viewer.environment.children.map(c=>({matrix:c.matrixWorld.toArray(),instances:c.instanceMatrix?Array.from(c.instanceMatrix.array):null})),units:[...__viewer.avatars.values()].filter(v=>v.root.visible).map(v=>({id:v.id,yaw:v.root.rotation.y}))};});await xrPage.screenshot({path:'_tmp/shots/terrain_xr.png',fullPage:true});
 await xrPage.evaluate(()=>__xrDevice.position.x+=.45);await xrPage.waitForTimeout(200);
 const after=await xrPage.evaluate(()=>{__viewer.environment.updateMatrixWorld(true);return {transforms:__viewer.environment.children.map(c=>({matrix:c.matrixWorld.toArray(),instances:c.instanceMatrix?Array.from(c.instanceMatrix.array):null})),units:[...__viewer.avatars.values()].filter(v=>v.root.visible).map(v=>({id:v.id,yaw:v.root.rotation.y})),glError:__viewer.renderer.getContext().getError()};});assert.deepEqual(before.transforms,after.transforms);const unitYawChange=Math.max(...before.units.map(u=>Math.abs(u.yaw-after.units.find(x=>x.id===u.id).yaw)));assert(unitYawChange>.05);assert.equal(after.glError,0);await xrPage.screenshot({path:'_tmp/shots/terrain_xr_moved.png',fullPage:true});await xrPage.evaluate(async()=>__viewer.xr.end('terrain_test'));await xrPage.waitForFunction(()=>!__viewer.renderer.xr.isPresenting);await xrPage.evaluate(async()=>__viewer.diagnostics.flush());
 assert.deepEqual(errors,[]);const report={검증:'통과',depth,bush:{probe,...bush},xr:{terrainTransformChanged:false,instanceTransformChanged:false,unitYawChange,glError:after.glError},errors,physicalDevice:'미검증'};fs.writeFileSync('_tmp/logs/terrain_details.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
}finally{await context.close();}
