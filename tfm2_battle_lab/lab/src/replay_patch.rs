//! 계산기 경기 → 게임 다시보기 공용 모듈 (2026-12-09 · 게임 0.8.0b 베타).
//! battle_lab 계산기(lab_worker)와 tfm2_ingame_lab(`#[path]` 로 이 파일을 그대로 씀)가 같은 코드로
//! 리플레이 기록(MatchReplayData)을 고치고 같은 해시를 계산한다 → 두 쪽 입력이 바이트 단위로 같은지 대조.
//!
//! 고치는 것 = 시나리오의 seed / swap / stat / items 뿐(기록 안에서 끝나는 것). 틱 개입·출전 필터·데이터 챔피언·
//! 설정 교체·소환사 주문·모드 dll 은 기록 밖이라 게임 다시보기로 옮겨지지 않는다(계산기가 export 에 blocked 로 적음).
//!
//! 0.8.0b 레이아웃(근거 = battle_lab `sim.rs` · ingame_lab `replay.rs` · REPORT battle_lab 02 §3b):
//!   MRD 0x358 · 로스터 Vec<MatchReplayAthlete> 블루 +0x30 / 레드 +0x48 (cap, ptr, len) · version String +0x60
//!   id +0x328 · 팀 id +0x330/+0x338 · seed +0x340 · tick +0x348 · 짧은기록 +0x351
//!   선수 0x270: champion String +0x0 · items Vec<u64> +0x18 · 능력치 수치 블록 +0xc0..+0x148(u64 17개) · id +0x238 · 포지션 +0x268
//! ⚠ 게임 버전이 바뀌면 이 상수들부터 다시 확인할 것.

// 0.8.0 정식(2026-12-09 G2): MRD 머리에 0x10 필드가 새로 생겨 전 필드 +0x10(clone 0x31d2990) · 선수 0x270 은 그대로(clone 0x2343e90 명령 동일)
pub const MRD_SIZE: usize = 0x368;
pub const ROSTERS: [usize; 2] = [0x40, 0x58];
pub const VERSION: usize = 0x70;
pub const ID: usize = 0x338;
pub const TEAMS: [usize; 2] = [0x340, 0x348];
pub const SEED: usize = 0x350;
pub const BRIEF: usize = 0x361;
pub const ATH: usize = 0x270;
pub const ATH_ITEMS: usize = 0x18;
pub const ATH_BLOCK: usize = 0xc0;
pub const ATH_BLOCK_LEN: usize = 0x88;
pub const ATH_ID: usize = 0x238;
pub const ATH_POS: usize = 0x268;

/// 계산기 `stat` 필드 이름(순서 = 수치 블록 안 u64 순서).
pub const FIELDS: [&str; 17] = ["last_hit", "skill_avoid", "skill_hit", "positioning", "control_speed", "concentration", "mental", "judgement", "order", "roaming", "aggressive", "ego", "top", "jungle", "mid", "bottom", "support"];

pub const EXPORT_MAGIC: &str = "# tfm2 battle_lab export v1";

/// 메모리 읽기(계산기 = 직접 복사 · 게임 안 = VEH 보호 복사).
pub type Reader<'a> = &'a dyn Fn(usize, &mut [u8]) -> bool;

fn word(read: Reader, addr: usize) -> Option<u64> {
    let mut b = [0u8; 8];
    read(addr, &mut b).then(|| u64::from_le_bytes(b))
}

fn string(read: Reader, addr: usize) -> Option<String> {
    let (ptr, len) = (word(read, addr + 8)? as usize, word(read, addr + 16)? as usize);
    if len > 256 { return None; }
    let mut b = vec![0u8; len];
    if len > 0 && !read(ptr, &mut b) { return None; }
    String::from_utf8(b).ok()
}

/// 시나리오 중 기록 안에서 끝나는 수정.
#[derive(Default, Clone, Debug)]
pub struct Edit {
    pub seed: Option<u64>,
    pub swaps: Vec<(u64, u32, String)>,
    pub stats: Vec<(u64, u32, String, f64)>,
    pub items: Vec<(u64, u32, Vec<i64>)>,
}

