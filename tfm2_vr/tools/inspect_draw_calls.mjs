import {chromium} from 'playwright-core';
import fs from 'node:fs';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/draw-call-study',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1600,height:1100},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});await installEmulator(context);
try{
 const page=await context.newPage();await page.goto('http://127.0.0.1:8793/');await page.waitForFunction(()=>window.__viewerReady);await page.evaluate(async()=>__viewer.seek(24000));await page.waitForTimeout(300);
 const result=await page.evaluate(()=>{const v=__viewer,groups={},tracked=new Map(),add=(o,kind)=>tracked.set(o,kind);for(const a of v.avatars.values()){add(a.mesh,'유닛 도트');add(a.shadow,'유닛 그림자');add(a.ring,'선택 링');for(const b of a.barGroup.children)add(b,'체력 막대');}v.world.parent.traverse(o=>{if(!o.isMesh&&!o.isLine)return;for(let p=o;p;p=p.parent)if(!p.visible)return;const key=tracked.get(o)||(o.parent===v.environment?'지형':'배경·테이블·HUD'),g=groups[key]??={objects:0,estimatedCalls:0};g.objects++;const materials=Array.isArray(o.material)?o.material:[o.material];g.estimatedCalls+=materials.reduce((s,m)=>s+(m.transparent&&m.side===2&&!m.forceSinglePass?2:1),0);});return {tick:v.state.time,drawCalls:v.renderer.info.render.calls,triangles:v.renderer.info.render.triangles,visibleUnits:v.state.visible,groups,textureSheets:new Set([...v.avatars.values()].filter(a=>a.root.visible).map(a=>a.sprite.sheet)).size,compatibilityCalls:__compatCalls.length};});
 fs.writeFileSync('_tmp/logs/draw_call_study.json',JSON.stringify(result,null,2));console.log(JSON.stringify(result));
}finally{await context.close();}
