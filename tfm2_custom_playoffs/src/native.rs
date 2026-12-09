use mod_api_stable::{ClientCtxV1, ServerCtxV1, StableClient, StableServerCtx, UiVtableV1};
use std::{ffi::c_void, mem, ptr};

/// ★v0.2.5(12-03) 게임 빌드별 주소. 한 소스로 0.7.4·0.8.0b 를 모두 빌드한다(실행 파일 TimeDateStamp·SizeOfImage 로 고름).
pub struct Layout {
    stamp: u32,
    size: u32,
    match_get: usize,
    match_set: usize,
    match_lookup: usize,
    match_insert: usize,
    /// MATCH_INSERT 진입부 `cmp byte [rcx+0x73?],2` 의 변위 하위 바이트(GameModeKind 오프셋)
    insert_mode: u8,
    add_days: usize,
    match_table: usize,
    match_id: usize,
    game_date: usize,
    year_list: usize,
    cup_draw_call: usize,
    cup_draw: usize,
    stock_cup_call: [u8; 5],
    ui_find: usize,
    dropdown_set: usize,
    ui_vtable: usize,
    ui_state_get: usize,
    // Database.international_seed_cache: Vec<InternationalSeedCacheEntry> {cap, ptr, len}.
    // Entry 0x58B = cm/ce/cw Vec<SeedSlotEntry>{cap, ptr, len} @0/0x18/0x30, year @0x48, season u8 @0x50.
    // SeedSlotEntry 24B = region_id @0, slots @8, rating i32 @0x10 (RE 2026-12-02 · 0.7.4).
    seed_cache: usize,
    // ★v0.2.5(12-03) 결승 칸 패치(RE 2026-12-03_0.8.0b_결승칸패치_순위훅_설계). 각각 5바이트 `mov reg,[ptr+len*8-8]`(= last()).
    /// 연도별 기록 서버 빌더의 리그 플레이오프 last() 읽기
    league_last: usize,
    /// 같은 빌더의 국제대회판 knockout last() 읽기
    cup_last: usize,
    /// 국제대회 참가팀 순위 기준 시즌 선택 클로저의 last() 읽기
    season_last: usize,
    /// ★0.8.0 지점 앞 4바이트(ptr 로드) + 5바이트 last() — 레지스터가 버전마다 다르다(0.8.0 은 클로저가 create 에 인라인)
    season_bytes: [u8; 9],
    /// 동굴 본문: 출력 = ptr[min(len-1,7)] (레지스터·scratch 가 버전마다 다름)
    season_body: &'static [u8],
    /// get_final_team_for_rank_with_matches game_core 판과 그 호출 지점(get_real_id)
    rank_core: usize,
    rank_core_calls: &'static [usize],
    /// 같은 함수의 game_view 판(팀 역사 화면 league_final_rank)과 호출 지점 (0 = 없음)
    rank_view: usize,
    rank_view_calls: &'static [usize],
    /// ★0.8.0 rank_view 가 6인자 순위 함수가 아니라 league_final_rank 의 find 클로저(rcx=env · rdx=rank → al=찾음 · rdx=rank)
    rank_view_closure: bool,
    // ★v0.2.5(12-03 · 인게임 뒤 추가) 「팀 수상 기록」 패널(클라이언트)의 last() 읽기 — RE 2026-12-03_0.8.0b_수상기록패널_준우승0회.
    // 지점 = 5바이트 `mov <출력>,[rcx+rax*8-8]` (rax=len, rcx=ptr, 둘 다 뒤에서 dead). 대조 = 앞 7바이트(ptr 로드) + 그 5바이트.
    /// 리그 우승·준우승 횟수 → 결승 칸 min(len-1,7)
    panel_league: usize,
    panel_league_bytes: [u8; 12],
    /// 국제대회 우승·준우승 횟수 → 결승 칸 min(len,14)-1
    panel_cup: usize,
    panel_cup_bytes: [u8; 12],
    // ★v0.2.6(12-03) 순위 화면 — RE 2026-12-03_0.8.0b_순위화면_빈화면.
    /// rank_ui create 의 리그 플레이오프 len 로드 → min(len,8) (8칸 넘으면 노드 못 찾아 화면이 통째로 사라짐).
    /// 지점 = 덮어쓸 명령 바이트(≥5B · rip 상대 없음 — 동굴에서 그대로 다시 실행) · 앞 3바이트 = 지문.
    /// 0.7.4·0.8.0b = `mov reg,[rsi-0xb0]`(7B) · ★0.8.0 = `mov rsi,rax; mov rbx,[rax+0x28]`(3+4B)
    rank_len: usize,
    rank_len_pre: [u8; 3],
    rank_len_bytes: &'static [u8],
    /// 동굴 본문 = rank_len_bytes + `cmp reg,8; jbe; mov reg32,8`(레지스터가 버전마다 다름)
    rank_body: &'static [u8],
    /// rank_ui create 와 그 호출 지점(선택 항목 = 7번째 인자 · 0 = 모름 → 대진표 덮어 그리기 끔)
    rank_create: usize,
    rank_create_call: usize,
    // ★v0.2.16(12-09) 적용 직후 클라이언트 경기 사본(일정 달력이 그리는 것)을 서버 값으로 덮는다 — RE 2026-12-09_0.8.0-일정-한단계지연 §네이티브.
    /// 클라 DataVtableV1.record_get_json (state → [+0x68] → (tag 7) +8 = 클라 데이터 핸들)
    client_data_get: usize,
    /// 그 함수의 MatchNormal(kind 5) 조회 (핸들 [+0x30] = Rc<RefCell<ClientData>> · 키 (1, id) · 버킷 0xb0) — 0 = 모름(기능 끔 → 껐다 켜기 안내)
    client_match_find: usize,
    /// RcBox 안 경기 맵 RawTable 자리 (ctrl · bucket_mask · growth_left · items)
    client_match_map: usize,
}

