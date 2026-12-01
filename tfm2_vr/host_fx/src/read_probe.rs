//! 0.7.3 원본 getter가 읽는 Vec를 직접 읽는다. 게임 객체·함수 바이트를 쓰지 않는다.
use std::io::Write;
#[repr(C)]struct MemoryInfo{base:usize,allocation_base:usize,allocation_protect:u32,partition:u16,padding:u16,region_size:usize,state:u32,protect:u32,kind:u32,padding2:u32}
#[link(name="kernel32")]extern "system"{fn VirtualQuery(address:*const std::ffi::c_void,info:*mut MemoryInfo,length:usize)->usize;fn GetCurrentProcess()->isize;fn ReadProcessMemory(process:isize,address:*const std::ffi::c_void,buffer:*mut std::ffi::c_void,length:usize,read:*mut usize)->i32;}
pub fn bytes(address:usize,length:usize,alignment:usize)->Result<Vec<u8>,String>{
 if length==0{return Ok(Vec::new());}
 if address<0x10000||address%alignment!=0{return Err(format!("읽기 주소/정렬 범위 오류: 0x{address:x}/{alignment}"));}
 let end=address.checked_add(length).ok_or("읽기 크기 넘침")?;let mut cursor=address;
 while cursor<end{let mut info:MemoryInfo=unsafe{std::mem::zeroed()};let n=unsafe{VirtualQuery(cursor as *const _,&mut info,std::mem::size_of::<MemoryInfo>())};
  if n!=std::mem::size_of::<MemoryInfo>()||info.state!=0x1000||info.protect&0x101!=0||info.protect&0xee==0{return Err(format!("읽을 수 없는 메모리 범위 0x{cursor:x}"));}
  let next=info.base.checked_add(info.region_size).ok_or("메모리 범위 넘침")?;if next<=cursor{return Err("메모리 범위 진행 실패".into());}cursor=next.min(end);
 }
 let mut copy=vec![0u8;length];let mut read=0usize;
 let success=unsafe{ReadProcessMemory(GetCurrentProcess(),address as *const _,copy.as_mut_ptr().cast(),length,&mut read)};
 if success==0||read!=length{return Err(format!("운영체제 메모리 읽기 실패: 0x{address:x} {read}/{length}"));}
 Ok(copy)
}
pub fn word(data:&[u8],offset:usize)->u64{u64::from_le_bytes(data[offset..offset+8].try_into().unwrap())}
pub fn capture(out:&mut impl Write,base:usize,world:usize,wvt:usize,tick:u64,official:&[(u64,u64,u64,u64,u64,bool)])->Result<(),String>{
 let getter=bytes(wvt+0x228,8,8)?;if word(&getter,0)!=base as u64+0x168ff60{return Err("지원하지 않는 World 투사체 iterator. 임의 오프셋 읽기 중단".into());}
 // RVA168ff63..168ff75: World+808의 ptr와 +810의 len, 원소138바이트.
 let descriptor=bytes(world+0x800,0x48,8)?;let prefix=word(&descriptor,0);let pointer=word(&descriptor,8)as usize;let length=word(&descriptor,16)as usize;
 if length>10000||length!=official.len(){return Err(format!("공식/내부 투사체 수 불일치 {}/{length}",official.len()));}
 let raw=bytes(pointer,length.checked_mul(0x138).ok_or("투사체 길이 넘침")?,8)?;
 // World slot188 RVA1ed4330: 내부ID→u32인덱스@820/828→Vec@808/810.
 // 원본 갱신의 RVA1f0de2c..1f0de51은 병렬 ID Vec@838/840을 같은 순서로 사용한다.
 let id_pointer=word(&descriptor,0x38)as usize;let id_length=word(&descriptor,0x40)as usize;
 let map_pointer=word(&descriptor,0x20)as usize;let map_length=word(&descriptor,0x28)as usize;
 if id_length!=length||map_length>1_000_000{return Err("내부 ID 목록 범위/길이 오류".into());}
 let ids=bytes(id_pointer,id_length*8,8)?;
 write!(out,"{{\"type\":\"rawProjectileProbe\",\"tick\":{tick},\"prefixWord\":{prefix},\"count\":{length},\"records\":[").map_err(|e|e.to_string())?;
 for(index,(handle,x,y,caster,team,end))in official.iter().enumerate(){
  let internal_id=word(&ids,index*8)as usize;if internal_id>=map_length{return Err("내부 ID가 인덱스 맵 범위 초과".into());}
  let mapped=bytes(map_pointer+internal_id*4,4,4)?;
  if u32::from_le_bytes(mapped.try_into().unwrap())as usize!=index{return Err("내부 ID/원소 인덱스 역대조 불일치".into());}
  let row=&raw[index*0x138..(index+1)*0x138];let actual_team=if row[0]==0{word(row,8)}else{u64::MAX};
  // RVA351778e..35177c0의 실제 공식 정보 변환과 같은 원소인지 매 틱 검사한다.
  if *handle!=index as u64+1||(*x,*y,*caster,*team,*end)!=(word(row,0x100),word(row,0x108),word(row,0xf8),actual_team,row[0x130]!=0){return Err(format!("공식 정보와 내부 원소 불일치 tick={tick} handle={handle}"));}
  if index>0{write!(out,",").map_err(|e|e.to_string())?;}
  // 문자열 후보는 길이·용량·메모리 영역·UTF-8·허용 문자까지 확인하며 포인터는 역참조 전 검사한다.
  let capacity=word(row,0x90)as usize;let name_pointer=word(row,0x98)as usize;let name_length=word(row,0xa0)as usize;
  if name_length>256||capacity<name_length||capacity>4096{return Err(format!("종류 문자열 후보 범위 오류 tick={tick} cap={capacity} len={name_length}"));}
  let name_bytes=bytes(name_pointer,name_length,1)?;let name=std::str::from_utf8(&name_bytes).map_err(|_|"종류 문자열 후보 UTF-8 오류")?;
  if !name.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return Err("종류 문자열 후보에 허용하지 않은 문자".into());}
  let hex:String=row.iter().map(|b|format!("{b:02x}")).collect();
  let motion=word(row,0x40);let speed=match motion{2=>word(row,0x60).to_string(),6=>word(row,0x48).to_string(),_=>"null".into()};
  let target=if motion==6{word(row,0x50).to_string()}else{"null".into()};let remaining=if motion==4{word(row,0x60).to_string()}else{"null".into()};
  write!(out,"{{\"handle\":{handle},\"internalId\":{internal_id},\"kindKey\":\"{name}\",\"motionTag\":{motion},\"spawnTick\":{},\"speed\":{speed},\"target\":{target},\"remainingTicks\":{remaining},\"raw\":\"{hex}\"}}",word(row,0x120)).map_err(|e|e.to_string())?;
 }
 writeln!(out,"]}}").map_err(|e|e.to_string())?;Ok(())
}

