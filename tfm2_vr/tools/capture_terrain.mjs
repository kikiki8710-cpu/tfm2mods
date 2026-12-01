import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/terrain-test',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1600,height:1100},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context);
try{
 const page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:8793/');await page.waitForFunction(()=>window.__viewerReady===true);await page.evaluate(async()=>__viewer.seek(24000));
 const initial=await page.evaluate(()=>{__viewer.environment.updateMatrixWorld(true);return __viewer.environment.children.map(c=>({name:c.name,matrix:c.matrixWorld.toArray(),instances:c.instanceMatrix?Array.from(c.instanceMatrix.array):null}));}),views=[];
 for(const [name,az,polar] of [['front',0,48],['left60',-60,48],['right60',60,48],['top',0,9.2]]){
  await page.evaluate(({az,polar})=>__viewer.setView(az,polar),{az,polar});await page.waitForTimeout(250);
  const current=await page.evaluate(()=>{__viewer.environment.updateMatrixWorld(true);return __viewer.environment.children.map(c=>({name:c.name,matrix:c.matrixWorld.toArray(),instances:c.instanceMatrix?Array.from(c.instanceMatrix.array):null}));});assert.deepEqual(current,initial);
  await page.screenshot({path:`_tmp/shots/terrain_${name}.png`,fullPage:true});
  const measurement=await page.evaluate(async()=>{const intervals=[];let last=performance.now();for(let i=0;i<90;i++){await new Promise(requestAnimationFrame);const now=performance.now();intervals.push(now-last);last=now;}const sorted=intervals.sort((a,b)=>a-b);return {medianFrameMs:sorted[Math.floor(sorted.length*.5)],p95FrameMs:sorted[Math.floor(sorted.length*.95)],drawCalls:__viewer.renderer.info.render.calls,triangles:__viewer.renderer.info.render.triangles,terrain:__viewer.environment.userData};});views.push({name,az,polar,worldTransformChanged:false,...measurement});
 }
 await page.evaluate(()=>{__viewer.state.fixedStructures=true;__viewer.setView(60,48);});await page.waitForTimeout(250);await page.screenshot({path:'_tmp/shots/terrain_structures_fixed_right60.png',fullPage:true});
 await page.evaluate(()=>__viewer.setView(0,48));await page.waitForTimeout(250);await page.screenshot({path:'_tmp/shots/terrain_structures_fixed_front.png',fullPage:true});
 assert.deepEqual(errors,[]);const report={검증:'통과',method:'원본 알파 윤곽의 병합된 3D 윗면/옆면 + 인스턴싱 바위/나무',tick:24000,views,defaultStructures:'빌보드 유지',fixedStructuresPreview:true,errors,headset:'미검증'};fs.writeFileSync('_tmp/logs/terrain_browser.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
}finally{await context.close();}
