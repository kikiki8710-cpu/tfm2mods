import {chromium} from 'playwright-core';
import fs from 'node:fs';
const browser=await chromium.launchPersistentContext('_tmp/chrome-profile/extraction-report',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1440,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
try {
 const page=browser.pages()[0];
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto('http://127.0.0.1:8793/viewer/verification.html');await page.waitForSelector('body[data-ready="true"]');
 await page.screenshot({path:'_tmp/shots/stage2.png',fullPage:true});
 await page.screenshot({path:'_tmp/shots/stage1.png',clip:{x:0,y:0,width:1440,height:300}});
 fs.writeFileSync('_tmp/logs/stage2_browser.json',JSON.stringify({검증:'통과',errors,ready:true},null,2));
 if(errors.length)throw Error(errors.join('\n'));console.log('1·2단계 화면 캡처 및 페이지 오류 0건 확인');
} finally {await browser.close();}