static LAYOUTS: [Layout; 2] = [
    // 0.8.0 정식 (TimeDateStamp 0x6b18e30d) — ★12-09 0.8.0b 표를 이것으로 교체(0.8.0b 지원 종료 · 매니페스트 "다음 패치는 0.8.0b 항목만 재핀")
    Layout {
        stamp: 0x6b18e30d, size: 0x6329000,
        match_get: 0x3c3a3e0, match_set: 0x3c3afa0, match_lookup: 0xa81870, match_insert: 0x150c7e0,
        insert_mode: 0x3b, // GameModeKind 0x73b (0.8.0b 와 같음)
        add_days: 0x54f20,
        match_table: 0x19488, // MATCH_INSERT `lea rax,[rsi+0x19488]` (0.8.0b +0x58)
        match_id: 0x194b8,    // MATCH_INSERT `inc qword [rsi+0x194b8]`
        game_date: 0x19b40,   // 0x18786c0 `mov r15d,[r12+0x19b40]` (+0x88)
        year_list: 0x19588,   // 0x18786c0 `mov rax,[r12+0x19588]; mov r8,[rax+0x48]`
        cup_draw_call: 0x1441cb1, cup_draw: 0x1b94450, stock_cup_call: [0xe8, 0x9a, 0x27, 0x75, 0x00],
        ui_find: 0x1c9ac0, dropdown_set: 0x21e8a0, ui_vtable: 0x4b4f380, ui_state_get: 0x3c0de80,
        seed_cache: 0x16ea8, // 직렬화 0x1529f30 `[rdi+0x16eb0]` · imul 0x58 (항목 크기 그대로)
        league_last: 0x30eee6c, // in 0x30eece0
        cup_last: 0x30f04bc,    // in 0x30f0330
        // ★0.8.0 시즌 선택 클로저가 TournamentCompetition::create 0x1b9cde0 에 인라인 — mov r10,[r10+0x20]; mov r14,[r10+rdi*8-8]
        season_last: 0x1b9d733,
        season_bytes: [0x4d, 0x8b, 0x52, 0x20, 0x4d, 0x8b, 0x74, 0xfa, 0xf8],
        // rdi=len r10=ptr → r14 = ptr[min(len-1,7)] (rdi 를 scratch 로 — 0x1b9d75d xor edi,edi 전까지 안 읽힘)
        season_body: &[0x48, 0xff, 0xcf, 0x48, 0x83, 0xff, 0x07, 0x76, 0x05, 0xbf, 0x07, 0, 0, 0, 0x4d, 0x8b, 0x34, 0xfa],
        rank_core: 0x1b5e630, rank_core_calls: &[0x15cf9f0],
        // ★0.8.0 game_view 는 6인자 순위 함수 대신 league_final_rank 0x267a320 의 find 클로저를 부른다
        rank_view: 0x2653d20, rank_view_calls: &[0x267a6bb, 0x267a6dc], rank_view_closure: true,
        panel_league: 0x2c4621a, // in 0x2c45d70 — mov rbx,[rcx+rax*8-8]
        panel_league_bytes: [0x48, 0x8b, 0x8f, 0x48, 0xff, 0xff, 0xff, 0x48, 0x8b, 0x5c, 0xc1, 0xf8],
        panel_cup: 0x2c46e57, // mov rdi,[rcx+rax*8-8]
        panel_cup_bytes: [0x49, 0x8b, 0x8f, 0x68, 0xff, 0xff, 0xff, 0x48, 0x8b, 0x7c, 0xc1, 0xf8],
        // ★0.8.0 in rank_ui create 0x2c23db0 — LC 조회(call 0x28916b0; test; je) 뒤 mov rsi,rax; mov rbx,[rax+0x28]
        rank_len: 0x2c26828,
        rank_len_pre: [0xf4, 0xff, 0xff], // je rel32 꼬리
        rank_len_bytes: &[0x48, 0x89, 0xc6, 0x48, 0x8b, 0x58, 0x28],
        // 원래 명령 + cmp rbx,8 · jbe +5 · mov ebx,8
        rank_body: &[0x48, 0x89, 0xc6, 0x48, 0x8b, 0x58, 0x28, 0x48, 0x83, 0xfb, 0x08, 0x76, 0x05, 0xbb, 0x08, 0, 0, 0],
        rank_create: 0x2c23db0, rank_create_call: 0xba3bf3, // 디스패처 0xba29a0 안
        // 클라 record_get_json(vtable 0x4b4f530 +64) · kind 5 → 0x3c104f4 `call 0x3693f60` · 직렬화 0x3c32100 = 서버 Match 와 같은 함수(같은 타입 0xa0)
        client_data_get: 0x3c10200, client_match_find: 0x3693f60, client_match_map: 0xf8b0,
    },
    // 0.7.4 — 동결 표(MIG 스캔 제외)
    include!("layout_074.rs"),
];

/// 지금 실행 파일에 맞는 주소 표. 모르는 빌드면 None(모드 기능을 켜지 않는다).
fn layout(base: usize) -> Option<&'static Layout> {
    let header = u32_at(base + 0x3c)? as usize;
    if header >= 0x1000 {
        return None;
    }
    let stamp = u32_at(base + header + 8)?;
    let size = u32_at(base + header + 80)?;
    LAYOUTS.iter().find(|l| l.stamp == stamp && l.size == size)
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> usize;
    fn ReadProcessMemory(
        process: usize, address: usize, output: *mut c_void, bytes: usize, read: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        process: usize, address: usize, input: *const c_void, bytes: usize, written: *mut usize,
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
    l: &'static Layout,
    root: usize,
}

