import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {boundedLog} from './xr-log.mjs';
import {installEmulator} from './xr_emulation.mjs';
const testFile=`_tmp/logs/xr_cap_test_${Date.now()}.ndjson`,cap=boundedLog(testFile,512);let accepted=0;while(cap.append({event:'한글 크기 상한 시험',text:'가'.repeat(30)}))accepted++;assert(accepted>0);assert(fs.statSync(testFile).size<=512);assert.equal(cap.append({event:'overflow',text:'x'.repeat(513)}),false);
assert.equal((await fetch('http://127.0.0.1:8793/')).headers.get('cache-control'),'no-store');
assert.equal((await fetch('http://127.0.0.1:8793/api/xr-log',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({event:'oversize',text:'a'.repeat(17000)})})).status,413);
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/xr-resilience',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1500,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context);
try{
 const page=await context.newPage();let release;const gate=new Promise(resolve=>release=resolve);await page.route('**/cache/assets/manifest.json',async route=>{await gate;await route.continue();});
 await page.goto('http://127.0.0.1:8793/');await page.waitForFunction(()=>window.__viewer&&__viewer.xr.supported);assert(await page.locator('#xr').isDisabled());
 const loadingHud=await page.evaluate(()=>__viewer.hud.material.map.version>0);assert(loadingHud);await page.screenshot({path:'_tmp/shots/xr_loading_gate.png',fullPage:true});
 release();await page.waitForFunction(()=>window.__viewerReady===true);
 const before=await page.evaluate(()=>__viewer.state.time);await page.evaluate(()=>{__viewer.clock.last=performance.now()+100000;__viewer.toggle();});await page.waitForTimeout(150);await page.evaluate(()=>__viewer.toggle());
 const after=await page.evaluate(()=>({time:__viewer.state.time,finite:[...__viewer.hud.position.toArray(),...__viewer.hud.quaternion.toArray()].every(Number.isFinite)}));assert(after.time>=before&&after.finite);
 await page.locator('#xr').click();await page.waitForFunction(()=>__viewer.xr.hasPose&&__viewer.xr.renderedFrames>10);
 await page.evaluate(()=>{globalThis.__lose=__viewer.renderer.getContext().getExtension('WEBGL_lose_context');__lose.loseContext();});
 await page.waitForFunction(()=>__viewer.xr.contextLost&&__viewer.xr.session===null);await page.screenshot({path:'_tmp/shots/xr_context_lost.png',fullPage:true});
 await page.waitForTimeout(300);await page.evaluate(()=>__lose.restoreContext());await page.waitForFunction(()=>!__viewer.xr.contextLost&&!__viewer.renderer.getContext().isContextLost());
 await page.waitForTimeout(300);await page.evaluate(async()=>__viewer.diagnostics.flush());await page.screenshot({path:'_tmp/shots/xr_context_restored.png',fullPage:true});
 const restored=await page.evaluate(()=>({sessionEnded:__viewer.xr.session===null,isPresenting:__viewer.renderer.xr.isPresenting,contextLost:__viewer.renderer.getContext().isContextLost(),drawCalls:__viewer.renderer.info.render.calls}));assert(restored.sessionEnded&&!restored.isPresenting&&!restored.contextLost&&restored.drawCalls>0);
 const lines=fs.readFileSync('_tmp/logs/xr_client.ndjson','utf8').trim().split('\n').map(JSON.parse),sessions=[];
 for(const kind of ['xrtest','viewer']){
  const candidates=lines.filter(e=>e.page===kind&&e.event==='set_session_ok');const candidate=candidates.findLast(e=>lines.some(x=>x.client===e.client&&x.event==='frame_metrics'));
  assert(candidate,'실제 에뮬레이터 프레임 검사 이력 없음 '+kind);const trace=lines.filter(e=>e.client===candidate.client),events=trace.map(e=>e.event);
  for(const event of ['main_context_compatible','button_enter','session_request_start','session_created','set_session_start','set_session_ok','first_frame','first_pose','frame_metrics','session_visibility','recenter_requested','session_ended'])assert(events.includes(event),`${kind} 이벤트 누락 ${event}`);
  const metrics=trace.find(e=>e.event==='frame_metrics');assert(metrics.detail.frames>10&&metrics.detail.drawCalls>0);assert.deepEqual(metrics.detail.glErrors,[]);
  const placements=trace.filter(e=>['table_placed','test_content_placed'].includes(e.event));assert(placements.length>=2);
  sessions.push({kind,client:candidate.client,metrics:metrics.detail,placements:placements.map(e=>e.detail),ended:trace.find(e=>e.event==='session_ended').detail});
 }
 assert(lines.some(e=>e.event==='failed_session_end_ok'));assert(lines.some(e=>e.event==='context_lost'));assert(lines.some(e=>e.event==='context_restored'));
 const result={검증:'통과',emulator:'IWER 2.8.0',chrome:context.browser()?.version(),sessions,loadingGate:true,loadingHud,negativeTimestamp:after,failedSessionCleanup:true,contextRestored:restored,logCap:{limit:512,actual:cap.bytes,testFile},httpOversize:413,cacheControl:'no-store',physicalDevice:'미검증'};
 fs.writeFileSync('_tmp/logs/xr_emulator_validation.json',JSON.stringify(result,null,2));console.log(JSON.stringify(result));
}finally{await context.close();}
