export class Replay {
 constructor(manifest){this.meta=manifest;this.cache=new Map();this.pending=new Map();}
 async load(index){
  index=Math.max(0,Math.min(this.meta.chunkCount-1,index));
  if(this.cache.has(index))return this.cache.get(index);
  if(this.pending.has(index))return this.pending.get(index);
  const promise=fetch(`/cache/replay/chunks/${String(index).padStart(4,'0')}.json`).then(r=>{if(!r.ok)throw Error('재생 구간 읽기 실패');return r.json();}).then(frames=>{
   this.cache.set(index,frames);this.pending.delete(index);
   if(this.cache.size>5){for(const key of this.cache.keys()){if(Math.abs(key-index)>1){this.cache.delete(key);break;}}}
   return frames;
  }).catch(e=>{this.pending.delete(index);throw e;});this.pending.set(index,promise);return promise;
 }
 async seek(tick){const i=Math.floor(tick/this.meta.chunkFrames);await this.load(i);if(i+1<this.meta.chunkCount)await this.load(i+1);}
 pair(time){
  const tick=Math.max(0,Math.min(this.meta.result.ticks,time)),n=Math.floor(tick),i=Math.floor(n/this.meta.chunkFrames),j=n%this.meta.chunkFrames;
  const chunk=this.cache.get(i);if(!chunk){this.load(i).catch(console.error);return null;}
  if(j>this.meta.chunkFrames-120&&i+1<this.meta.chunkCount)this.load(i+1).catch(console.error);
  const a=chunk[j],b=chunk[j+1]||this.cache.get(i+1)?.[0]||a;return {a,b,alpha:tick-n};
 }
}
