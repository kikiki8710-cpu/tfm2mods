const fs=require('fs'),path=require('path'),crypto=require('crypto');
const idx=JSON.parse(fs.readFileSync('_cache/assets/bundle_index.json','utf8')),fd=fs.openSync(idx.bundle,'r'),entries=[];
for(const r of idx.rows){
 if(!/^asset\/base\/aseprite_resources\/(champions|ingame|UI_aseprite)\//.test(r.key)||/\/reference\//.test(r.key)||!['png','fanim'].includes(r.type))continue;
 const relative=r.key.replace('asset/base/aseprite_resources/','')+'.'+r.type;
 const out=path.join('_cache/assets',relative);fs.mkdirSync(path.dirname(out),{recursive:true});
 const data=Buffer.alloc(r.length);if(fs.readSync(fd,data,0,r.length,r.offset)!==r.length)throw Error('읽기 미완료');
 if(r.type==='png'&&data.subarray(0,8).toString('hex')!=='89504e470d0a1a0a')throw Error('PNG 오류 '+r.key);
 fs.writeFileSync(out,data);entries.push({...r,file:relative,sha256:crypto.createHash('sha256').update(data).digest('hex'),...(r.type==='png'?{width:data.readUInt32BE(16),height:data.readUInt32BE(20)}:{})});
}fs.closeSync(fd);fs.writeFileSync('_cache/assets/extracted.json',JSON.stringify(entries,null,2));
console.log('추출 '+entries.length+'개');
for(const name of ['champions/archer#anim','ingame/blue_tower#anim']){const r=entries.find(x=>x.key.endsWith(name));if(r){const b=fs.readFileSync(path.join('_cache/assets',r.file));console.log(name,b.subarray(0,1000).toString('utf8'));}}
console.log(entries.filter(x=>x.key.includes('/ingame/')).map(x=>({key:x.key,file:x.file,width:x.width,height:x.height})));