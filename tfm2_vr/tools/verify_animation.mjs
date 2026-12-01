import fs from 'node:fs';
import readline from 'node:readline';
import assert from 'node:assert/strict';
import {chooseAnimation,animationTag,sampleAnimation,disappearedRows} from '../viewer/animation.mjs';
const meta=JSON.parse(fs.readFileSync('_cache/replay/manifest.json')),assets=JSON.parse(fs.readFileSync('_cache/assets/manifest.json'));
let previous=new Map(),players=new Map(),avatars=new Map(),counts={},examples={},total=0;
for await(const line of readline.createInterface({input:fs.createReadStream('_cache/replay/match.ndjson')})){
 const frame=JSON.parse(line);if(frame.type!=='frame')continue;
 const current=new Map(frame.players);
 for(const row of [...frame.entities,...disappearedRows(previous,frame.entities)]){
  const m=meta.catalog[row[0]];if(m.kind!=='champion')continue;
  let avatar=avatars.get(row[0]);if(!avatar){avatar={anim:{state:'idle',start:frame.tick}};avatars.set(row[0],avatar);}
  avatar.anim=chooseAnimation({row,previous:previous.get(row[0]),avatar,tick:frame.tick,players,currentPlayers:current});
  const state=avatar.anim.state;counts[state]=(counts[state]||0)+1;examples[state]??={tick:frame.tick,id:row[0],name:m.name};
  const sprite=assets.sprites['champions/'+m.name],tag=animationTag(sprite,m,row[5],state),rect=sampleAnimation(sprite.anims[tag],(frame.tick-avatar.anim.start)/60,state!=='dead');
  assert(rect.x>=0&&rect.y>=0&&rect.x+rect.w<=sprite.width&&rect.y+rect.h<=sprite.height);total++;
 }
 previous=new Map(frame.entities.map(r=>[r[0],r]));players=current;
}
for(const state of ['idle','run','attack','dead'])assert(counts[state]>0,`상태 미검출 ${state}`);
for(const team of [0,1])for(const kind of ['melee','range'])for(const state of ['idle','run','attack','dead']){
 const tag=animationTag(assets.sprites['UI_aseprite/minion'],{kind:'minion',name:kind+'_minion'},team,state);
 assert(assets.sprites['UI_aseprite/minion'].anims[tag],`미니언 태그 누락 ${tag}`);
}
const report={검증:'통과',description:'원본 경기 상태에서 추정한 동작이며 원본 동작 일치 검증은 아님',total,counts,examples};
fs.writeFileSync('_tmp/logs/stage4_animation.json',JSON.stringify(report,null,2));console.log(JSON.stringify(report));