impl Dropdowns {
    pub fn open(client: &StableClient<'_>) -> Option<Self> {
        let base = unsafe { GetModuleHandleW(ptr::null()) };
        let l = layout(base)?;
        if read::<16>(base + l.ui_find) != Some([0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x53,0x48,0x83,0xec,0x20,0x48])
            || read::<16>(base + l.dropdown_set) != Some([0x55,0x41,0x57,0x41,0x56,0x56,0x57,0x53,0x48,0x83,0xec,0x58,0x48,0x8d,0x6c,0x24])
            || mem::size_of::<StableClient<'_>>() != mem::size_of::<usize>()
        {
            return None;
        }
        let raw = usize_at(client as *const StableClient<'_> as usize)?;
        let ui = usize_at(raw + mem::offset_of!(ClientCtxV1, ui))?;
        if ui != base + l.ui_vtable
            || usize_at(ui + mem::offset_of!(UiVtableV1, state_get_json)) != Some(base + l.ui_state_get)
        {
            return None;
        }
        let state = usize_at(raw + mem::offset_of!(ClientCtxV1, state))?;
        let root = usize_at(state + 0x70)?;
        (root != 0).then_some(Self { base, l, root })
    }

    pub fn set(&self, client: &StableClient<'_>, path: &str, labels: &[String], selected: usize) -> bool {
        if client.ui_runner_name(path).as_deref() != Some("dropdown") || labels.is_empty() {
            return false;
        }
        let segments: Vec<_> = path.split('.').map(|p| [p.as_ptr() as usize, p.len()]).collect();
        let find: unsafe extern "system" fn(usize, *const [usize; 2], usize) -> usize =
            unsafe { mem::transmute(self.base + self.l.ui_find) };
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
                mem::transmute(self.base + self.l.dropdown_set);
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
    l: &'static Layout,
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
        let l = layout(base).ok_or_else(|| failed.clone())?;
        if read::<24>(base + l.match_insert)
                != Some([0x56,0x57,0x53,0x48,0x81,0xec,0x60,0x01,0,0,0x48,0x89,0xce,0x80,0xb9,l.insert_mode,0x07,0,0,0x02,0x75,0x1e,0x80,0xba])
            || read::<16>(base + l.add_days)
                != Some([0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x28,0x41,0x89,0xca,0x41,0xc1,0xea,0x04,0x41])
            || read::<16>(base + l.match_lookup)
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
        if usize_at(vtable + get) != Some(base + l.match_get)
            || usize_at(vtable + set) != Some(base + l.match_set)
        {
            return Err(failed);
        }
        let state = usize_at(raw + mem::offset_of!(ServerCtxV1, state)).ok_or_else(|| failed.clone())?;
        let db = usize_at(state + 0x10).ok_or_else(|| failed.clone())?;
        let game = Self { base, l, db };
        if game.date().is_none() || game.next_match_id().is_none() {
            return Err(failed);
        }
        Ok(game)
    }

    pub fn date(&self) -> Option<u32> {
        u32_at(self.db + self.l.game_date).filter(|&date| {
            (2000..=3000).contains(&(date >> 13)) && (1..=366).contains(&((date >> 4) & 0x1ff))
        })
    }

    pub fn next_match_id(&self) -> Option<usize> {
        usize_at(self.db + self.l.match_id).filter(|id| (1..usize::MAX - 1000).contains(id))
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
        let (data, len) = vec(self.db + self.l.seed_cache, 64)?;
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
        let add: unsafe extern "C" fn(u32, u64) -> u32 = unsafe { mem::transmute(self.base + self.l.add_days) };
        let date = unsafe { add(date, u64::from(days)) };
        (date != 0).then_some(date)
    }

    pub fn cup_deadline(&self, cup: u8) -> Option<u32> {
        let today = self.date()?;
        let head = usize_at(self.db + self.l.year_list)?;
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
        if guard.is_none() { *guard = Some(CupHook::install(self.base, self.l)?); }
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
            unsafe { mem::transmute(self.base + self.l.match_lookup) };
        let value = unsafe { lookup(self.db + self.l.match_table, id) };
        let bytes: [u8; 0xa0] = read(usize_at(value)?)?;
        let word = |offset| usize::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
        if word(0) != 0 || word(0x68) != 0 || word(0x70) != 8
            || word(0x78) != 0 || word(0x80) != id || bytes[0x9c..0x9e] != [0, 0] || bytes[0x9f] != 0xff
        {
            return None;
        }
        Some(NewMatch(bytes))
    }

    /// ★v0.2.16 서버 경기 레코드 원본(0xa0) — 적용 직후 클라이언트 사본을 덮을 재료(서버 스레드에서만 부른다).
    pub fn raw_match(&self, id: usize) -> Option<[u8; 0xa0]> {
        let lookup: unsafe extern "C" fn(usize, usize) -> usize =
            unsafe { mem::transmute(self.base + self.l.match_lookup) };
        let value = unsafe { lookup(self.db + self.l.match_table, id) };
        let bytes: [u8; 0xa0] = read(usize_at(value)?)?;
        (usize::from_le_bytes(bytes[0x80..0x88].try_into().unwrap()) == id).then_some(bytes)
    }

    pub fn insert(&self, mut record: NewMatch) -> usize {
        // Calls the engine path that assigns the id and advances its match counter.
        let insert: unsafe extern "C" fn(usize, *mut u8) -> usize =
            unsafe { mem::transmute(self.base + self.l.match_insert) };
        unsafe { insert(self.db, record.0.as_mut_ptr()) }
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

static CUP_HOOK: Mutex<Option<CupHook>> = Mutex::new(None);

struct CupHook {
    call: usize,
    stock: [u8; 5],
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

/// ★v0.2.16(12-09) 클라이언트 경기 사본 갱신 결과
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClientFix {
    /// 서버가 쓴 경기 수
    pub wanted: usize,
    /// 클라 맵에서 찾아 덮은 수
    pub written: usize,
    /// 찾았지만 모양이 달라(끝난 경기 · 다른 id · 템플릿 표지 다름) 안 건드린 수
    pub skipped: usize,
    /// 클라 맵에 없음(새 경기 · 아직 안 받은 달) — 넣기는 안 한다(재배치 위험)
    pub missing: usize,
}

impl ClientFix {
    /// 전부 덮었으면 달력이 바로 최신 규칙 — 아니면 「껐다 켜기」 안내로 떨어진다
    pub fn complete(&self) -> bool {
        self.wanted > 0 && self.written == self.wanted
    }
}

fn write_bytes(address: usize, data: &[u8]) -> bool {
    let mut bytes = 0;
    let result = unsafe {
        WriteProcessMemory(GetCurrentProcess(), address, data.as_ptr().cast(), data.len(), &mut bytes)
    };
    result != 0 && bytes == data.len()
}

fn heap_ptr(address: usize) -> bool {
    (0x10000..1usize << 48).contains(&address)
}

/// ★v0.2.16(12-09) 적용 직후 클라이언트 경기 맵(일정 달력이 그리는 사본)의 **기존 항목만** 서버 값으로 덮는다.
/// - 경로: ClientCtxV1.state → [+0x68](tag u32 7) → +8 = 데이터 핸들 → [+0x30] = Rc<RefCell<ClientData>> RcBox
///   (클라 record_get_json `mov r14,[rcx+0x68]; cmp dword [r14],7; add r14,8` → kind 5 조회 `mov rdi,[rcx+0x30]; mov rax,[rdi+0x10]`).
/// - 맵: RcBox+map = hashbrown RawTable(ctrl · mask · growth_left · items) · 버킷 0xb0 = 키 {u32 변형 · u64 id} + 레코드 0xa0 (+0x10).
///   변형 1 = 일반 경기(클라 UI 조회가 모두 `cmp dword [..-0xb0],1`). 레코드 = 서버 Match 와 같은 타입(직렬화 함수 0x3c32100 공유).
/// - 덮는 바이트 = 모드가 서버에 새 경기를 만들 때 쓰는 자리 그대로(NewMatch::set_fixture): team1·team2 TeamSource 3워드 @0x28/@0x48,
///   need_win @0x88, date u32 @0x90, seconds u32 @0x94, +0x98..0x9c. 힙을 가리키는 리플레이 Vec(+0x68..) 등은 건드리지 않는다.
/// - 넣기·빼기 없음(버킷 재배치·해시 불일치 위험). 클라 스레드(post_update)에서만 부른다 — ClientData 는 Rc<RefCell>(비원자 참조 수)이라
///   그 스레드만 만진다. RefCell 빌림 수(RcBox+0x10)가 0 이 아니면 아무것도 안 쓴다.
pub fn refresh_client_matches(client: &StableClient<'_>, server: &[(usize, [u8; 0xa0])]) -> Result<ClientFix, &'static str> {
    if server.is_empty() {
        return Ok(ClientFix::default());
    }
    let base = unsafe { GetModuleHandleW(ptr::null()) };
    let l = layout(base).ok_or("layout")?;
    if l.client_match_find == 0 || l.client_data_get == 0 || mem::size_of::<StableClient<'_>>() != mem::size_of::<usize>() {
        return Err("unsupported build");
    }
    let m = l.client_match_map.to_le_bytes();
    let k = (l.client_match_map + 8).to_le_bytes();
    let n = (l.client_match_map + 0x18).to_le_bytes();
    let get = base + l.client_data_get;
    let find = base + l.client_match_find;
    if read::<21>(get + 0x27) != Some([0x4c,0x8b,0x71,0x68,0x4d,0x85,0xf6,0x74,0x13,0x41,0x83,0x3e,0x07,0x40,0x0f,0x95,0xc6,0x49,0x83,0xc6,0x08])
        || read::<8>(find + 0x14) != Some([0x48,0x8b,0x79,0x30,0x48,0x8b,0x47,0x10])
        || read::<8>(find + 0x4a) != Some([0x48,0x83,0xbf,n[0],n[1],n[2],n[3],0x00])
        || read::<14>(find + 0x77) != Some([0x48,0x8b,0x87,m[0],m[1],m[2],m[3],0x48,0x8b,0x97,k[0],k[1],k[2],k[3]])
        || read::<16>(find + 0xc7) != Some([0x4d,0x69,0xd2,0xb0,0,0,0,0x42,0x83,0xbc,0x10,0x50,0xff,0xff,0xff,0x01])
        || read::<8>(find + 0xd9) != Some([0x4a,0x3b,0xb4,0x10,0x58,0xff,0xff,0xff])
    {
        return Err("guard bytes");
    }
    let raw = usize_at(client as *const StableClient<'_> as usize).filter(|&p| heap_ptr(p)).ok_or("ctx")?;
    if usize_at(raw) != Some(mem::size_of::<ClientCtxV1>()) {
        return Err("ctx size");
    }
    let data = usize_at(raw + mem::offset_of!(ClientCtxV1, data)).filter(|&p| p >= base).ok_or("data vtable")?;
    if usize_at(data + 64) != Some(get) {
        // DataVtableV1.record_get_json (contract abi_v1 offset 64)
        return Err("data vtable");
    }
    let state = usize_at(raw + mem::offset_of!(ClientCtxV1, state)).filter(|&p| heap_ptr(p)).ok_or("state")?;
    let tagged = usize_at(state + 0x68).filter(|&p| heap_ptr(p)).ok_or("handle")?;
    if u32_at(tagged) != Some(7) {
        return Err("handle tag");
    }
    let rc = usize_at(tagged + 8 + 0x30).filter(|&p| heap_ptr(p)).ok_or("rc")?;
    if usize_at(rc + 0x10) != Some(0) {
        return Err("borrowed");
    }
    patch_match_table(rc + l.client_match_map, server)
}

/// hashbrown RawTable<( {u32 변형, u64 id}, 레코드 0xa0 )> 의 기존 항목 덮기(넣기·빼기 없음) — refresh_client_matches 본체
fn patch_match_table(map: usize, server: &[(usize, [u8; 0xa0])]) -> Result<ClientFix, &'static str> {
    let mut fix = ClientFix { wanted: server.len(), ..ClientFix::default() };
    let (Some(ctrl), Some(mask), Some(items)) = (usize_at(map), usize_at(map + 8), usize_at(map + 0x18)) else { return Err("map") };
    let buckets = mask.wrapping_add(1);
    if !heap_ptr(ctrl) || !buckets.is_power_of_two() || buckets > 1 << 20 || items > buckets {
        return Err("map shape");
    }
    let mut control = vec![0u8; buckets];
    {
        let mut bytes = 0;
        let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), ctrl, control.as_mut_ptr().cast(), buckets, &mut bytes) };
        if ok == 0 || bytes != buckets {
            return Err("ctrl");
        }
    }
    if control.iter().filter(|&&c| c & 0x80 == 0).count() != items {
        return Err("item count");
    }
    let wanted: BTreeMap<usize, &[u8; 0xa0]> = server.iter().map(|(id, bytes)| (*id, bytes)).collect();
    fix.wanted = wanted.len();
    let mut seen = BTreeSet::new();
    for (i, &c) in control.iter().enumerate() {
        if c & 0x80 != 0 {
            continue;
        }
        let bucket = ctrl.wrapping_sub((i + 1) * 0xb0);
        let Some(key) = read::<16>(bucket) else { continue };
        let id = usize::from_le_bytes(key[8..16].try_into().unwrap());
        if u32::from_le_bytes(key[0..4].try_into().unwrap()) != 1 {
            continue;
        }
        let Some(src) = wanted.get(&id) else { continue };
        if !seen.insert(id) {
            continue;
        }
        let record = bucket + 0x10;
        let Some(old) = read::<0xa0>(record) else { fix.skipped += 1; continue };
        let word = |b: &[u8; 0xa0], o: usize| usize::from_le_bytes(b[o..o + 8].try_into().unwrap());
        if word(&old, 0x80) != id || old[0x9f] != 0xff || old[0x9c..0x9e] != [0, 0]
            || word(&old, 0) != 0 || word(src, 0) != 0 || src[0x9f] != 0xff || src[0x9c..0x9e] != [0, 0]
        {
            fix.skipped += 1;
            continue;
        }
        if write_bytes(record + 0x28, &src[0x28..0x40]) && write_bytes(record + 0x48, &src[0x48..0x60])
            && write_bytes(record + 0x88, &src[0x88..0x9c])
        {
            fix.written += 1;
        } else {
            fix.skipped += 1;
        }
    }
    fix.missing = fix.wanted - seen.len();
    Ok(fix)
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
    fn install(base: usize, l: &'static Layout) -> Result<Self, String> {
        let error = || crate::lang::l("국제대회 대진 생성 경로를 확인할 수 없습니다.", "Cannot verify the international draw code of this game build.").to_string();
        let call = base + l.cup_draw_call;
        if read::<5>(call) != Some(l.stock_cup_call) { return Err(error()); }
        let tail = (base + l.size as usize).next_multiple_of(0x10000);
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
        let mut replacement = l.stock_cup_call;
        replacement[1..].copy_from_slice(&((thunk as i64 - (call + 5) as i64) as i32).to_le_bytes());
        if !executable || !write_call(call, replacement) {
            unsafe { VirtualFree(thunk, 0, 0x8000); }
            return Err(error());
        }
        Ok(Self { call, stock: l.stock_cup_call, thunk, original: base + l.cup_draw, db: 0, competitions: BTreeSet::new() })
    }
}

/// ★v0.2.5(12-03) 모드가 바꾼 리그 시즌의 「모양」. 결과는 담지 않는다 — 순위 훅이 그 순간의 경기 결과(게임이
/// 순위 함수에 넘기는 플레이오프 경기 포인터)로 즉석 계산한다. 그래서 결승이 끝난 바로 그 틱에 게임이 보상을
/// 계산해도 순위가 비지 않는다(ranked_teams 는 r≥3 이 None 이면 멈춘다 — RE 2026-12-03 수상기록패널).
pub struct Ranking {
    /// 게임 playoffs 순서 그대로 각 경기의 진행 순서(늦은 라운드일수록 큼). 길이 = playoffs 경기 수.
    pub orders: Vec<usize>,
    /// 플레이오프 참가 팀 수 = 정규시즌 1..=entrants위
    pub entrants: usize,
    /// 정규시즌 순서(모드 근사 — 승·세트 득실·팀 id). 같은 라운드 탈락 팀끼리의 순서와 (entrants, 6]위에 쓴다.
    pub regular: Vec<usize>,
}

static RANKINGS: Mutex<BTreeMap<usize, Ranking>> = Mutex::new(BTreeMap::new());

pub fn publish_rankings(fresh: BTreeMap<usize, Ranking>) {
    RANKINGS.lock().unwrap_or_else(|error| error.into_inner()).extend(fresh);
}

pub fn reset_rankings() {
    RANKINGS.lock().unwrap_or_else(|error| error.into_inner()).clear();
}

/// 최종 순위(1위부터). results = (경기 진행 순서, 승자, 패자). 늦은 라운드에서 마지막 경기를 한 팀이 위 →
/// 같은 라운드면 그 경기를 이긴 팀이 위 → 그래도 같으면 정규시즌 순위가 높은 팀이 위.
pub(crate) fn place(results: &[(usize, usize, usize)], regular: &[usize]) -> Vec<usize> {
    let mut last: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
    for &(order, winner, loser) in results {
        for (team, won) in [(winner, true), (loser, false)] {
            let entry = last.entry(team).or_insert((order, won));
            if order >= entry.0 {
                *entry = (order, won);
            }
        }
    }
    let seed = |team: usize| regular.iter().position(|&t| t == team).unwrap_or(usize::MAX);
    let mut teams: Vec<_> = last.into_iter().collect();
    teams.sort_by_key(|&(team, (order, won))| (std::cmp::Reverse(order), std::cmp::Reverse(won), seed(team), team));
    teams.into_iter().map(|(team, _)| team).collect()
}

/// 리그 시즌 `competition` 의 `rank`위 팀. None = 게임 원래 함수에 맡긴다, Some(None) = 아직 안 정해짐.
/// `playoffs` = 게임이 넘긴 플레이오프 MatchInfo 포인터(playoffs 순서) — state u32 @0(2=끝남), winner @8, loser @0x10.
fn ranked_team(competition: usize, playoff_len: usize, rank: usize, playoffs: &[usize]) -> Option<Option<usize>> {
    // 게임 스레드에서 불린다 — 서버 틱이 표를 갈아 끼우는 중이면 원래 함수로 넘긴다.
    let table = RANKINGS.try_lock().ok()?;
    let ranking = table.get(&competition)?;
    if rank == 0 || playoff_len != ranking.orders.len() || playoffs.len() != ranking.orders.len() {
        return None;
    }
    if rank <= ranking.entrants {
        let mut results = Vec::with_capacity(playoffs.len());
        for (&m, &order) in playoffs.iter().zip(&ranking.orders) {
            if u32_at(m)? != 2 {
                return Some(None);
            }
            results.push((order, usize_at(m.wrapping_add(8))?, usize_at(m.wrapping_add(0x10))?));
        }
        return Some(place(&results, &ranking.regular).get(rank - 1).copied());
    }
    // 원래 함수는 7위 이하를 정규시즌 표로 답한다 — 그 범위는 게임 값(동률 처리 포함)을 그대로 쓴다.
    if rank > 6 {
        return None;
    }
    Some(ranking.regular.get(rank - 1).copied())
}
pub fn reset_cups() {
    if let Some(hook) = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner()).as_mut() {
        hook.competitions.clear();
    }
}

