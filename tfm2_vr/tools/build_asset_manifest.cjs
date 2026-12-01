const fs=require('fs'),path=require('path');
const entries=JSON.parse(fs.readFileSync('_cache/assets/extracted.json','utf8')),manifest={version:1,gameVersion:'0.7.3',sprites:{},maps:{}},table=['# 추출 키와 애니메이션 태그','', '그림은 로컬 _cache 안에만 보관한다. 아래 표는 0.7.3 번들에서 읽은 메타데이터다.','', '| 키 | 크기 | 태그(프레임 수) |','|---|---|---|'];let count=0;
for(const e of entries.filter(e=>e.type==='fanim')){
 const key=e.key.replace('asset/base/aseprite_resources/','').replace('#anim',''),sheet=entries.find(x=>x.type==='png'&&x.key===e.key.replace('#anim','#sheet'));
 if(!sheet)continue;
 const data=JSON.parse(fs.readFileSync(path.join('_cache/assets',e.file),'utf8'));
 for(const [tag,anim] of Object.entries(data.anims)){for(const f of anim.frames){const r=f.data;if(!r||r.x<0||r.y<0||r.w<=0||r.h<=0||r.x+r.w>sheet.width||r.y+r.h>sheet.height||f.duration<=0)throw Error('프레임 범위 오류 '+key+' '+tag);count++;}}
 manifest.sprites[key]={sheet:'/cache/assets/'+sheet.file.split('/').map(encodeURIComponent).join('/'),width:sheet.width,height:sheet.height,anims:data.anims};
 table.push('| '+key+' | '+sheet.width+'×'+sheet.height+' | '+Object.entries(data.anims).map(([t,a])=>t+'('+a.frames.length+')').join(', ')+' |');
}
for(const e of entries.filter(e=>e.type==='png'&&e.file.startsWith('ingame/5v5/')))manifest.maps[path.basename(e.file,'.png')]={url:'/cache/assets/'+e.file,width:e.width,height:e.height};
fs.writeFileSync('_cache/assets/manifest.json',JSON.stringify(manifest));
fs.writeFileSync('docs/asset_keys.md',table.join('\n')+'\n');
const summary={검증:'통과',extracted:entries.length,spriteSets:Object.keys(manifest.sprites).length,animationFrames:count,mapLayers:Object.keys(manifest.maps)};
fs.writeFileSync('_tmp/logs/stage2_validation.json',JSON.stringify(summary,null,2));console.log(JSON.stringify(summary));
const idx=JSON.parse(fs.readFileSync('_cache/assets/bundle_index.json','utf8')),fd=fs.openSync(idx.bundle,'r');
for(const r of idx.rows.filter(x=>['map_setting','game_setting','champion_view'].includes(x.type))){const b=Buffer.alloc(r.length);fs.readSync(fd,b,0,r.length,r.offset);const out='_cache/config/'+r.key.replace('asset/base/','')+(r.type==='map_setting'?'.bin':'.json');fs.mkdirSync(path.dirname(out),{recursive:true});fs.writeFileSync(out,b);console.log(r.type,r.key);}
fs.closeSync(fd);
