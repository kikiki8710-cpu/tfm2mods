import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {FrameClock} from '../viewer/xr-diagnostics.mjs';
import {installEmulator} from './xr_emulation.mjs';
const clock=new FrameClock();assert.equal(clock.step(10000),0);assert.equal(clock.step(10016),.016);assert.equal(clock.step(-100),0);assert.equal(clock.step(NaN),0);assert.equal(clock.step(1000),0);assert.equal(clock.step(100000),.1);
const iwer=fs.readFileSync('node_modules/iwer/build/iwer.min.js','utf8');
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/xr-emulation',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1500,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context);
const reports=[],allErrors=[];
try{
 for(const [url,kind] of [['/viewer/xrtest.html','minimal'],['/','viewer']]){
  const page=await context.newPage();const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:8793'+url);await page.waitForFunction(()=>window.__viewerReady||window.__xrtestReady);await page.getByRole('button',{name:'VR로 들어가기',exact:true}).waitFor();
  await page.evaluate(()=>{__xrDevice.position.set(.2,1.65,.3);__xrDevice.quaternion.set(0,Math.sin(Math.PI/6),0,Math.cos(Math.PI/6));});
  await page.getByRole('button',{name:'VR로 들어가기',exact:true}).click();
  await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return a.xr.hasPose&&a.xr.renderedFrames>10;});
  await page.waitForTimeout(5200);
  await page.screenshot({path:`_tmp/shots/xr_${kind}_session.png`,fullPage:true});
  const entered=await page.evaluate(()=>{const a=window.__viewer||window.__xrtest;return {isPresenting:a.renderer.xr.isPresenting,frames:a.xr.frames,renderedFrames:a.xr.renderedFrames,pose:a.xr.lastPose,world:(a.world||a.content).position.toArray(),yaw:(a.world||a.content).rotation.y,hudFinite:a.hud?Object.values(a.hud.position).every(Number.isFinite):true,client:a.diagnostics.client};});
  assert(entered.frames>10&&entered.renderedFrames>10&&entered.isPresenting);assert(entered.hudFinite);
  if(kind==='viewer'){assert(Math.abs(entered.world[0]-(.2-Math.sin(Math.PI/3)*1.4))<.01);assert(Math.abs(entered.world[2]-(.3-Math.cos(Math.PI/3)*1.4))<.01);}
  await page.evaluate(()=>{__xrDevice.position.set(-.3,1.65,-.2);__xrDevice.quaternion.set(0,0,0,1);__xrDevice.controllers.right.updateButtonValue('a-button',1);});
  await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return Math.abs((a.world||a.content).position.x+.3)<.01;});
  await page.evaluate(()=>__xrDevice.controllers.right.updateButtonValue('a-button',0));
  const recentered=await page.evaluate(()=>{const a=window.__viewer||window.__xrtest;return {position:(a.world||a.content).position.toArray(),yaw:(a.world||a.content).rotation.y};});
  await page.screenshot({path:`_tmp/shots/xr_${kind}_recenter.png`,fullPage:true});
  await page.evaluate(()=>__xrDevice.updateVisibilityState('visible-blurred'));await page.waitForTimeout(100);await page.evaluate(()=>__xrDevice.updateVisibilityState('visible'));
  await page.evaluate(async()=>{const a=window.__viewer||window.__xrtest;await a.xr.end('emulator_test');});await page.waitForFunction(()=>!(window.__viewer||window.__xrtest).renderer.xr.isPresenting);
  await page.evaluate(async()=>{await(window.__viewer||window.__xrtest).diagnostics.flush();});
  const ended=await page.evaluate(()=>{const a=window.__viewer||window.__xrtest;return {isPresenting:a.renderer.xr.isPresenting,session:a.xr.session===null};});assert.equal(ended.isPresenting,false);assert(ended.session);assert.deepEqual(errors,[]);
  reports.push({kind,entered,recentered,ended,errors});await page.close();
 }
 const failure=await context.newPage();await failure.goto('http://127.0.0.1:8793/');await failure.waitForFunction(()=>window.__viewerReady&&__viewer.xr.supported);
 await failure.evaluate(()=>{const xr=__viewer.xr,original=navigator.xr.requestSession.bind(navigator.xr);navigator.xr.requestSession=async(...args)=>{const s=await original(...args);s.addEventListener('end',()=>window.__failedSessionEnded=true);return s;};__viewer.renderer.xr.setSession=async()=>{throw Error('시험용 setSession 실패');};});
 await failure.getByRole('button',{name:'VR로 들어가기',exact:true}).click();await failure.waitForFunction(()=>window.__failedSessionEnded===true&&!__viewer.xr.busy);
 assert((await failure.locator('#error').textContent()).includes('시험용 setSession 실패'));await failure.screenshot({path:'_tmp/shots/xr_failure_cleanup.png',fullPage:true});
 await failure.evaluate(async()=>__viewer.diagnostics.flush());reports.push({kind:'setSession_failure',sessionEnded:true,errorVisible:true});await failure.close();
 const loading=await context.newPage();let release;const gate=new Promise(resolve=>release=resolve);await loading.route('**/cache/assets/manifest.json',async route=>{await gate;await route.continue();});
 await loading.goto('http://127.0.0.1:8793/');await loading.waitForFunction(()=>window.__viewer&&__viewer.xr.supported);assert(await loading.locator('#xr').isDisabled());await loading.screenshot({path:'_tmp/shots/xr_loading_gate.png',fullPage:true});
 release();await loading.waitForFunction(()=>window.__viewerReady===true);reports.push({kind:'loading_gate',entryDisabled:true});await loading.close();
 const entries=fs.readFileSync('_tmp/logs/xr_client.ndjson','utf8').trim().split('\n').map(JSON.parse);
 for(const report of reports.filter(r=>r.entered)){const own=entries.filter(e=>e.client===report.entered.client),events=own.map(e=>e.event);for(const event of ['button_enter','session_request_start','session_created','set_session_start','set_session_ok','first_frame','first_pose','frame_metrics','session_visibility','session_ended'])assert(events.includes(event),`진단 이벤트 누락 ${report.kind} ${event}`);const metrics=own.find(e=>e.event==='frame_metrics');assert.deepEqual(metrics.detail.glErrors,[]);assert(metrics.detail.drawCalls>0);}
 const result={검증:'통과',emulator:'IWER 2.8.0',chrome:context.browser()?.version(),clock:'음수·NaN·시간 도메인 전환 검사 통과',reports,logBytes:fs.statSync('_tmp/logs/xr_client.ndjson').size,physicalDevice:'미검증'};fs.writeFileSync('_tmp/logs/xr_emulator_validation.json',JSON.stringify(result,null,2));console.log(JSON.stringify(result));
}catch(error){fs.writeFileSync('_tmp/logs/xr_emulator_failure.txt',error.stack);throw error;}finally{await context.close();}