pub fn unload_cups() {
    let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(hook) = guard.as_ref() {
        if write_call(hook.call, hook.stock) {
            unsafe { VirtualFree(hook.thunk, 0, 0x8000); }
            *guard = None;
        }
    }
}

// ───────────── ★v0.2.5(12-03) 결승 칸·최종 순위 패치 ─────────────
// 게임이 플레이오프 「결승」을 세 가지로 읽는다(RE 2026-12-03): last() / min(len-1,7) / 순위 함수의 고정 칸.
// 모드는 결승을 [7](국제대회 [13])에 두므로 last() 5곳(연도별 기록 리그·국제, 국제대회 순위 기준 시즌, 팀 수상 기록 패널 리그·국제)을
// 결승 칸으로 돌리고, 순위 함수는 모드가 바꾼 시즌에 한해 그 순간의 경기 결과로 즉석 계산해 답한다.
// 원래 대진(리그 ≤8 · 국제대회 ≤14 경기)에서는 패치 전과 결과가 같다.

/// 모듈에서 rel32 로 닿는 곳에 실행 페이지 하나를 잡는다.
fn alloc_near(base: usize, l: &Layout) -> Option<usize> {
    let tail = (base + l.size as usize).next_multiple_of(0x10000);
    (0..0x4000).find_map(|i| {
        let target = tail + i * 0x10000;
        i32::try_from(target as i64 - base as i64).ok()?;
        let allocated = unsafe { VirtualAlloc(target, 4096, 0x3000, 0x04) };
        (allocated != 0).then_some(allocated)
    })
}

