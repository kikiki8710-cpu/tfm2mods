//! 0.7.3 읽기 전용 틱 추출. 슬롯 오프셋은 설치 SDK SimVtableV1의 C 레이아웃으로 계산한다.
use std::{collections::{HashSet,HashMap}, fs::File, io::{BufWriter, Write}};
use mod_api_stable::{SimVtableV1,ProjectileInfoV1,CcV1,KillLogV1};
use crate::{rd, rstr};
pub struct Exporter {
    base:usize,read_probe:bool,out: BufWriter<File>, api: &'static SimVtableV1, state: Box<[usize;2]>,
    known: HashSet<u64>, frames: usize,item_sets:HashMap<Vec<String>,usize>,last_kill_count:usize,
}
fn esc(s: &str) -> String {
    let mut out=String::from("\"");
    for c in s.chars() { match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"), c if c < ' ' => out.push_str(&format!("\\u{:04x}",c as u32)), c=>out.push(c) } }
    out.push('"'); out
}
impl Exporter {
    pub unsafe fn open(base: usize, world: usize, wvt: usize, mrd: usize) -> Result<Option<Self>,String> {
        let Ok(path)=std::env::var("VR_EXPORT") else { return Ok(None) };
        let file=File::create(&path).map_err(|e|format!("추출 파일 열기 실패: {e}"))?;
        let mut out=BufWriter::with_capacity(1<<20,file);
        let roster=|off:usize| -> String {
            let ptr:usize=rd(mrd+off+8);let len:usize=rd(mrd+off+16);
            let mut a:Vec<(u32,String)>=(0..len).map(|i|{let p=ptr+i*0x270;(rd(p+0x268),esc(&rstr(p)))}).collect();
            a.sort_by_key(|x|x.0);format!("[{}]",a.into_iter().map(|x|x.1).collect::<Vec<_>>().join(","))
        };
        writeln!(out,"{{\"type\":\"header\",\"version\":4,\"gameVersion\":\"0.7.3\",\"key\":{},\"seed\":\"{}\",\"recordedTicks\":{},\"recordedBlueWin\":{},\"roster\":[{},{}],\"coordinates\":\"game-u64\",\"animation\":\"estimated\"}}",
            rd::<usize>(mrd+0x338),rd::<u64>(mrd+0x310),rd::<usize>(mrd+0x318),rd::<u8>(mrd+0x320)!=0,roster(0x30),roster(0x48)).map_err(|e|e.to_string())?;
        let api=&*((base+0x438ca60) as *const SimVtableV1);
        if api.size != 720 {return Err(format!("0.7.3 함수표 크기 불일치: {}",api.size))}
        if api.projectile_count.is_none()||api.projectile_at.is_none()||api.projectile_is_valid.is_none()||api.projectile_info.is_none(){return Err("공식 SDK 투사체 읽기 슬롯 없음".into());}
        println!("[0.7.3 투사체 SDK] info 슬롯+0x{:x} · 함수 RVA=0x{:x}",std::mem::offset_of!(SimVtableV1,projectile_info),api.projectile_info.unwrap()as usize-base);
        println!("[0.7.3 UI SDK] score 슬롯+0x{:x} RVA0x{:x} · respawn 슬롯+0x{:x} RVA0x{:x} · killLog 슬롯+0x{:x} RVA0x{:x} · World scoreDiff RVA0x{:x}",std::mem::offset_of!(SimVtableV1,score_diff),api.score_diff.ok_or("score 읽기 없음")?as usize-base,std::mem::offset_of!(SimVtableV1,player_respawn_time),api.player_respawn_time.ok_or("respawn 읽기 없음")?as usize-base,std::mem::offset_of!(SimVtableV1,kill_log_at),api.kill_log_at.ok_or("killLog 읽기 없음")?as usize-base,rd::<usize>(wvt+0x258)-base);
        Ok(Some(Self{base,read_probe:std::env::var("VR_READ_PROBE").as_deref()==Ok("1"),out,api,state:Box::new([world,wvt]),known:HashSet::new(),frames:0,item_sets:HashMap::new(),last_kill_count:0}))
    }
    pub unsafe fn frame(&mut self)->Result<(),String>{
        let st=self.state.as_ptr() as *const std::ffi::c_void;let a=self.api;
        let n=(a.entity_count.unwrap())(st);
        if n>10000{return Err(format!("엔티티 수 비정상: {n}"))}
        let mut rows=Vec::with_capacity(n);let mut cc_rows=Vec::new();
        for i in 0..n {
            let h=(a.entity_at.unwrap())(st,i);let id=h.0;let (mut x,mut y,mut hp,mut max)=(0,0,0,0);
            if !(a.entity_pos.unwrap())(st,h,&mut x,&mut y) || !(a.entity_hp.unwrap())(st,h,&mut hp,&mut max) {continue}
            let cc_count=(a.entity_cc_count.ok_or("CC 읽기 없음")?)(st,h);if cc_count>1024{return Err("CC 수 비정상".into());}for index in 0..cc_count{let mut cc=CcV1::default();if(a.entity_cc_at.unwrap())(st,h,index,&mut cc){cc_rows.push(format!("[{},{},{},{},{},{},{},{}]",id,cc.kind,cc.tick,esc(cc.name()),cc.dx,cc.dy,cc.speed,cc.target));}}
            let kind=if (a.entity_is_champion.unwrap())(st,h){"champion"} else if (a.entity_is_tower.unwrap())(st,h){"tower"} else if (a.entity_is_minion.unwrap())(st,h){"minion"} else {"other"};
            if self.known.insert(h.0) {
                let mut len=0;let f=a.entity_name.unwrap();
                f(st,h,std::ptr::null_mut(),0,&mut len);
                if len>4096{return Err("엔티티 이름 길이 비정상".into())}
                let mut buf=vec![0u8;len+1];let mut actual=0;
                let ok=f(st,h,buf.as_mut_ptr(),buf.len(),&mut actual);
                let name=if ok{String::from_utf8_lossy(&buf[..actual.min(buf.len())]).into_owned()}else{String::new()};
                writeln!(self.out,"{{\"type\":\"entity\",\"id\":{id},\"kind\":{},\"name\":{}}}",esc(kind),esc(&name)).map_err(|e|e.to_string())?;
            }
            rows.push(format!("[{id},{x},{y},{hp},{max},{},{},{},{}]",{ let t=(a.entity_team.unwrap())(st,h); if t < 2 {t as i32} else {-1} },(a.entity_is_alive.unwrap())(st,h) as u8,(a.entity_level.unwrap())(st,h),(a.entity_shield.unwrap())(st,h)));
        }
        let mut kills=[0usize;2];let mut players=Vec::new();let mut cooldowns=Vec::new();let mut ui_players=Vec::new();
        for i in 0..(a.player_count.unwrap())(st) {
            let p=(a.player_at.unwrap())(st,i);let t=(a.player_team.unwrap())(st,p);let k=(a.player_kills.unwrap())(st,p);
            if t<2 {kills[t]+=k}
            let (mut attack,mut skill,mut skill2,mut ult)=(0,0,0,0);
            (a.player_cooldowns.unwrap())(st,p,&mut attack,&mut skill,&mut skill2,&mut ult);
            let champion=(a.player_champion.unwrap())(st,p).0;players.push(format!("[{},{}]",champion,attack));cooldowns.push(format!("[{champion},{attack},{skill},{skill2},{ult}]"));
            let item_count=(a.player_item_count.ok_or("아이템 읽기 없음")?)(st,p);if item_count>100{return Err("아이템 수 비정상".into());}let mut items=Vec::new();for index in 0..item_count{let mut len=0;let f=a.player_item_key_at.unwrap();f(st,p,index,std::ptr::null_mut(),0,&mut len);if len>4096{return Err("아이템 키 길이 비정상".into());}let mut buf=vec![0u8;len+1];let mut actual=0;if f(st,p,index,buf.as_mut_ptr(),buf.len(),&mut actual){items.push(String::from_utf8_lossy(&buf[..actual.min(buf.len())]).into_owned());}}
            let item_set=if let Some(id)=self.item_sets.get(&items){*id}else{let id=self.item_sets.len();writeln!(self.out,"{{\"type\":\"itemSet\",\"id\":{id},\"keys\":[{}]}}",items.iter().map(|k|esc(k)).collect::<Vec<_>>().join(",")).map_err(|e|e.to_string())?;self.item_sets.insert(items,id);id};
            ui_players.push(format!("[{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}]",p.0,champion,t,(a.player_lane.unwrap())(st,p),(a.player_level.unwrap())(st,p),(a.player_gold.unwrap())(st,p),(a.player_is_alive.unwrap())(st,p)as u8,(a.player_respawn_time.unwrap())(st,p),k,(a.player_deaths.unwrap())(st,p),(a.player_assists.unwrap())(st,p),item_set,attack,skill,skill2,ult));
        }
        let log_count=(a.kill_log_count.ok_or("킬 로그 읽기 없음")?)(st);if log_count<self.last_kill_count||log_count>100000{return Err("킬 로그 수 비정상".into());}let mut kill_new=Vec::new();for index in self.last_kill_count..log_count{let mut k=KillLogV1::default();if(a.kill_log_at.unwrap())(st,index,&mut k){kill_new.push(format!("[{},{},{},{},[{}]]",k.tick,k.killer_team,k.killer_position,k.killed_position,k.assist_positions[..k.assist_count.min(4)as usize].iter().map(|v|v.to_string()).collect::<Vec<_>>().join(",")));}}self.last_kill_count=log_count;
        let ui=format!("{{\"scoreDiff\":[{},{}],\"players\":[{}],\"cc\":[{}],\"killLogNew\":[{}]}}",(a.score_diff.unwrap())(st,0),(a.score_diff.unwrap())(st,1),ui_players.join(","),cc_rows.join(","),kill_new.join(","));
        let projectile_count=(a.projectile_count.unwrap())(st);if projectile_count>10000{return Err(format!("투사체 수 비정상: {projectile_count}"));}let mut projectiles=Vec::with_capacity(projectile_count);let mut official=Vec::with_capacity(projectile_count);
        for i in 0..projectile_count{let handle=(a.projectile_at.unwrap())(st,i);if !(a.projectile_is_valid.unwrap())(st,handle){continue;}let mut p=ProjectileInfoV1::default();if !(a.projectile_info.unwrap())(st,handle,&mut p){continue;}if handle.0>9_007_199_254_740_991||p.caster_id>9_007_199_254_740_991{return Err("투사체 식별자가 안전 정수 범위를 넘었습니다".into());}official.push((handle.0,p.x,p.y,p.caster_id as u64,p.team as u64,p.is_end));let team=if p.team<2{p.team as i32}else{-1};projectiles.push(format!("[{},{},{},{},{},{}]",handle.0,p.x,p.y,p.caster_id,team,p.is_end as u8));}
        if self.read_probe{crate::read_probe::capture(&mut self.out,self.base,self.state[0],self.state[1],(a.tick.unwrap())(st)as u64,&official)?;}
        writeln!(self.out,"{{\"type\":\"frame\",\"tick\":{},\"kills\":[{},{}],\"entities\":[{}],\"players\":[{}],\"projectileCount\":{},\"projectiles\":[{}],\"cooldowns\":[{}],\"ui\":{}}}",
            (a.tick.unwrap())(st),kills[0],kills[1],rows.join(","),players.join(","),projectile_count,projectiles.join(","),cooldowns.join(","),ui).map_err(|e|e.to_string())?;
        self.frames+=1;Ok(())
    }
    pub fn finish(&mut self,ticks:usize,blue_win:bool,k:(u64,u64))->Result<(),String>{
        writeln!(self.out,"{{\"type\":\"result\",\"ticks\":{ticks},\"blueWin\":{blue_win},\"playerKills\":[{},{}],\"frames\":{}}}",k.0,k.1,self.frames).map_err(|e|e.to_string())?;
        self.out.flush().map_err(|e|e.to_string())
    }
}