/// 프레임 시작 쪽부터 안전하게 읽을 수 있는 만큼만 읽는다.
pub fn upto(address:usize,length:usize)->Vec<u8>{for n in [length,length/2,length/4,32,16]{if let Ok(v)=bytes(address,n,8){return v;}}Vec::new()}
fn hex(v:&[u8])->String{v.iter().map(|b|format!("{b:02x}")).collect()}
/// 오라클이 돌려준 프레임(out)의 이벤트 Vec(cap@0, ptr@8, len@10, 원소 90B: 태그 byte@0, 상자 포인터@8). 해제 전 복사만 한다.
/// 위치 갱신(17/18/19)과 통계(14)는 수만 세고, 나머지는 원소 앞 20B + 상자 앞 80B + 문자열(cap/ptr/len)로 읽히는 칸을 남긴다.
pub fn capture_events(out:&mut impl Write,frame:usize,tick:usize,_full:bool)->Result<(),String>{
 let head=bytes(frame,0x18,8)?;let pointer=word(&head,8)as usize;let length=word(&head,16)as usize;
 if length>100000{return Err(format!("이벤트 수 비정상 {length}"));}
 let raw=bytes(pointer,length.checked_mul(0x90).ok_or("길이 넘침")?,8)?;let mut first=true;
 for i in 0..length{let e=&raw[i*0x90..(i+1)*0x90];if matches!(e[0],14|17|18|19){continue;}
  if first{write!(out,"{{\"tick\":{tick},\"n\":{length},\"ev\":[").map_err(|e|e.to_string())?;first=false;}else{write!(out,",").map_err(|e|e.to_string())?;}
  let payload=word(e,8)as usize;let boxed=payload>0x10000&&payload%8==0&&e[0]<=13||e[0]==23||e[0]==24;
  let p=if boxed{upto(payload,0x80)}else{Vec::new()};let mut strings=String::new();
  for o in (0..p.len().saturating_sub(23)).step_by(8){let(c,q,n)=(word(&p,o)as usize,word(&p,o+8)as usize,word(&p,o+16)as usize);
   if n>0&&n<=64&&c>=n&&c<=256&&q>0x10000{if let Ok(b)=bytes(q,n,1){if b.iter().all(|b|b.is_ascii_alphanumeric()||*b==b'_'){if !strings.is_empty(){strings.push(',');}strings.push_str(&format!("[{o},\"{}\"]",std::str::from_utf8(&b).unwrap()));}}}}
  write!(out,"[{},{},\"{}\",\"{}\",[{strings}]]",e[0],u32::from_le_bytes(e[4..8].try_into().unwrap()),hex(&e[..0x20]),hex(&p)).map_err(|e|e.to_string())?;}
 if !first{writeln!(out,"]}}").map_err(|e|e.to_string())?;}Ok(())
}