fn rel32(from_end: usize, to: usize) -> Option<[u8; 4]> {
    i32::try_from(to as i64 - from_end as i64).ok().map(i32::to_le_bytes)
}

/// 순위 썽크가 부르는 판정. 0 = 원래 함수, 1 = None, 2 = Some(*out).
/// po_begin..po_end = 게임이 순위 함수에 넘긴 플레이오프 `&[&MatchInfo]`(5·6번째 인자).
extern "C" fn decide_rank(lc: usize, rank: usize, out: *mut usize, po_begin: usize, po_end: usize) -> u32 {
    std::panic::catch_unwind(|| {
        // LeagueCompetition: playoffs len +0x28, id +0xc8 (0.7.4·0.8.0b · 서버·클라이언트 같음)
        let (Some(id), Some(len)) = (usize_at(lc.wrapping_add(0xc8)), usize_at(lc.wrapping_add(0x28))) else { return 0 };
        if po_end < po_begin || (po_end - po_begin) % 8 != 0 || (po_end - po_begin) / 8 > 64 {
            return 0;
        }
        let Some(playoffs) = (0..(po_end - po_begin) / 8).map(|i| usize_at(po_begin + i * 8)).collect::<Option<Vec<_>>>() else { return 0 };
        match ranked_team(id, len, rank, &playoffs) {
            None => 0,
            Some(team) => {
                unsafe { out.write(team.unwrap_or(0)); }
                if team.is_some() { 2 } else { 1 }
            }
        }
    }).unwrap_or(0)
}

/// call 지점용 썽크: 인자(rcx·rdx·r8·r9·스택 2개)를 보존한 채 decide_rank(lc, rank, out, po_begin, po_end) 를 묻고,
/// 답이 있으면 rax=태그 0/1 · rdx=팀(Rust ScalarPair 반환)으로 돌아가고, 없으면 원래 함수로 그대로 점프한다.
/// 진입 때 스택: [rsp]=복귀 · [rsp+0x28]=po_begin · [rsp+0x30]=po_end → push 4 + sub 0x38 뒤 [rsp+0x80]/[rsp+0x88].
fn rank_thunk(original: usize) -> Vec<u8> {
    let mut code = vec![
        0x51, 0x52, 0x41, 0x50, 0x41, 0x51,             // push rcx/rdx/r8/r9
        0x48, 0x83, 0xec, 0x38,                         // sub rsp,0x38 (그림자 0x20 · 5번째 인자 · out · 16B 정렬)
        0x4c, 0x8b, 0x8c, 0x24, 0x80, 0x00, 0x00, 0x00, // mov r9,[rsp+0x80]   po_begin
        0x48, 0x8b, 0x84, 0x24, 0x88, 0x00, 0x00, 0x00, // mov rax,[rsp+0x88]  po_end
        0x48, 0x89, 0x44, 0x24, 0x20,                   // mov [rsp+0x20],rax  (5번째 인자)
        0x4c, 0x8d, 0x44, 0x24, 0x28,                   // lea r8,[rsp+0x28]   out
        0x48, 0xb8,                                     // mov rax, decide_rank
    ];
    code.extend_from_slice(&(decide_rank as *const () as usize).to_le_bytes());
    code.extend_from_slice(&[
        0xff, 0xd0,                         // call rax
        0x85, 0xc0,                         // test eax,eax
        0x74, 0x0c,                         // je original
        0x48, 0x8b, 0x54, 0x24, 0x28,       // mov rdx,[rsp+0x28]
        0x48, 0x83, 0xc4, 0x58,             // add rsp,0x58
        0xff, 0xc8,                         // dec eax (1→0 None · 2→1 Some)
        0xc3,                               // ret
        0x48, 0x83, 0xc4, 0x38,             // original: add rsp,0x38
        0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, // pop r9/r8/rdx/rcx
        0x48, 0xb8,                         // mov rax, original
    ]);
    code.extend_from_slice(&original.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xe0]); // jmp rax
    code
}
/// ★0.8.0 팀 역사 화면 league_final_rank 의 find 클로저(game_view 0x2653d20) 판정. 0 = 원래 클로저, 1 = 아님(al=0), 2 = 찾음(al=1).
/// env(정적 확인 0.8.0 · 0x267a682~0x267a692): [0]=&LeagueCompetition · [1]=&Vec 정규시즌 · [2]=&Vec<&MatchInfo> 플레이오프{cap,ptr,len} · [3]=&찾는 팀 id.
/// 클로저 본문은 rank 번째 팀을 6인자 순위 함수와 같은 고정 칸 규칙으로 계산해 [3]과 비교한다(0x2653f89~0x2654186).
extern "C" fn decide_view(env: usize, rank: usize) -> u32 {
    std::panic::catch_unwind(|| {
        let (Some(lc), Some(list), Some(target)) = (usize_at(env), usize_at(env.wrapping_add(0x10)), usize_at(env.wrapping_add(0x18))) else { return 0 };
        let (Some(id), Some(len)) = (usize_at(lc.wrapping_add(0xc8)), usize_at(lc.wrapping_add(0x28))) else { return 0 };
        let (Some(ptr), Some(count), Some(target)) = (usize_at(list.wrapping_add(8)), usize_at(list.wrapping_add(0x10)), usize_at(target)) else { return 0 };
        if count > 64 {
            return 0;
        }
        let Some(playoffs) = (0..count).map(|i| usize_at(ptr.wrapping_add(i * 8))).collect::<Option<Vec<_>>>() else { return 0 };
        match ranked_team(id, len, rank, &playoffs) {
            None => 0,
            Some(team) => if team == Some(target) { 2 } else { 1 },
        }
    }).unwrap_or(0)
}

