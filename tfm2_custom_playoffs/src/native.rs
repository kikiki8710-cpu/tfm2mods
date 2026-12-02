use mod_api_stable::{ClientCtxV1, ServerCtxV1, StableClient, StableServerCtx, UiVtableV1};
use std::{ffi::c_void, mem, ptr};

const MATCH_GET: usize = 0x3a936c0;
const MATCH_SET: usize = 0x3a94280;
const MATCH_LOOKUP: usize = 0xa5bd80;
const MATCH_INSERT: usize = 0x151ce90;
const ADD_DAYS: usize = 0x54f20;
const MATCH_TABLE: usize = 0x19430; // 0.8.0b(0.7.4=0x17af8 · MATCH_INSERT `lea rax,[rsi+0x19430]`)
const MATCH_ID: usize = 0x19460; // 0.8.0b(0.7.4=0x17b28 · MATCH_INSERT `inc qword [rsi+0x19460]`)
const GAME_DATE: usize = 0x19ab8; // 0.8.0b(0.7.4=0x180c0 · disp 쌍 243표 · 0x1748dc0 `mov r15d,[r12+0x19ab8]`)
const IMAGE_STAMP: u32 = 0x6b0f74cf; // 0.8.0b PE TimeDateStamp(0.7.4=0x6b065ac0)
const IMAGE_SIZE: u32 = 0x6149000; // 0.8.0b SizeOfImage(0.7.4=0x5a31000)
const YEAR_LIST: usize = 0x19530; // 0.8.0b(0.7.4=0x17bf8 · 0x1748dc0 `mov rax,[r12+0x19530]; mov r8,[rax+0x48]` 노드 꼴 동일)
const CUP_DRAW_CALL: usize = 0x1454551;
const CUP_DRAW: usize = 0x1b24070;
const STOCK_CUP_CALL: [u8; 5] = [0xe8, 0x1a, 0xfb, 0x6c, 0x00]; // 0.8.0b call 0x1b24070 @0x1454551 (0.7.4 = e8 4a 0a 4a 00)
const UI_FIND: usize = 0x1c4310;
const DROPDOWN_SET: usize = 0x2191d0;
const UI_VTABLE: usize = 0x49a4d60;
const UI_STATE_GET: usize = 0x3a60cd0;
// Database.international_seed_cache: Vec<InternationalSeedCacheEntry> {cap, ptr, len}.
// Entry 0x58B = cm/ce/cw Vec<SeedSlotEntry>{cap, ptr, len} @0/0x18/0x30, year @0x48, season u8 @0x50.
// SeedSlotEntry 24B = region_id @0, slots @8, rating i32 @0x10 (RE 2026-12-02 · 0.7.4).
const SEED_CACHE: usize = 0x16e50; // 0.8.0b(0.7.4=0x169a0 · 0x1b2b900 `mov rdi,[rsi+0x16e58]; imul rdx,rdx,0x58` 엔트리 0x58·year@0x48·season@0x50 동일)

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> usize;
    fn ReadProcessMemory(
        process: usize, address: usize, output: *mut c_void, bytes: usize, read: *mut usize,
    ) -> i32;
    fn VirtualAlloc(address: usize, bytes: usize, allocation: u32, protection: u32) -> usize;
    fn VirtualFree(address: usize, bytes: usize, free: u32) -> i32;
    fn VirtualProtect(address: usize, bytes: usize, protection: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: usize, address: usize, bytes: usize) -> i32;
    fn GetProcessHeap() -> usize;
    fn HeapAlloc(heap: usize, flags: u32, size: usize) -> *mut u8;
    fn HeapFree(heap: usize, flags: u32, data: *mut u8) -> i32;
}

fn read<const N: usize>(address: usize) -> Option<[u8; N]> {
    let mut output = [0; N];
    let mut bytes = 0;
    let result = unsafe {
        ReadProcessMemory(GetCurrentProcess(), address, output.as_mut_ptr().cast(), N, &mut bytes)
    };
    (result != 0 && bytes == N).then_some(output)
}

fn usize_at(address: usize) -> Option<usize> {
    read(address).map(usize::from_le_bytes)
}

fn u32_at(address: usize) -> Option<u32> {
    read(address).map(u32::from_le_bytes)
}

