import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/viewer-tests',{
 executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,
 viewport:{width:1600,height:1100},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}
});
await installEmulator(context);
try{
 const page=context.pages()[0]||await context.newPage(),errors=[],badRequests=[];
 page.on('pageerror',e=>errors.push(e.message));page.on('response',r=>{if(r.status()>=400)badRequests.push(`${r.status()} ${r.url()}`);});
 await page.goto('http://127.0.0.1:8793/');
 await page.waitForFunction(()=>window.__viewerReady===true,{timeout:30000});
 await page.waitForFunction(()=>window.__viewer.state.visible>0);
 await page.screenshot({path:'_tmp/shots/stage3.png',fullPage:true});
 const initial=await page.evaluate(()=>({tick:__viewer.state.time,entities:__viewer.state.visible,cards:__viewer.environment.children.length,webgl:__viewer.renderer.capabilities.isWebGL2,errors:__viewer.errors}));
 assert(initial.entities>28);assert.equal(initial.cards,6);assert.equal(initial.webgl,true);
 await page.getByRole('button',{name:'재생 ▶',exact:true}).click();await page.waitForFunction(()=>__viewer.state.time>1860);
 await page.getByRole('button',{name:'일시정지 Ⅱ',exact:true}).click();
 const paused=await page.evaluate(()=>__viewer.state.time);await page.waitForTimeout(150);assert.equal(await page.evaluate(()=>__viewer.state.time),paused);
 await page.locator('#forward').click();await page.waitForFunction(t=>Math.abs(__viewer.state.time-t-600)<1,paused);
 await page.evaluate(async()=>{await __viewer.seek(599);});await page.getByRole('button',{name:'재생 ▶',exact:true}).click();await page.waitForFunction(()=>__viewer.state.time>605);await page.getByRole('button',{name:'일시정지 Ⅱ',exact:true}).click();
 const boundary=await page.evaluate(()=>__viewer.state.time);assert(boundary>600);
 await page.locator('#seek').fill('24000');await page.waitForFunction(()=>Math.abs(__viewer.state.time-24000)<1);
 await page.evaluate(async()=>{await Promise.all([__viewer.seek(12000),__viewer.seek(18000),__viewer.seek(24000)]);});
 assert.equal(await page.evaluate(()=>__viewer.state.time),24000);
 await page.screenshot({path:'_tmp/shots/stage3_seek.png',fullPage:true});
 await page.getByLabel('벽·부쉬 세우기').uncheck();assert.equal(await page.evaluate(()=>__viewer.environment.visible),false);await page.getByLabel('벽·부쉬 세우기').check();
 await page.getByLabel('유닛 체력 표시').uncheck();await page.waitForTimeout(100);assert.equal(await page.evaluate(()=>[...__viewer.avatars.values()].some(v=>v.root.visible&&v.barGroup.visible)),false);await page.getByLabel('유닛 체력 표시').check();
 await page.evaluate(async()=>{await __viewer.seek(__viewer.replay.meta.result.ticks);});await page.waitForFunction(()=>document.querySelector('#blue-score').textContent==='26'&&document.querySelector('#red-score').textContent==='7');
 const final=await page.evaluate(()=>({tick:__viewer.state.time,score:[document.querySelector('#blue-score').textContent,document.querySelector('#red-score').textContent],xrButton:document.querySelector('#xr').textContent}));
 await page.screenshot({path:'_tmp/shots/stage3_end.png',fullPage:true});
 const performance=await page.evaluate(()=>({drawCalls:__viewer.renderer.info.render.calls,triangles:__viewer.renderer.info.render.triangles,textures:__viewer.renderer.info.memory.textures}));
 assert.deepEqual(errors,[]);assert.deepEqual(badRequests.filter(x=>!x.includes('favicon')),[]);
 const report={검증:'통과',initial,boundary,paused,final,performance,errors,badRequests,headset:'미검증'};
 fs.writeFileSync('_tmp/logs/stage3_browser.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
}finally{await context.close();}