impl Edit {
    /// export 파일에 그대로 다시 쓰는 줄(계산기 시나리오 문법과 같음).
    pub fn lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(s) = self.seed { v.push(format!("seed {s}")); }
        for (t, p, c) in &self.swaps { v.push(format!("swap {t} {p} {c}")); }
        for (t, p, f, x) in &self.stats { v.push(format!("stat {t} {p} {f} {x}")); }
        for (t, p, l) in &self.items { v.push(format!("items {t} {p} {}", l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))); }
        v
    }
}

/// 틀 리플레이 신원(같은 세이브의 같은 기록인지 검사).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template { pub key: u64, pub id: u64, pub seed: u64, pub teams: [u64; 2], pub version: String }

pub fn template(read: Reader, mrd: usize, key: u64) -> Option<Template> {
    Some(Template {
        key,
        id: word(read, mrd + ID)?,
        seed: word(read, mrd + SEED)?,
        teams: [word(read, mrd + TEAMS[0])?, word(read, mrd + TEAMS[1])?],
        version: string(read, mrd + VERSION)?,
    })
}

/// (팀, 포지션) → 선수 기록 주소.
pub fn athlete(read: Reader, mrd: usize, team: u64, pos: u32) -> Option<usize> {
    let off = *ROSTERS.get(team as usize)?;
    let (ptr, len) = (word(read, mrd + off + 8)? as usize, word(read, mrd + off + 16)? as usize);
    if len > 16 { return None; }
    (0..len).map(|i| ptr.wrapping_add(i * ATH)).find(|&a| {
        let mut b = [0u8; 4];
        read(a + ATH_POS, &mut b) && u32::from_le_bytes(b) == pos
    })
}

/// 쓸 자리 하나.
pub struct Write { pub addr: usize, pub bytes: Vec<u8> }

fn words(v: &[u64]) -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() }

/// 수정 → 쓰기 목록. 새 문자열·빌드 목록은 새어 나가게(leak) 할당하고 cap=0 으로 넣는다
/// (게임이 그 기록을 버려도 해제하지 않게 · 계산기 swap 이 원래 쓰던 방식). 순서 = seed → swap → stat → items.
pub fn plan(read: Reader, mrd: usize, e: &Edit) -> Result<Vec<Write>, String> {
    let mut out = Vec::new();
    if let Some(s) = e.seed { out.push(Write { addr: mrd + SEED, bytes: s.to_le_bytes().to_vec() }); }
    for (t, p, c) in &e.swaps {
        let a = athlete(read, mrd, *t, *p).ok_or_else(|| format!("swap: 선수 없음 {t} {p}"))?;
        let b: &'static str = Box::leak(c.clone().into_boxed_str());
        out.push(Write { addr: a, bytes: words(&[0, b.as_ptr() as u64, b.len() as u64]) });
    }
    for (t, p, f, v) in &e.stats {
        let a = athlete(read, mrd, *t, *p).ok_or_else(|| format!("stat: 선수 없음 {t} {p}"))?;
        let idx: Vec<usize> = if f == "all" { (0..12).collect() } else {
            vec![FIELDS.iter().position(|x| x == f).ok_or_else(|| format!("stat: 필드 {f} 모름 ({})", FIELDS.join(" ")))?]
        };
        for i in idx { out.push(Write { addr: a + ATH_BLOCK + i * 8, bytes: (*v as u64).to_le_bytes().to_vec() }); }
    }
    for (t, p, v) in &e.items {
        let a = athlete(read, mrd, *t, *p).ok_or_else(|| format!("items: 선수 없음 {t} {p}"))?;
        let buf: Vec<u64> = v.iter().filter(|x| **x >= 0).map(|x| *x as u64).collect();
        let lk: &'static mut [u64] = Box::leak(buf.into_boxed_slice());
        out.push(Write { addr: a + ATH_ITEMS, bytes: words(&[0, lk.as_ptr() as u64, lk.len() as u64]) });
    }
    Ok(out)
}

