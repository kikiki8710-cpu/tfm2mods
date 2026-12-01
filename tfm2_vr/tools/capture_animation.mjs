import {chromium} from 'playwright-core';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {installEmulator} from './xr_emulation.mjs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/animation-tests',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1600,height:1100},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
await installEmulator(context);
try{
 const page=context.pages()[0],errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto('http://127.0.0.1:8793/');await page.waitForFunction(()=>window.__viewerReady===true);
 await page.locator('#play').click();await page.waitForFunction(()=>[...__viewer.avatars.values()].some(v=>v.root.visible&&v.anim.state==='attack'));
 await page.locator('#play').click();await page.screenshot({path:'_tmp/shots/stage4_attack.png',fullPage:true});
 const attack=await page.evaluate(()=>({tick:__viewer.state.time,states:[...new Set([...__viewer.avatars.values()].filter(v=>v.root.visible).map(v=>v.anim.state))]}));
 const example=JSON.parse(fs.readFileSync('_tmp/logs/stage4_animation.json')).examples.dead;
 await page.evaluate(async tick=>{await __viewer.seek(tick-10);},example.tick);
 await page.locator('#play').click();
 await page.waitForFunction(()=>[...__viewer.avatars.values()].some(v=>v.root.visible&&v.anim.state==='dead'));
 await page.locator('#play').click();
 await page.screenshot({path:'_tmp/shots/stage4_dead.png',fullPage:true});
 const dead=await page.evaluate(()=>({tick:__viewer.state.time,states:[...new Set([...__viewer.avatars.values()].filter(v=>v.root.visible).map(v=>v.anim.state))]}));
 assert.deepEqual(errors,[]);const report={검증:'통과',attack,dead,errors};fs.writeFileSync('_tmp/logs/stage4_browser.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
}finally{await context.close();}