/// find 클로저 호출 지점용 썽크: rcx·rdx 를 보존한 채 decide_view(env, rank) 를 묻고, 답이 있으면 al=찾음 · rdx=rank 로 돌아가고
/// 없으면 원래 클로저로 점프한다. 진입 rsp ≡ 8 (mod 16) → push 4 + sub 0x28 = 정렬.
fn view_thunk(original: usize) -> Vec<u8> {
    let mut code = vec![
        0x51, 0x52, 0x41, 0x50, 0x41, 0x51, // push rcx/rdx/r8/r9
        0x48, 0x83, 0xec, 0x28,             // sub rsp,0x28 (그림자 · 16B 정렬)
        0x48, 0xb8,                         // mov rax, decide_view   (rcx=env · rdx=rank 그대로)
    ];
    code.extend_from_slice(&(decide_view as *const () as usize).to_le_bytes());
    code.extend_from_slice(&[
        0xff, 0xd0,                         // call rax
        0x85, 0xc0,                         // test eax,eax
        0x74, 0x0c,                         // je original
        0x48, 0x8b, 0x54, 0x24, 0x38,       // mov rdx,[rsp+0x38]  (넣어 둔 rank)
        0x48, 0x83, 0xc4, 0x48,             // add rsp,0x48
        0xff, 0xc8,                         // dec eax (1→0 · 2→1)
        0xc3,                               // ret
        0x48, 0x83, 0xc4, 0x28,             // original: add rsp,0x28
        0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, // pop r9/r8/rdx/rcx
        0x48, 0xb8,                         // mov rax, original
    ]);
    code.extend_from_slice(&original.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xe0]); // jmp rax
    code
}

/// ★v0.2.6 순위 화면이 마지막으로 만들어진 선택 항목(rank_ui create 7번째 인자 16B: tag u8 @0 · id u64 @8).
/// RANK_SELECTION_TAG = tag+1 (0 = 아직 없음). 리그 플레이오프 = tag 1 · id = LC id.
static RANK_SELECTION_TAG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static RANK_SELECTION_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 순위 화면의 현재 선택(tag, id). 썽크가 설치되지 않았으면(0.7.4 등) None.
pub fn rank_selection() -> Option<(u8, usize)> {
    use std::sync::atomic::Ordering::Relaxed;
    let tag = RANK_SELECTION_TAG.load(Relaxed);
    (tag != 0).then(|| ((tag - 1) as u8, RANK_SELECTION_ID.load(Relaxed) as usize))
}

extern "C" fn note_rank_selection(selection: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let _ = std::panic::catch_unwind(|| {
        let (Some(head), Some(id)) = (read::<1>(selection), usize_at(selection.wrapping_add(8))) else { return };
        RANK_SELECTION_ID.store(id as u64, Relaxed);
        RANK_SELECTION_TAG.store(u32::from(head[0]) + 1, Relaxed);
    });
}

/// rank_ui create 호출 지점용 썽크: 인자를 보존한 채 7번째 인자(진입 때 [rsp+0x38])를 note_rank_selection 에 넘기고 원래 함수로 점프.
fn selection_thunk(original: usize) -> Vec<u8> {
    let mut code = vec![
        0x51, 0x52, 0x41, 0x50, 0x41, 0x51,             // push rcx/rdx/r8/r9
        0x48, 0x83, 0xec, 0x28,                         // sub rsp,0x28 (그림자 · 16B 정렬)
        0x48, 0x8b, 0x8c, 0x24, 0x80, 0x00, 0x00, 0x00, // mov rcx,[rsp+0x80]  (= 진입 rsp+0x38)
        0x48, 0xb8,                                     // mov rax, note_rank_selection
    ];
    code.extend_from_slice(&(note_rank_selection as *const () as usize).to_le_bytes());
    code.extend_from_slice(&[
        0xff, 0xd0,                         // call rax
        0x48, 0x83, 0xc4, 0x28,             // add rsp,0x28
        0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, // pop r9/r8/rdx/rcx
        0x48, 0xb8,                         // mov rax, original
    ]);
    code.extend_from_slice(&original.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xe0]); // jmp rax
    code
}

fn write_code(address: usize, data: &[u8]) -> bool {
    unsafe {
        let mut old = 0;
        if VirtualProtect(address, data.len(), 0x40, &mut old) == 0 { return false; }
        ptr::copy_nonoverlapping(data.as_ptr(), address as *mut u8, data.len());
        FlushInstructionCache(GetCurrentProcess(), address, data.len());
        VirtualProtect(address, data.len(), old, &mut old);
        true
    }
}

struct FinalPatch {
    page: usize,
    /// (주소, 원래 바이트)
    sites: Vec<(usize, Vec<u8>)>,
}

static FINAL_PATCH: Mutex<Option<FinalPatch>> = Mutex::new(None);

