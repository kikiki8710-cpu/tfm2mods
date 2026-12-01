const fs=require('fs'),readline=require('readline'),zlib=require('zlib');
(async()=>{
 const root=process.argv[2]||'_cache/replay';const dir=`${root}/chunks`;fs.mkdirSync(dir,{recursive:true});
 let header,result,frames=[],catalog={},itemSets={},index=0,count=0,last=-1,bytes=0;
 const flush=()=>{if(!frames.length)return;const data=zlib.gzipSync(Buffer.from(JSON.stringify(frames)));fs.writeFileSync(`${dir}/${String(index++).padStart(4,'0')}.json.gz`,data);bytes+=data.length;frames=[];};
 for await(const line of readline.createInterface({input:fs.createReadStream(`${root}/${process.argv[3]||'match.ndjson'}`)})){
  const r=JSON.parse(line);
  if(r.type==='header')header=r;
  if(r.type==='entity')catalog[r.id]=r;
  if(r.type==='itemSet')itemSets[r.id]=r.keys;
  if(r.type==='result')result=r;
  if(r.type==='frame'){
   if(r.tick!==last+1)throw Error('연속 틱 누락');last=r.tick;
   if(r.projectiles?.some(p=>p.some(v=>!Number.isSafeInteger(v))))throw Error('투사체 안전 정수 범위 초과');
   if(r.entities.some(e=>e.some(v=>!Number.isSafeInteger(v))))throw Error('안전 정수 범위 초과');
   frames.push(r);count++;if(frames.length===600)flush();
  }
 }flush();
 if(result.frames!==count||result.ticks!==header.recordedTicks||result.blueWin!==header.recordedBlueWin)throw Error('결과 불일치');
 const manifest={...header,result,fps:60,chunkFrames:600,chunkCount:index,frameCount:count,catalog,itemSets,bytes};
 fs.writeFileSync(`${root}/manifest.json`,JSON.stringify(manifest));
 console.log(`재생 데이터 묶기 통과: ${count}프레임, ${index}청크, ${bytes}바이트`);
})();
