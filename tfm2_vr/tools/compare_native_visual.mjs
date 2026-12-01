import {chromium} from 'playwright-core';
import fs from 'node:fs';
const context=await chromium.launchPersistentContext('_tmp/chrome-profile/native-visual',{executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true,chromiumSandbox:true,viewport:{width:1800,height:1000},env:{...process.env,TEMP:process.cwd()+'/_tmp',TMP:process.cwd()+'/_tmp'}});
const source=n=>`data:image/png;base64,${fs.readFileSync(`_tmp/shots/${n}.png`).toString('base64')}`;
try{
 const items=[
  ['wall','1. 벽 옆면 · 원본 앞면 조각 연결 / 검은 외곽선 제거','native_visual_before_front','native_viewer_front',[590,355,500,330],1.6],
  ['feet','2. 발과 고리 · 동작별 실제 불투명 발에 고정 피벗','native_visual_before_pitch60','native_pitch_e60_on',[1200,620,300,220],2.6],
  ['feet_dual','2. 쌍검사 발과 고리 · 동작별 실제 불투명 발에 고정 피벗','native_visual_before_front','native_viewer_front',[405,705,165,110],4.5],
  ['health','3. 체력바 · 시점 화면의 수평 방향','native_visual_before_front','native_viewer_front',[790,355,320,240],2.5],
  ['hud','4. 기본 HUD · 점수 / 시간 / 초상 / 체력 막대','native_visual_before_front','native_viewer_front',[480,55,640,215],1.25],
  ['table','5. 테이블 · 아래 빈 여백 축소','native_visual_before_front','native_viewer_front',[160,280,1280,755],0.64]
 ];
 for(const [key,title,before,after,[x,y,w,h],scale]of items){const page=await context.newPage();await page.setContent(`<meta charset="utf-8"><style>body{margin:24px;background:#14262c;color:#e5eff2;font-family:Malgun Gothic}h1{font-size:26px}main{display:flex;gap:24px}h2{font-size:20px}figure{margin:0;position:relative;overflow:hidden;width:${w*scale}px;height:${h*scale}px}img{position:absolute;width:${1600*scale}px;height:${1100*scale}px;left:${-x*scale}px;top:${-y*scale}px;image-rendering:pixelated}</style><h1>${title}</h1><main>${[[before,'수정 전'],[after,'수정 후']].map(([n,label])=>`<section><h2>${label} · 같은 06:50 / 같은 카메라</h2><figure><img src="${source(n)}"></figure></section>`).join('')}</main>`);await page.screenshot({path:`_tmp/shots/native_visual_${key}_compare.png`,fullPage:true});await page.close();}
 console.log('네이티브 화면 5항목 전후 비교 PNG 생성 완료');
}finally{await context.close();}
