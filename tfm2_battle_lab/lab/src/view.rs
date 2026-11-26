//! view — 앱(화면)용 출력: ①세이브 검사 JSON ②프레임 이진 파일(BLF1) ③선수·개체 이름.
use crate::{lab::Sim, rd, read_word, rstr};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;

fn esc(s: &str) -> String { s.chars().map(|c| if c == '"' { '\'' } else if c == char::from(92) { '/' } else if c.is_control() { ' ' } else { c }).collect() }

/// 세이브 검사: 리플레이 목록·선수단·챔피언 목록·패치 버전 → JSON 한 개
pub unsafe fn inspect(db: usize, head: usize, out: &str, save: &str) -> bool {
    let mut s = String::new();
    let _ = write!(s, "{{\"save\":\"{}\",\"versions\":[", esc(save));
    let (ctrl, mask): (usize, usize) = (rd(db + 0x17cb0), rd(db + 0x17cb8));
    let mut first = true;
    if ctrl != 0 { for i in 0..=mask { if rd::<u8>(ctrl + i) & 0x80 == 0 { let _ = write!(s, "{}\"{}\"", if first { "" } else { "," }, esc(&rstr(ctrl - (i + 1) * 0x9030))); first = false; } } }
    let _ = write!(s, "],\"data_champions\":[");
    let (p, n): (usize, usize) = (rd(db + 0x9308 + 8), rd(db + 0x9308 + 16));
    for i in 0..n { let _ = write!(s, "{}\"{}\"", if i > 0 { "," } else { "" }, esc(&rstr(p + i * 0xb38 + 0x10))); }
    let _ = write!(s, "],\"replays\":[");
    let mut m: usize = rd(head + 0x330);
    let mut first = true;
    while m != head {
        if rd::<u8>(m + 0x321) == 0 {
            let k = |q: usize| (0..5).map(|i| rd::<u64>(q + 0x50 + i * 8)).sum::<u64>();
            let _ = write!(s, "{}{{\"key\":{},\"tick\":{},\"blue_win\":{},\"k0\":{},\"k1\":{},\"t0\":{},\"t1\":{},\"seed\":\"{}\",\"ver\":\"{}\",\"roster\":[", if first { "" } else { "," },
                rd::<usize>(m + 0x338), rd::<usize>(m + 0x318), rd::<u8>(m + 0x320), k(m + 0xa8), k(m + 0x1a0), rd::<usize>(m + 0x300), rd::<usize>(m + 0x308), rd::<u64>(m + 0x310), esc(&rstr(m + 0x60)));
            first = false;
            let mut f2 = true;
            for (t, off) in [(0, 0x30usize), (1, 0x48)] {
                let (rp, rn): (usize, usize) = (rd(m + off + 8), rd(m + off + 16));
                let mut v: Vec<usize> = (0..rn).map(|i| rp + i * 0x270).collect();
                v.sort_by_key(|a| rd::<u32>(a + 0x268));
                for a in v {
                    let (ip, il): (usize, usize) = (rd(a + 0x20), rd(a + 0x28));
                    let items: Vec<String> = if ip != 0 && il < 32 { (0..il).map(|k| rd::<u64>(ip + k * 8).to_string()).collect() } else { vec![] };
                    let st: Vec<String> = (0..17).map(|k| rd::<u64>(a + 0xc0 + k * 8).to_string()).collect();
                    let _ = write!(s, "{}{{\"team\":{t},\"pos\":{},\"champ\":\"{}\",\"ath\":{},\"stat\":[{}],\"items\":[{}]}}", if f2 { "" } else { "," }, rd::<u32>(a + 0x268), esc(&rstr(a)), rd::<usize>(a + 0x238), st.join(","), items.join(","));
                    f2 = false;
                }
            }
            s.push_str("]}");
        }
        m = rd(m + 0x330);
    }
    s.push_str("]}");
    match std::fs::write(out, s) { Ok(_) => true, Err(e) => { println!("INSPECT FAIL {e}"); false } }
}