#[repr(C)]
struct DropdownItem {
    icon: [u8; 0xd0],
    color: [f32; 4],
    text: [usize; 3],
}

const _: () = assert!(mem::size_of::<DropdownItem>() == 0xf8);

pub struct Dropdowns {
    base: usize,
    root: usize,
}

impl Dropdowns {
    pub fn open(client: &StableClient<'_>) -> Option<Self> {
        let base = unsafe { GetModuleHandleW(ptr::null()) };
        let header = u32_at(base + 0x3c)? as usize;
        if header >= 0x1000 || u32_at(base + header + 8) != Some(IMAGE_STAMP)
            || u32_at(base + header + 80) != Some(IMAGE_SIZE)
            || read::<16>(base + UI_FIND) != Some([0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x53,0x48,0x83,0xec,0x20,0x48])
            || read::<16>(base + DROPDOWN_SET) != Some([0x55,0x41,0x57,0x41,0x56,0x56,0x57,0x53,0x48,0x83,0xec,0x58,0x48,0x8d,0x6c,0x24])
            || mem::size_of::<StableClient<'_>>() != mem::size_of::<usize>()
        {
            return None;
        }
        let raw = usize_at(client as *const StableClient<'_> as usize)?;
        let ui = usize_at(raw + mem::offset_of!(ClientCtxV1, ui))?;
        if ui != base + UI_VTABLE
            || usize_at(ui + mem::offset_of!(UiVtableV1, state_get_json)) != Some(base + UI_STATE_GET)
        {
            return None;
        }
        let state = usize_at(raw + mem::offset_of!(ClientCtxV1, state))?;
        let root = usize_at(state + 0x70)?;
        (root != 0).then_some(Self { base, root })
    }

    pub fn set(&self, client: &StableClient<'_>, path: &str, labels: &[String], selected: usize) -> bool {
        if client.ui_runner_name(path).as_deref() != Some("dropdown") || labels.is_empty() {
            return false;
        }
        let segments: Vec<_> = path.split('.').map(|p| [p.as_ptr() as usize, p.len()]).collect();
        let find: unsafe extern "system" fn(usize, *const [usize; 2], usize) -> usize =
            unsafe { mem::transmute(self.base + UI_FIND) };
        let node = unsafe { find(self.root, segments.as_ptr(), segments.len()) };
        let Some(runner) = usize_at(node + 0x230).filter(|&runner| runner != 0) else { return false; };
        unsafe {
            // The game's setter and destructor release nonzero-capacity buffers with HeapFree.
            let heap = GetProcessHeap();
            let items = HeapAlloc(heap, 0, labels.len() * mem::size_of::<DropdownItem>()).cast::<DropdownItem>();
            if items.is_null() {
                return false;
            }
            for (index, label) in labels.iter().enumerate() {
                let buffer = HeapAlloc(heap, 0, label.len().max(1));
                if buffer.is_null() {
                    for prior in 0..index {
                        HeapFree(heap, 0, (*items.add(prior)).text[1] as *mut u8);
                    }
                    HeapFree(heap, 0, items.cast());
                    return false;
                }
                ptr::copy_nonoverlapping(label.as_ptr(), buffer, label.len());
                items.add(index).write(DropdownItem {
                    icon: [0; 0xd0],
                    color: [0.91, 0.91, 0.91, 1.0],
                    text: [label.len().max(1), buffer as usize, label.len()],
                });
            }
            let input = [labels.len(), items as usize, labels.len()];
            let set: unsafe extern "system" fn(usize, usize, *const [usize; 3]) =
                mem::transmute(self.base + DROPDOWN_SET);
            set(runner, selected, &input);
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamSource {
    Normal(usize),
    Winner(usize),
    Loser(usize),
    Rank(usize, u8),
    Pending,
}

impl TeamSource {
    fn words(self) -> [usize; 3] {
        match self {
            Self::Normal(id) => [0, id, 0],
            Self::Winner(id) => [1, id, 0],
            Self::Loser(id) => [2, id, 0],
            Self::Rank(id, rank) => [3, id, usize::from(rank)],
            Self::Pending => [1, usize::MAX, 0],
        }
    }

    pub fn json(self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::Normal(id) => json!({"Normal": id}),
            Self::Winner(id) => json!({"WinnerOf": id}),
            Self::Loser(id) => json!({"LoserOf": id}),
            Self::Rank(id, rank) => json!({"CompetitionRank": [id, rank]}),
            Self::Pending => Self::Winner(usize::MAX).json(),
        }
    }
}

#[repr(align(16))]
pub struct NewMatch([u8; 0xa0]);

impl NewMatch {
    fn word(&mut self, offset: usize, value: usize) {
        self.0[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    pub fn set_fixture(&mut self, sources: [TeamSource; 2], need_win: u8, date: u32, seconds: u32) {
        for (index, source) in sources.into_iter().enumerate() {
            for (i, word) in source.words().into_iter().enumerate() {
                self.word(0x28 + index * 0x20 + i * 8, word);
            }
        }
        self.word(0x88, usize::from(need_win));
        self.0[0x90..0x94].copy_from_slice(&date.to_le_bytes());
        self.0[0x94..0x98].copy_from_slice(&seconds.to_le_bytes());
        self.0[0x98..0x9c].fill(0);
    }
}

pub struct Game {
    base: usize,
    db: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct SeedSlot {
    pub region: usize,
    pub slots: usize,
}

/// groups = [Champions·Masters, Challengers Eastern, Challengers Western]
#[derive(Clone, Debug)]
pub struct SeedEntry {
    pub year: usize,
    pub season: u8,
    pub groups: [Vec<SeedSlot>; 3],
}

impl Game {
    pub fn open(ctx: &StableServerCtx<'_>) -> Result<Self, String> {
        let failed = crate::lang::l("현재 실행 파일의 경기 데이터 구조를 확인할 수 없습니다.", "Cannot verify the match data layout of this game build.").to_string();
        let base = unsafe { GetModuleHandleW(ptr::null()) };
        let header = u32_at(base + 0x3c).ok_or_else(|| failed.clone())? as usize;
        if header >= 0x1000
            || u32_at(base + header + 8) != Some(IMAGE_STAMP)
            || u32_at(base + header + 80) != Some(IMAGE_SIZE)
            || read::<24>(base + MATCH_INSERT)
                != Some([0x56,0x57,0x53,0x48,0x81,0xec,0x60,0x01,0,0,0x48,0x89,0xce,0x80,0xb9,0x3b,0x07,0,0,0x02,0x75,0x1e,0x80,0xba]) // 0.8.0b: cmp byte [rcx+0x73b],2 (GameModeKind 0x73a→0x73b)
            || read::<16>(base + ADD_DAYS)
                != Some([0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x28,0x41,0x89,0xca,0x41,0xc1,0xea,0x04,0x41])
            || read::<16>(base + MATCH_LOOKUP)
                != Some([0x56,0x48,0x83,0x79,0x18,0,0x0f,0x84,0x9f,0,0,0,0x48,0xb8,0xc5,0xa9])
        {
            return Err(failed);
        }
        if mem::size_of::<StableServerCtx>() != mem::size_of::<usize>() {
            return Err(failed);
        }
        let ctx_address = ctx as *const StableServerCtx<'_> as usize;
        let raw = usize_at(ctx_address).ok_or_else(|| failed.clone())?;
        if usize_at(raw) != Some(mem::size_of::<ServerCtxV1>()) {
            return Err(failed);
        }
        let vtable = usize_at(raw + mem::offset_of!(ServerCtxV1, vtable)).ok_or_else(|| failed.clone())?;
        let get = mem::offset_of!(mod_api_stable::ServerVtableV1, record_get_json);
        let set = mem::offset_of!(mod_api_stable::ServerVtableV1, record_set_json);
        if usize_at(vtable + get) != Some(base + MATCH_GET)
            || usize_at(vtable + set) != Some(base + MATCH_SET)
        {
            return Err(failed);
        }
        let state = usize_at(raw + mem::offset_of!(ServerCtxV1, state)).ok_or_else(|| failed.clone())?;
        let db = usize_at(state + 0x10).ok_or_else(|| failed.clone())?;
        let game = Self { base, db };
        if game.date().is_none() || game.next_match_id().is_none() {
            return Err(failed);
        }
        Ok(game)
    }

    pub fn date(&self) -> Option<u32> {
        u32_at(self.db + GAME_DATE).filter(|&date| {
            (2000..=3000).contains(&(date >> 13)) && (1..=366).contains(&((date >> 4) & 0x1ff))
        })
    }

    pub fn next_match_id(&self) -> Option<usize> {
        usize_at(self.db + MATCH_ID).filter(|id| (1..usize::MAX - 1000).contains(id))
    }

    /// The game's per-season international berth allocation (filled just before each regular season starts).
    pub fn seed_cache(&self) -> Option<Vec<SeedEntry>> {
        let vec = |address: usize, limit: usize| -> Option<(usize, usize)> {
            let cap = usize_at(address)?;
            let data = usize_at(address + 8)?;
            let len = usize_at(address + 16)?;
            let pointer_ok = len == 0 || (0x10000..1 << 48).contains(&data);
            (len <= cap && len <= limit && pointer_ok).then_some((data, len))
        };
        let (data, len) = vec(self.db + SEED_CACHE, 64)?;
        let mut entries = Vec::with_capacity(len);
        for i in 0..len {
            let entry = data + i * 0x58;
            let mut groups: [Vec<SeedSlot>; 3] = Default::default();
            for (group, slots) in groups.iter_mut().enumerate() {
                let (items, count) = vec(entry + group * 0x18, 16)?;
                for k in 0..count {
                    let region = usize_at(items + k * 24)?;
                    let berths = usize_at(items + k * 24 + 8)?;
                    if region >= 64 || berths > 16 {
                        return None;
                    }
                    slots.push(SeedSlot { region, slots: berths });
                }
            }
            let year = usize_at(entry + 0x48)?;
            let season = read::<1>(entry + 0x50)?[0];
            if !(2000..=3000).contains(&year) || season > 1 {
                return None;
            }
            entries.push(SeedEntry { year, season, groups });
        }
        Some(entries)
    }

    pub fn date_after(&self, date: u32, days: u32) -> Option<u32> {
        // Native chrono::NaiveDate plus Days. Zero is the None niche.
        let add: unsafe extern "C" fn(u32, u64) -> u32 = unsafe { mem::transmute(self.base + ADD_DAYS) };
        let date = unsafe { add(date, u64::from(days)) };
        (date != 0).then_some(date)
    }

    pub fn cup_deadline(&self, cup: u8) -> Option<u32> {
        let today = self.date()?;
        let head = usize_at(self.db + YEAR_LIST)?;
        let mut node = usize_at(head.checked_add(72)?)?;
        for _ in 0..256 {
            if node == head { return None; }
            if usize_at(node.checked_add(56)?)? == (today >> 13) as usize {
                let events = usize_at(node.checked_add(32)?)?;
                let count = usize_at(node.checked_add(40)?)?;
                if !(1..=4096).contains(&count) { return None; }
                let mut draw = false;
                let mut final_day = None;
                for i in 0..count {
                    let row = read::<10>(events.checked_add(32 * i)?)?;
                    let day = u32::from_le_bytes(row[..4].try_into().ok()?);
                    if row[8] == 10 && row[9] == cup && day >= today { draw = true; }
                    if !draw { continue; }
                    if row[8] == 9 { break; }
                    if row[8] == 8 { final_day = Some(day); }
                }
                let day = final_day?;
                if cup < 2 { return Some(day); }
                return (1..=366).contains(&((day >> 4) & 0x1ff).saturating_sub(3)).then_some(day - 48);
            }
            node = usize_at(node.checked_add(72)?)?;
        }
        None
    }

    pub fn prepare_cup_draw(&self) -> Result<(), String> {
        let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        if guard.is_none() { *guard = Some(CupHook::install(self.base)?); }
        Ok(())
    }

    pub fn protect_cup(&self, competition: usize) -> Result<(), String> {
        self.prepare_cup_draw()?;
        let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        let hook = guard.as_mut().expect("prepared cup draw hook");
        if hook.db != self.db {
            hook.db = self.db;
            hook.competitions.clear();
        }
        hook.competitions.insert(competition);
        Ok(())
    }

    pub fn template(&self, id: usize) -> Option<NewMatch> {
        let lookup: unsafe extern "C" fn(usize, usize) -> usize =
            unsafe { mem::transmute(self.base + MATCH_LOOKUP) };
        let value = unsafe { lookup(self.db + MATCH_TABLE, id) };
        let bytes: [u8; 0xa0] = read(usize_at(value)?)?;
        let word = |offset| usize::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
        if word(0) != 0 || word(0x68) != 0 || word(0x70) != 8
            || word(0x78) != 0 || word(0x80) != id || bytes[0x9c..0x9e] != [0, 0] || bytes[0x9f] != 0xff
        {
            return None;
        }
        Some(NewMatch(bytes))
    }

    pub fn insert(&self, mut record: NewMatch) -> usize {
        // Calls the engine path that assigns the id and advances its match counter.
        let insert: unsafe extern "C" fn(usize, *mut u8) -> usize =
            unsafe { mem::transmute(self.base + MATCH_INSERT) };
        unsafe { insert(self.db, record.0.as_mut_ptr()) }
    }
}

use std::collections::BTreeSet;
use std::sync::Mutex;

static CUP_HOOK: Mutex<Option<CupHook>> = Mutex::new(None);

struct CupHook {
    call: usize,
    thunk: usize,
    original: usize,
    db: usize,
    competitions: BTreeSet<usize>,
}

extern "system" fn cup_draw(db: usize, calendar: usize, competition: usize) -> i32 {
    let original = {
        let guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        let Some(hook) = guard.as_ref() else { return 0; };
        if hook.db == db && hook.competitions.contains(&competition) { return 0; }
        hook.original
    };
    let draw: unsafe extern "system" fn(usize, usize, usize) -> i32 = unsafe { mem::transmute(original) };
    unsafe { draw(db, calendar, competition) }
}

fn write_call(address: usize, data: [u8; 5]) -> bool {
    unsafe {
        let mut old = 0;
        if VirtualProtect(address, data.len(), 0x40, &mut old) == 0 { return false; }
        ptr::copy_nonoverlapping(data.as_ptr(), address as *mut u8, data.len());
        FlushInstructionCache(GetCurrentProcess(), address, data.len());
        VirtualProtect(address, data.len(), old, &mut old);
        true
    }
}

impl CupHook {
    fn install(base: usize) -> Result<Self, String> {
        let error = || crate::lang::l("국제대회 대진 생성 경로를 확인할 수 없습니다.", "Cannot verify the international draw code of this game build.").to_string();
        let call = base + CUP_DRAW_CALL;
        if read::<5>(call) != Some(STOCK_CUP_CALL) { return Err(error()); }
        let tail = (base + IMAGE_SIZE as usize).next_multiple_of(0x10000);
        let thunk = (0..0x4000).find_map(|i| {
            let target = tail + i * 0x10000;
            i32::try_from(target as i64 - (call + 5) as i64).ok()?;
            let allocated = unsafe { VirtualAlloc(target, 4096, 0x3000, 0x04) };
            (allocated != 0).then_some(allocated)
        }).ok_or_else(error)?;
        // This call-site thunk forwards the three Win64 argument registers unchanged.
        let mut stub = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0];
        stub[2..10].copy_from_slice(&(cup_draw as *const () as usize).to_le_bytes());
        let mut old = 0;
        let executable = unsafe {
            ptr::copy_nonoverlapping(stub.as_ptr(), thunk as *mut u8, stub.len());
            let executable = VirtualProtect(thunk, 4096, 0x20, &mut old) != 0;
            FlushInstructionCache(GetCurrentProcess(), thunk, stub.len());
            executable
        };
        let mut replacement = STOCK_CUP_CALL;
        replacement[1..].copy_from_slice(&((thunk as i64 - (call + 5) as i64) as i32).to_le_bytes());
        if !executable || !write_call(call, replacement) {
            unsafe { VirtualFree(thunk, 0, 0x8000); }
            return Err(error());
        }
        Ok(Self { call, thunk, original: base + CUP_DRAW, db: 0, competitions: BTreeSet::new() })
    }
}

pub fn reset_cups() {
    if let Some(hook) = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner()).as_mut() {
        hook.competitions.clear();
    }
}

pub fn unload_cups() {
    let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(hook) = guard.as_ref() {
        if write_call(hook.call, STOCK_CUP_CALL) {
            unsafe { VirtualFree(hook.thunk, 0, 0x8000); }
            *guard = None;
        }
    }
}
