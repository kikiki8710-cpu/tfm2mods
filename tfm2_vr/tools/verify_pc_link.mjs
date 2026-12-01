import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/pc-link-regression',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1500,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
const reports=[];
try{
 for(const mode of ['compatible','prepare','rejected','lost','unsupported']){
  const test=await context.browser().newContext({viewport:{width:1500,height:1000}});test.setDefaultTimeout(20000);await installEmulator(test,{initialCompatible:mode==='compatible',initialSupport:mode==='unsupported'?false:null,forceMakeFailure:mode==='rejected',forceMainLoss:mode==='lost',supportDelay:mode==='compatible'?6500:0});
  for(const [url,kind] of [['/viewer/xrtest.html','minimal'],['/','viewer']]){
   const page=await test.newPage(),errors=[];let navigations=0;page.on('pageerror',e=>errors.push(e.message));page.on('framenavigated',f=>{if(f===page.mainFrame())navigations++;});await page.goto('http://127.0.0.1:8793'+url);await page.waitForFunction(()=>window.__viewerReady||window.__xrtestReady);
   await page.waitForTimeout(100);const ready=await page.evaluate(()=>{const a=window.__viewer||window.__xrtest;return {checking:a.xr.supportChecking,drawCalls:a.renderer.info.render.calls,calls:__compatCalls.length,client:a.diagnostics.client};});assert.equal(ready.calls,0);if(mode==='compatible')assert(ready.checking);assert(ready.drawCalls>0);
   await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return !a.xr.supportChecking;});assert.equal(await page.evaluate(()=>__compatCalls.length),0);await page.evaluate(()=>__supportDelay=0);
   if(mode==='unsupported'){assert(await page.locator('#xr').isDisabled());reports.push({mode,kind,ready,compatibilityCalls:0,navigations,errors});await page.close();continue;}
   await page.locator('#xr').click();
   if(mode==='compatible'||mode==='prepare'){
    const expected=mode==='prepare'?1:0;if(mode==='prepare'){await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return a.xr.compatible()&&!a.xr.busy;});assert.equal(await page.evaluate(()=>__requestCalls),0);assert((await page.locator(kind==='viewer'?'#xr-status':'#status').textContent()).includes('다시 눌러'));await page.locator('#xr').click();}
    await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return a.xr.hasPose&&a.xr.renderedFrames>10;});assert.equal(await page.evaluate(()=>__compatCalls.length),expected);
    await page.evaluate(async()=>{await(window.__viewer||window.__xrtest).xr.end('pc_link_success');});
    await page.locator('#xr').click();await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return a.xr.hasPose&&a.xr.renderedFrames>10;});assert.equal(await page.evaluate(()=>__compatCalls.length),expected);
    await page.screenshot({path:`_tmp/shots/pc_link_${mode}_${kind}.png`,fullPage:true});await page.evaluate(async()=>{await(window.__viewer||window.__xrtest).xr.end('pc_link_second_session');});
   }else{
    await page.waitForFunction(()=>{const a=window.__viewer||window.__xrtest;return a.xr.linkFailed&&!a.xr.busy&&!a.xr.session&&!a.xr.contextLost;});
    assert.equal(await page.evaluate(()=>__requestCalls),0);assert(await page.locator('#xr').isDisabled());assert((await page.locator('#error').textContent()).includes('이 PC 크롬에서는 헤드셋 그래픽 전환이 안 됩니다'));
    await page.getByRole('button',{name:'헤드셋 다시 확인',exact:true}).click();await page.evaluate(()=>navigator.xr.dispatchEvent(new Event('devicechange')));await page.waitForTimeout(600);await page.evaluate(async()=>{await(window.__viewer||window.__xrtest).xr.enter();});assert.equal(await page.evaluate(()=>__compatCalls.length),1);assert(await page.locator('#xr').isDisabled());await page.screenshot({path:`_tmp/shots/pc_link_${mode}_${kind}.png`,fullPage:true});
   }
   assert.equal(navigations,1);assert.equal(await page.locator('#xr-prepare').count(),0);assert.deepEqual(errors,[]);await page.evaluate(async()=>{await(window.__viewer||window.__xrtest).diagnostics.flush();});reports.push({mode,kind,ready,compatibilityCalls:await page.evaluate(()=>__compatCalls.length),navigations,errors});await page.close();
  }await test.close();
 }
 const result={검증:'통과',reports,physicalDevice:'수정 후 실기기 미검증',emulator:'IWER2.8.0 + XR호환 속성모델, 실제 WEBGL 손실'};fs.writeFileSync('_tmp/logs/pc_link_validation.json',JSON.stringify(result,null,2));console.log(JSON.stringify(result));
}finally{await context.close();}
