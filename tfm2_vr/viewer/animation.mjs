// 원본 애니메이션 상태가 아닌 읽기 전용 경기 상태에서 고른 추정 동작이다.
export function disappearedRows(previous,current){
 const ids=new Set(current.map(r=>r[0]));return [...previous.values()].filter(r=>!ids.has(r[0])).map(r=>{const dead=[...r];dead[3]=0;dead[6]=0;return dead;});
}
export function chooseAnimation({row,next,previous,avatar,tick,players,currentPlayers,nearEnemy=false,discontinuity=false}){
 if(avatar.sampleTick===tick)return avatar.anim;
 const old=avatar.anim||{state:'idle',start:tick};
 const dx=row[1]-(previous?.[1]??row[1]),dy=row[2]-(previous?.[2]??row[2]);
 const future=next?Math.hypot(next[1]-row[1],next[2]-row[2]):0;
 const moving=Math.hypot(dx,dy)>60||future>60;
 const cooldown=currentPlayers.get(row[0]),before=players.get(row[0]);
 if(!discontinuity&&cooldown!==undefined&&before!==undefined&&cooldown>before+2)avatar.attackUntil=tick+24;
 let state;
 if(!row[6]||row[3]===0)state='dead';
 else if((avatar.attackUntil||0)>tick)state='attack';
 else if(moving)state='run';
 else if(cooldown===undefined&&nearEnemy)state='attack';
 else state='idle';
 avatar.sampleTick=tick;
 return {state,start:old.state===state&&!discontinuity?old.start:tick};
}
export function animationTag(sprite,meta,team,state){
 let tag=state;
 if(meta.kind==='minion')tag=`${meta.name.startsWith('range')?'range':'melee'}_${team===0?'blue':'red'}_${state}`;
 if(meta.name==='small_jiangshi')tag=`${state}_mini`;
 if(!sprite.anims[tag])tag=Object.keys(sprite.anims).find(k=>k.endsWith('idle'))||'idle';
 return tag;
}
export function sampleAnimation(anim,seconds,loop=true){
 const total=anim.frames.reduce((a,f)=>a+f.duration,0);
 let t=loop?((seconds%total)+total)%total:Math.max(0,Math.min(seconds,total-1e-6));
 for(const frame of anim.frames){if(t<frame.duration)return frame.data;t-=frame.duration;}
 return anim.frames.at(-1).data;
}