/// 기록 입력 해시(FNV-1a 64) — 포인터는 빼고 값만: seed · 팀별 선수 수 · 선수마다 포지션·id·챔피언 문자열·빌드 목록·능력치 블록.
pub fn hash(read: Reader, mrd: usize) -> Option<u64> {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |b: &[u8]| for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3); };
    eat(&word(read, mrd + SEED)?.to_le_bytes());
    for off in ROSTERS {
        let (ptr, len) = (word(read, mrd + off + 8)? as usize, word(read, mrd + off + 16)? as usize);
        if len > 16 { return None; }
        eat(&(len as u64).to_le_bytes());
        for i in 0..len {
            let a = ptr.wrapping_add(i * ATH);
            let mut pos = [0u8; 4];
            if !read(a + ATH_POS, &mut pos) { return None; }
            eat(&pos);
            eat(&word(read, a + ATH_ID)?.to_le_bytes());
            let champ = string(read, a)?;
            eat(&(champ.len() as u64).to_le_bytes());
            eat(champ.as_bytes());
            let (ip, il) = (word(read, a + ATH_ITEMS + 8)? as usize, word(read, a + ATH_ITEMS + 16)? as usize);
            if il > 64 { return None; }
            eat(&(il as u64).to_le_bytes());
            let mut items = vec![0u8; il * 8];
            if il > 0 && !read(ip, &mut items) { return None; }
            eat(&items);
            let mut block = [0u8; ATH_BLOCK_LEN];
            if !read(a + ATH_BLOCK, &mut block) { return None; }
            eat(&block);
        }
    }
    Some(h)
}

/// 계산기가 쓰는 export 파일 내용.
pub fn export_text(save: &str, exe_size: u64, t: &Template, e: &Edit, hash: u64, blocked: &[String], result: &[String]) -> String {
    let mut s = format!("{EXPORT_MAGIC}\nexe_size {exe_size}\nsave {save}\nkey {}\ntemplate {} {} {} {} {}\n", t.key, t.id, t.seed, t.teams[0], t.teams[1], t.version);
    for l in e.lines() { s += &l; s.push('\n'); }
    s += &format!("hash {hash:016x}\n");
    if !blocked.is_empty() { s += &format!("blocked {}\n", blocked.join(" · ")); }
    for l in result { s += l; s.push('\n'); }
    s
}

/// 게임 안에서 읽은 export.
pub struct Import { pub exe_size: u64, pub save: String, pub template: Template, pub edit: Edit, pub hash: u64, pub blocked: Option<String>, pub result: Vec<String> }

pub fn parse_import(text: &str) -> Result<Import, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some(EXPORT_MAGIC) { return Err("export 파일 머리가 아님".into()); }
    let (mut exe_size, mut save, mut key, mut tmpl, mut hash, mut blocked) = (0u64, String::new(), None, None, None, None);
    let mut edit = Edit::default();
    let mut result = Vec::new();
    for (ln, raw) in lines.enumerate() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') { continue; }
        let w: Vec<&str> = l.split_whitespace().collect();
        let e = |m: &str| format!("{}줄 {m}: {l}", ln + 2);
        let n = |i: usize| -> Result<u64, String> { w.get(i).and_then(|x| x.parse().ok()).ok_or_else(|| e("숫자 아님")) };
        match w[0] {
            "exe_size" => exe_size = n(1)?,
            "save" => save = l[4..].trim().to_string(),
            "key" => key = Some(n(1)?),
            "template" => tmpl = Some((n(1)?, n(2)?, [n(3)?, n(4)?], w.get(5).unwrap_or(&"").to_string())),
            "seed" => edit.seed = Some(n(1)?),
            "swap" => edit.swaps.push((n(1)?, n(2)? as u32, w.get(3).ok_or_else(|| e("챔피언"))?.to_string())),
            "stat" => edit.stats.push((n(1)?, n(2)? as u32, w.get(3).ok_or_else(|| e("필드"))?.to_string(),
                w.get(4).and_then(|x| x.parse().ok()).ok_or_else(|| e("값"))?)),
            "items" => edit.items.push((n(1)?, n(2)? as u32, w.get(3).ok_or_else(|| e("목록"))?.split(',')
                .map(|x| x.parse::<i64>()).collect::<Result<_, _>>().map_err(|_| e("목록"))?)),
            "hash" => hash = Some(u64::from_str_radix(w.get(1).ok_or_else(|| e("값 없음"))?, 16).map_err(|_| e("hash"))?),
            "blocked" => blocked = Some(l[7..].trim().to_string()),
            "result" | "player" => result.push(l.to_string()),
            _ => return Err(e("모르는 줄")),
        }
    }
    let key = key.ok_or("key 없음")?;
    let (id, seed, teams, version) = tmpl.ok_or("template 없음")?;
    Ok(Import { exe_size, save, template: Template { key, id, seed, teams, version }, edit, hash: hash.ok_or("hash 없음")?, blocked, result })
}