/// 결승 칸·순위·순위 화면 패치를 한 번 설치한다. 하나라도 바이트가 예상과 다르면 아무것도 바꾸지 않는다.
pub fn install_final_patches() -> Result<(), String> {
    let mut guard = FINAL_PATCH.lock().unwrap_or_else(|error| error.into_inner());
    if guard.is_some() {
        return Ok(());
    }
    let error = || crate::lang::l("연도별 기록·최종 순위 보정 코드를 이 게임 빌드에서 확인할 수 없습니다.", "Cannot verify the season-record and final-ranking code of this game build.").to_string();
    let base = unsafe { GetModuleHandleW(ptr::null()) };
    let l = layout(base).ok_or_else(error)?;
    // ① 모든 지점 대조
    const LEAGUE: [u8; 9] = [0x48, 0x8b, 0x50, 0x20, 0x48, 0x8b, 0x4c, 0xca, 0xf8]; // mov rdx,[rax+0x20]; mov rcx,[rdx+rcx*8-8]
    const PROLOGUE: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
    for (site, expected) in [(l.league_last, LEAGUE), (l.cup_last, LEAGUE), (l.season_last, l.season_bytes)] {
        if read::<9>(base + site - 4) != Some(expected) {
            return Err(error());
        }
    }
    let calls_to = |target: usize, sites: &[usize]| {
        read::<12>(base + target) == Some(PROLOGUE)
            && sites.iter().all(|&site| read::<5>(base + site).is_some_and(|b| {
                b[0] == 0xe8 && (base + site + 5).wrapping_add(i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as isize as usize) == base + target
            }))
    };
    if !calls_to(l.rank_core, l.rank_core_calls) || (l.rank_view != 0 && !calls_to(l.rank_view, l.rank_view_calls)) {
        return Err(error());
    }
    // 수상 기록 패널: 앞 7바이트 ptr 로드 + `mov <출력>,[rcx+rax*8-8]` (REX 8B modrm(mod=01 rm=100) C1 F8)
    for (site, expected) in [(l.panel_league, l.panel_league_bytes), (l.panel_cup, l.panel_cup_bytes)] {
        let insn = &expected[7..];
        if read::<12>(base + site - 7) != Some(expected) || insn[1] != 0x8b || insn[2] & 0xc7 != 0x44 || insn[3] != 0xc1 || insn[4] != 0xf8 {
            return Err(error());
        }
    }
    // 순위 화면: len 로드 명령(앞 3바이트 지문) · create 호출 지점(있으면)
    let rank_len_ok = l.rank_len_bytes.len() >= 5 && l.rank_body.starts_with(l.rank_len_bytes)
        && (0..l.rank_len_bytes.len()).all(|i| read::<1>(base + l.rank_len + i) == Some([l.rank_len_bytes[i]]));
    if !rank_len_ok || read::<3>(base + l.rank_len - 3) != Some(l.rank_len_pre) {
        return Err(error());
    }
    let selection_hook = l.rank_create_call != 0;
    if selection_hook && !calls_to(l.rank_create, &[l.rank_create_call]) {
        return Err(error());
    }
    // ② 동굴·썽크를 한 페이지에 조립
    let page = alloc_near(base, l).ok_or_else(error)?;
    let mut code: Vec<u8> = vec![];
    let mut sites: Vec<(usize, Vec<u8>)> = vec![];
    // site 의 insn_len 바이트를 `jmp 동굴`(+nop)로 덮고, 동굴 = body + `jmp site+insn_len`
    let cave = |code: &mut Vec<u8>, site: usize, insn_len: usize, body: &[u8]| -> Option<Vec<u8>> {
        let start = page + code.len();
        code.extend_from_slice(body);
        let back = rel32(page + code.len() + 5, base + site + insn_len)?;
        code.push(0xe9);
        code.extend_from_slice(&back);
        let jump = rel32(base + site + 5, start)?;
        let mut patch = vec![0xe9, jump[0], jump[1], jump[2], jump[3]];
        patch.resize(insn_len, 0x90);
        Some(patch)
    };
    let mut planned: Vec<(usize, Vec<u8>)> = vec![];
    // 리그: rcx=len rdx=ptr → rcx = ptr[min(len-1,7)] (r8 = scratch)
    let league_body = [0x4c, 0x8d, 0x41, 0xff, 0x49, 0x83, 0xf8, 0x07, 0x76, 0x06, 0x41, 0xb8, 0x07, 0, 0, 0, 0x4a, 0x8b, 0x0c, 0xc2];
    // 국제대회: rcx=len rdx=ptr → rcx = ptr[min(len,14)-1]
    let cup_body = [0x41, 0xb8, 0x0e, 0, 0, 0, 0x4c, 0x39, 0xc1, 0x4c, 0x0f, 0x42, 0xc1, 0x4a, 0x8b, 0x4c, 0xc2, 0xf8];
    // 수상 기록 패널 리그: rax=len rcx=ptr → <출력> = ptr[min(len-1,7)] (rax = scratch)
    let li = &l.panel_league_bytes[7..];
    let panel_league_body = [0x48, 0xff, 0xc8, 0x48, 0x83, 0xf8, 0x07, 0x76, 0x05, 0xb8, 0x07, 0, 0, 0, li[0], 0x8b, li[2] & 0x3f, 0xc1];
    // 수상 기록 패널 국제대회: rax=len rcx=ptr → <출력> = ptr[min(len,14)-1] (원래 명령 그대로 재사용)
    let ci = &l.panel_cup_bytes[7..];
    let panel_cup_body = [0x48, 0x83, 0xf8, 0x0e, 0x76, 0x05, 0xb8, 0x0e, 0, 0, 0, ci[0], ci[1], ci[2], ci[3], ci[4]];
    // 순위 화면: 원래 len 로드 + `cmp reg,8; jbe; mov reg32,8` → 8칸 넘는 대진도 화면을 만든다(모드가 덮어 그림) = l.rank_body
    for (site, insn_len, body) in [
        (l.league_last, 5, &league_body[..]), (l.cup_last, 5, &cup_body[..]), (l.season_last, 5, l.season_body),
        (l.panel_league, 5, &panel_league_body[..]), (l.panel_cup, 5, &panel_cup_body[..]),
        (l.rank_len, l.rank_len_bytes.len(), l.rank_body),
    ] {
        let patch = cave(&mut code, site, insn_len, body).ok_or_else(error)?;
        planned.push((site, patch));
    }
    for (target, calls) in [(l.rank_core, l.rank_core_calls), (l.rank_view, l.rank_view_calls)] {
        if target == 0 {
            continue;
        }
        while code.len() % 16 != 0 { code.push(0xcc); }
        let start = page + code.len();
        code.extend(if target == l.rank_view && l.rank_view_closure { view_thunk(base + target) } else { rank_thunk(base + target) });
        for &site in calls {
            let rel = rel32(base + site + 5, start).ok_or_else(error)?;
            planned.push((site, vec![0xe8, rel[0], rel[1], rel[2], rel[3]]));
        }
    }
    if selection_hook {
        while code.len() % 16 != 0 { code.push(0xcc); }
        let start = page + code.len();
        code.extend(selection_thunk(base + l.rank_create));
        let rel = rel32(base + l.rank_create_call + 5, start).ok_or_else(error)?;
        planned.push((l.rank_create_call, vec![0xe8, rel[0], rel[1], rel[2], rel[3]]));
    }
    let mut old = 0;
    let executable = code.len() <= 4096 && unsafe {
        ptr::copy_nonoverlapping(code.as_ptr(), page as *mut u8, code.len());
        let ok = VirtualProtect(page, 4096, 0x20, &mut old) != 0;
        FlushInstructionCache(GetCurrentProcess(), page, code.len());
        ok
    };
    if !executable {
        unsafe { VirtualFree(page, 0, 0x8000); }
        return Err(error());
    }
    // ③ 지점 덮어쓰기(실패하면 덮은 것을 되돌린다)
    for (site, patch) in planned {
        let address = base + site;
        let mut original = vec![0u8; patch.len()];
        let mut got = 0;
        let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), address, original.as_mut_ptr().cast(), patch.len(), &mut got) } != 0;
        if !ok || got != patch.len() || !write_code(address, &patch) {
            for (done, bytes) in sites.iter().rev() { write_code(*done, bytes); }
            unsafe { VirtualFree(page, 0, 0x8000); }
            return Err(error());
        }
        sites.push((address, original));
    }
    *guard = Some(FinalPatch { page, sites });
    Ok(())
}

