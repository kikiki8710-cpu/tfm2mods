import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/xr-wait-regression',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1500,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context,{supportDelay:6500,requestDelay:40000});
try{
 const page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:8793/viewer/xrtest.html',{waitUntil:'commit'});await page.waitForFunction(()=>window.__supportStartedAt!==undefined);
 await page.waitForTimeout(5500);const pendingSupport=await page.evaluate(()=>({checking:__xrtest.xr.supportChecking,supported:__xrtest.xr.supported,normalReady:window.__xrtestReady,button:document.querySelector('#xr').textContent,status:document.querySelector('#status').textContent}));assert(pendingSupport.checking&&pendingSupport.supported===null&&pendingSupport.normalReady);await page.screenshot({path:'_tmp/shots/xr_support_slow.png',fullPage:true});
 await page.getByRole('button',{name:'VR로 들어가기',exact:true}).waitFor();await page.evaluate(()=>{__supportDelay=0;__supportResult=false;navigator.xr.dispatchEvent(new Event('devicechange'));});await page.waitForFunction(()=>__xrtest.xr.supported===false&&!__xrtest.xr.supportChecking);assert.equal(await page.locator('#xr').textContent(),'헤드셋 미감지');
 const clients=[await page.evaluate(()=>__xrtest.diagnostics.client)];
 await page.evaluate(()=>__supportResult=true);await page.getByRole('button',{name:'헤드셋 다시 확인',exact:true}).click();await page.waitForFunction(()=>__xrtest.xr.supported&&!__xrtest.xr.supportChecking);
 await page.evaluate(()=>navigator.xr.dispatchEvent(new Event('devicechange')));await page.waitForFunction(()=>!__xrtest.xr.supportChecking);assert.equal(await page.evaluate(()=>__xrtest.diagnostics.client),clients[0]);assert.equal(await page.evaluate(()=>__compatCalls.length),0);
 const start=Date.now();await page.getByRole('button',{name:'VR로 들어가기',exact:true}).click();await page.waitForTimeout(35000);
 const waiting=await page.evaluate(()=>({busy:__xrtest.xr.busy,session:!!__xrtest.xr.session,error:document.querySelector('#error').textContent,status:document.querySelector('#status').textContent}));assert(waiting.busy&&!waiting.session&&!waiting.error);await page.screenshot({path:'_tmp/shots/xr_wait_35s.png',fullPage:true});
 await page.waitForFunction(()=>__xrtest.xr.hasPose&&__xrtest.xr.renderedFrames>10,null,{timeout:30000});const elapsed=Date.now()-start;assert(elapsed>=40000);await page.screenshot({path:'_tmp/shots/xr_delayed_40s_session.png',fullPage:true});
 const success=await page.evaluate(()=>({client:__xrtest.diagnostics.client,frames:__xrtest.xr.frames,renderedFrames:__xrtest.xr.renderedFrames,pose:__xrtest.xr.lastPose,glError:__xrtest.renderer.getContext().getError()}));assert(success.frames>10&&success.renderedFrames>10&&success.glError===0);
 await page.evaluate(async()=>__xrtest.xr.end('40_second_delay_test'));await page.waitForFunction(()=>!__xrtest.renderer.xr.isPresenting);await page.evaluate(async()=>__xrtest.diagnostics.flush());
 const trace=fs.readFileSync('_tmp/logs/xr_client.ndjson','utf8').trim().split('\n').map(JSON.parse).filter(e=>clients.includes(e.client)),events=trace.map(e=>e.event);
 assert(events.includes('device_change')&&events.includes('button_recheck')&&!events.includes('entry_failed'));const requested=trace.find(e=>e.event==='session_request_start'),created=trace.find(e=>e.event==='session_created'),requestDurationMs=created.elapsedMs-requested.elapsedMs;assert(requestDurationMs>=40000);assert.deepEqual(errors,[]);
 const report={검증:'통과',emulator:'IWER2.8.0',supportDelayMs:6500,pendingSupport,devicechangeDetected:true,recheckButton:true,waitingAt35s:waiting,requestDurationMs,elapsedMs:elapsed,success,sessionEnded:true,errors,physicalSuccess:'아직 미확인'};fs.writeFileSync('_tmp/logs/xr_wait_regression.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
}finally{await context.close();}