/// 화면용 프레임 기록기(BLF1): 매 레코드 = u32 tick, u16 개체수, u16 투사체수, 개체 16B × n, 투사체 12B × n
pub struct Rec { f: std::io::BufWriter<std::fs::File>, pub every: usize, pn: HashMap<String, u16>, pub pnames: Vec<String>, known: HashMap<u64, ()> }
impl Rec {
    pub fn open(path: &str, every: usize) -> std::io::Result<Self> {
        let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path)?);
        f.write_all(b"BLF1")?;
        Ok(Rec { f, every: every.max(1), pn: HashMap::new(), pnames: vec![], known: HashMap::new() })
    }
    /// 한 틱 기록. 처음 보는 개체는 ndjson 에 이름 줄을 남긴다.
    pub unsafe fn frame(&mut self, sm: &Sim, world: usize, tick: usize, nd: &mut String) {
        let ids = sm.entities();
        let mut eb: Vec<u8> = Vec::with_capacity(ids.len() * 16);
        let mut cnt = 0u16;
        for h in ids {
            let Some((x, y)) = sm.pos(h) else { continue };
            let (hp, mx) = sm.hp(h).unwrap_or((0, 0));
            let kind = sm.pget(696, h) as u32;
            let team = sm.pget(88, h);
            let alive = sm.ent_bool(104, h);
            if !self.known.contains_key(&h) {
                self.known.insert(h, ());
                let _ = writeln!(nd, "{{\"t\":\"ent\",\"id\":{},\"name\":\"{}\",\"kind\":{kind},\"team\":{team},\"r\":{}}}", h - 1, esc(&sm.name(h)), sm.pget(144, h));
            }
            eb.extend_from_slice(&((h - 1) as u32).to_le_bytes());
            eb.extend_from_slice(&((x / 16).min(65535) as u16).to_le_bytes());
            eb.extend_from_slice(&((y / 16).min(65535) as u16).to_le_bytes());
            eb.extend_from_slice(&(hp.min(65535) as u16).to_le_bytes());
            eb.extend_from_slice(&(mx.min(65535) as u16).to_le_bytes());
            eb.extend_from_slice(&[kind as u8, team as u8, alive as u8, 0]);
            cnt += 1;
        }
        // 투사체: World+0x808 Vec(ptr@0x808+8? → VR 확인: ptr 0x808 len 0x810) 이름 String@+0x90 · 위치는 함수표
        let pl = sm.projectiles();
        let (vp, vn): (usize, usize) = (read_word(world + 0x808).unwrap_or(0), read_word(world + 0x810).unwrap_or(0));
        let mut pb: Vec<u8> = Vec::with_capacity(pl.len() * 12);
        let mut pc = 0u16;
        for (i, h) in pl.iter().enumerate() {
            let Some((x, y, caster, team)) = sm.proj_info(*h) else { continue };
            let name = if i < vn && vp > 0x10000 { let e = vp + i * 0x138; let (sp, sn) = (read_word(e + 0x98).unwrap_or(0), read_word(e + 0xa0).unwrap_or(0)); if sp > 0x10000 && sn > 0 && sn < 80 { let b: Vec<u8> = (0..sn).map(|k| { let w = read_word((sp + k) & !7).unwrap_or(0); (w >> (((sp + k) & 7) * 8)) as u8 }).collect(); String::from_utf8(b).unwrap_or_default() } else { String::new() } } else { String::new() };
            let idx = match self.pn.get(&name) { Some(v) => *v, None => { let v = self.pnames.len() as u16; self.pnames.push(name.clone()); self.pn.insert(name, v); v } };
            pb.extend_from_slice(&(caster as u32).to_le_bytes());
            pb.extend_from_slice(&((x / 16).min(65535) as u16).to_le_bytes());
            pb.extend_from_slice(&((y / 16).min(65535) as u16).to_le_bytes());
            pb.extend_from_slice(&idx.to_le_bytes());
            pb.extend_from_slice(&[team as u8, 0]);
            pc += 1;
        }
        let _ = self.f.write_all(&(tick as u32).to_le_bytes());
        let _ = self.f.write_all(&cnt.to_le_bytes());
        let _ = self.f.write_all(&pc.to_le_bytes());
        let _ = self.f.write_all(&eb);
        let _ = self.f.write_all(&pb);
    }
    pub fn finish(&mut self) { let _ = self.f.flush(); }
}