pub fn unload_final_patches() {
    let mut guard = FINAL_PATCH.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(patch) = guard.as_ref() {
        if patch.sites.iter().rev().all(|(site, bytes)| write_code(*site, bytes)) {
            unsafe { VirtualFree(patch.page, 0, 0x8000); }
            *guard = None;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// ★0.8.0(12-09) Layout 필드 재구성(season_bytes/season_body · rank_len_pre/rank_len_bytes/rank_body) 뒤에도
    /// 0.7.4 동결 표가 v0.2.15 판이 코드 안 상수로 만들던 바이트와 같은지(0.7.4 회귀 방지).
    #[test]
    fn layout_074_bytes_unchanged() {
        let l = LAYOUTS.iter().find(|l| l.stamp == 0x6b065ac0).unwrap();
        // v0.2.15: const SEASON · season_body 지역 상수 · rank_len 앞 3B 고정 · rank_body = rank_len_bytes + [c0..c3, 76 06, c4..c9]
        assert_eq!(l.season_bytes, [0x4c, 0x8b, 0x53, 0x20, 0x4b, 0x8b, 0x5c, 0xf2, 0xf8]);
        assert_eq!(l.season_body, [0x4d, 0x8d, 0x7e, 0xff, 0x49, 0x83, 0xff, 0x07, 0x76, 0x06, 0x41, 0xbf, 0x07, 0, 0, 0, 0x4b, 0x8b, 0x1c, 0xfa]);
        assert_eq!(l.rank_len_pre, [0x4c, 0x01, 0xce]);
        let clamp: [u8; 10] = [0x49, 0x83, 0xfc, 0x08, 0x41, 0xbc, 0x08, 0, 0, 0]; // v0.2.15 0.7.4 rank_clamp (cmp r12,8 · mov r12d,8)
        let mut body = vec![0x4c, 0x8b, 0xa6, 0x50, 0xff, 0xff, 0xff];
        assert_eq!(l.rank_len_bytes, &body[..]);
        body.extend_from_slice(&[clamp[0], clamp[1], clamp[2], clamp[3], 0x76, 0x06, clamp[4], clamp[5], clamp[6], clamp[7], clamp[8], clamp[9]]);
        assert_eq!(l.rank_body, &body[..]);
        assert!(!l.rank_view_closure);
    }

    /// 모든 표: 동굴 본문이 덮어쓴 명령을 그대로 다시 실행하고(rank) 덮을 길이가 jmp rel32(5B) 이상인지
    #[test]
    fn layout_caves_are_consistent() {
        for l in &LAYOUTS {
            assert!(l.rank_len_bytes.len() >= 5 && l.rank_body.starts_with(l.rank_len_bytes));
            assert_eq!(l.season_body.last().map(|_| l.season_bytes[4..].len()), Some(5));
            assert_eq!(l.rank_view_calls.is_empty(), l.rank_view == 0);
        }
    }

    /// ★v0.2.16 클라 경기 맵 흉내(hashbrown: 버킷은 ctrl 앞쪽에 거꾸로) — 기존 일반 경기만 덮고, 끝난 경기·다른 변형·없는 id 는 안 건드린다
    #[test]
    fn client_match_table_patch_overwrites_only_existing_normal_matches() {
        const B: usize = 8;
        #[repr(C, align(16))]
        struct Table { buckets: [[u8; 0xb0]; B], ctrl: [u8; B + 16] }
        let mut t = Box::new(Table { buckets: [[0; 0xb0]; B], ctrl: [0xff; B + 16] });
        let record = |id: usize, state: u64| {
            let mut r = [0u8; 0xa0];
            r[0..8].copy_from_slice(&state.to_le_bytes());
            r[0x80..0x88].copy_from_slice(&id.to_le_bytes());
            r[0x9f] = 0xff;
            r
        };
        // 슬롯 i 의 버킷 = ctrl - (i+1)*0xb0 = buckets[B-1-i]
        let mut put = |slot: usize, variant: u32, id: usize, state: u64| {
            let b = &mut t.buckets[B - 1 - slot];
            b[0..4].copy_from_slice(&variant.to_le_bytes());
            b[8..16].copy_from_slice(&id.to_le_bytes());
            b[0x10..0xb0].copy_from_slice(&record(id, state));
            t.ctrl[slot] = 0x11;
        };
        put(0, 1, 101, 0);
        put(3, 1, 102, 2); // 끝난 경기
        put(5, 3, 103, 0); // 다른 변형(솔로랭크)
        put(6, 1, 104, 0);
        let mut src = record(101, 0);
        src[0x28..0x40].copy_from_slice(&[0xaa; 0x18]);
        src[0x48..0x60].copy_from_slice(&[0xbb; 0x18]);
        src[0x88..0x9c].copy_from_slice(&[0xcc; 0x14]);
        src[0x60..0x68].copy_from_slice(&[0xdd; 8]); // 덮지 않는 자리
        let other = |id| { let mut r = src; r[0x80..0x88].copy_from_slice(&usize::to_le_bytes(id)); r };
        let server = vec![(101, src), (102, other(102)), (103, other(103)), (105, other(105))];
        let ctrl = t.ctrl.as_ptr() as usize;
        let map = [ctrl, B - 1, 0, 4];
        let fix = patch_match_table(map.as_ptr() as usize, &server).unwrap();
        assert_eq!(fix, ClientFix { wanted: 4, written: 1, skipped: 1, missing: 2 });
        assert!(!fix.complete());
        let r101 = &t.buckets[B - 1][0x10..];
        assert_eq!(&r101[0x28..0x40], &[0xaa; 0x18]);
        assert_eq!(&r101[0x48..0x60], &[0xbb; 0x18]);
        assert_eq!(&r101[0x88..0x9c], &[0xcc; 0x14]);
        assert_eq!(&r101[0x60..0x68], &[0; 8], "덮는 자리 밖은 그대로");
        assert_eq!(r101[0x9f], 0xff);
        assert_eq!(&t.buckets[B - 1 - 3][0x10 + 0x28..0x10 + 0x40], &[0; 0x18], "끝난 경기는 안 덮는다");
        assert_eq!(&t.buckets[B - 1 - 5][0x10 + 0x28..0x10 + 0x40], &[0; 0x18], "다른 변형은 안 덮는다");
        // 개수가 어긋나면 아무것도 안 쓰고 실패
        let bad = [ctrl, B - 1, 0, 3];
        assert_eq!(patch_match_table(bad.as_ptr() as usize, &server), Err("item count"));
        // 104 만 원하면 전부 덮음
        let fix = patch_match_table(map.as_ptr() as usize, &[(104, other(104))]).unwrap();
        assert!(fix.complete());
    }

    /// 게임 MatchInfo 흉내: state u32 @0 · winner @8 · loser @0x10
    fn fake(state: u32, winner: usize, loser: usize) -> Box<[u64; 4]> {
        Box::new([u64::from(state), winner as u64, loser as u64, 0])
    }

    #[test]
    fn hook_ranks_from_live_results_and_waits_for_unfinished_matches() {
        // 6팀 싱글: 8강 2경기(순서 1) → 준결승 2경기(순서 2) → 결승(순서 3), playoffs 에는 결승이 맨 끝
        reset_rankings();
        let mut table = BTreeMap::new();
        table.insert(77, Ranking { orders: vec![1, 1, 2, 2, 3], entrants: 6, regular: vec![101, 102, 103, 104, 105, 106] });
        publish_rankings(table);
        let mut matches = vec![fake(2, 103, 106), fake(2, 104, 105), fake(2, 101, 104), fake(2, 102, 103), fake(0, 0, 0)];
        let ptrs = |m: &Vec<Box<[u64; 4]>>| m.iter().map(|b| b.as_ptr() as usize).collect::<Vec<_>>();
        // 결승 전: 참가 팀 순위는 아직 안 정해짐, 7위 이하는 원래 함수
        assert_eq!(ranked_team(77, 5, 1, &ptrs(&matches)), Some(None));
        assert_eq!(ranked_team(77, 5, 7, &ptrs(&matches)), None);
        // 경기 수가 다르면(다른 시즌·원래 대진) 원래 함수
        assert_eq!(ranked_team(77, 8, 1, &ptrs(&matches)), None);
        // 모르는 시즌은 원래 함수
        assert_eq!(ranked_team(78, 5, 1, &ptrs(&matches)), None);
        // 결승 끝(2번 시드 우승) — 그 즉시 계산된다
        matches[4] = fake(2, 102, 101);
        let ranks: Vec<_> = (1..=6).map(|r| ranked_team(77, 5, r, &ptrs(&matches)).unwrap().unwrap()).collect();
        assert_eq!(ranks, [102, 101, 103, 104, 105, 106]);
        reset_rankings();
    }
}