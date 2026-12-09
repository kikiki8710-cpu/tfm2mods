// tfm2_salary_rework (Transfer & Salary Rework) — 선수 연봉·이적료·판매 호가·시장 배율을 납득 가능한 모양으로 고친다 (v0.5.3 · 게임 0.8.0)
//   [1] 연봉 요구액  [2] 이적 기준가  [3] 판매 호가 배수 바닥 제거  [4] 시장 배율 안전 상한  ([3][4] = 구 tfm2_transfer_fix, market_fix.rs)
// =====================================================================================
// 근거(정적 RE · 0.8.0b · 2026-12-09):
//   REPORT\tfm2_salary_rework\RE\  · REPORT\tfm2_transfer_fix\RE\2026-12-09_연봉요구과다_체감불만_원인.md · …_연봉모델_납득형_재설계안.md
//
// 바닐라 요구액 = `0x20d9830(out, db, market, athlete, team, status, years)` 의 out+0x38 (연간 원).
//   곡선(능력) × 시장 배율 P × 투영 × 동료 끌어올림 b × 나이 항 4^(…) × 지위 × … 를 「곱」으로 쌓는다.
//   ⟹ 각 항은 그럴듯해도 곱하면 루키가 현역의 몇 배를 부른다.
// 이 모드: 원본을 그대로 부른 뒤 out+0x38 만 다시 계산해 덮는다(다른 출력 칸·호출자 로직은 그대로).
//   새 요구액 = M(지금 능력) × market_scale × (1 + 할증 합)
//     M(L)  = 게임 자신의 연봉 곡선 × 시장 배율 P (`0x1a5f460([0, market], L)`) — 게임 인플레는 그대로 쓴다
//     할증  = 성장(1년 뒤 시세 상승분의 절반, 상한) + 실적(수상·우승, 상한) — 더하기, 합계 상한
//   그다음 현재 연봉에 묶는다: 같은 팀 재계약 = 현재 연봉 × renew_min 이상(renew_max > 0 이면 그 이하)
//                              다른 팀 소속 영입 = 현재 연봉 × poach_min 이상(poach_max > 0 이면 그 이하) · FA = 묶지 않음
//   (v0.4.0: 상한 기본 없음 — v0.3.0 의 ×1.5/×2.0 상한이 유망주·우승자 재계약을 시세보다 깎던 문제 정정)
//   (v0.5.0: 바닐라 보정 — 원본을 연수 1·위상 주전으로 다시 불러 나이·계약 기간·팀 내 위상 효과를 비율로 따라간다.
//            내려가는 쪽은 그대로, 올라가는 쪽은 할증 상한 안. 재계약 하한 기본 0(바닐라와 같음). 1호기 인게임에서
//            v0.4.0 이 노장 요구액을 바닐라 ×1.42 로 올리고 계약 기간을 무시한 것을 정정 — 유저 지시 2026-12-09)
//   (v0.5.1: 바닐라 상한 — 새 값 ≤ 바닐라 × market_scale × (1 + 실적 할증). 「경향은 바닐라, 곱셈 누적으로 커지는 폭만 줄인다,
//            바닐라보다 높게 부르는 일은 엔간하면 없게」(유저 2026-12-09). 예외 = 수상 실적만 바닐라 위로(perf_above_vanilla).
//            영입 하한 poach_min 기본 1.10 → 0: 바닐라 영입 요구액은 현재 연봉보다 낮은 경우가 58%(1호기 실측))
//   (v0.5.2: ① 바닐라가 시세보다 높게 부르는 성분(fa>1)을 절반만 따라감(follow_age_up 0 → 0.5) — 0을 쓰면 바닐라 대비 0.7배까지 깎였다
//            ② 계약 기간·팀 내 위상의 올라가는 쪽을 할증 상한 밖으로 — 상한에 같이 잘려 「유망주 위상」 제시 요구액이 바닐라 0.69배가 됐다
//            결과 = 바닐라 대비 최저 약 0.82 (1호기 표본 오프라인 재계산 · 유저 2026-12-09 「1번은 너무 깎음 · 2번은 고치자」))
//   마지막으로 게임과 같은 하한 2천만.
//
// 이적 기준가 B = `0x20de220(db, market, plan, athlete)` (v0.3.0~).
//   바닐라 B = 시장가(최대 6년 예상 능력 평균) × 계약 잔여 배율 — 시장가 = 연봉곡선 × P × 능력대 배율(0.1~4.35).
//   ⟹ 어린 유망주가 미래 능력으로 값이 매겨져 지금 더 잘하는 현역보다 비싸다. 판매 호가 = e^s·B(바닐라 s≥0.95 → ×2.59).
//   이 모드: B = 시장가(지금 능력) × (1 + 성장 할증 + 실적 할증, 상한) × 계약 잔여 배율 × fee_scale,
//           fee_only_lower=1 이면 바닐라보다 낮을 때만 바꾼다. +∞(거래 막힘)는 그대로.
//   e^s 협상 배수·시장 배율 P 상한은 v0.4.0 부터 이 모드의 market_fix.rs 가 맡는다(tfm2_transfer_fix 와 같이 켜면 먼저 건 쪽만 적용).
//
// 안전 규칙
//   · 입구 12B(push rbp…push rbx, 위치 무관)와 곡선 함수 입구를 대조하고 다르면 아무것도 걸지 않는다(바닐라).
//   · 입구가 이미 외부 훅(48 b8 <tgt> ff e0)이면 그 대상으로 체인한다.
//   · detour 본문은 catch_unwind. 선수·팀 포인터는 원본이 방금 읽은 것이지만 범위 검사 후 읽는다.
// =====================================================================================

use mod_api_stable::{declare_stable_mod, LogLevel, StableHost, StableMod};
use std::fs;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const MOD_ID: &str = "tfm2_salary_rework";
const CFG_NAME: &str = "tfm2_salary_rework.cfg";
const LOG_NAME: &str = "tfm2_salary_rework.txt";
const GAME_VER: &str = "0.8.0";

// ── 게임 지점 (0.8.0 · 2026-12-09 재핀 — 진입 바이트 전부 0.8.0b 와 동일) ──
const RVA_DEMAND: usize = 0x1dcda10;   // 선수 연간 요구액 (roster_index.rs:251) · out+0x38
const ORIG_DEMAND: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
const RVA_CURVE: usize = 0x16bf1f0;    // 연봉 곡선 × P : (a1=&[0, market], a2=능력합) → f64 연간 원
const ORIG_CURVE: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x50];
const OUT_DEMAND: usize = 0x38;
// 이적 기준가 B (squad_market.rs:228): (db, market, plan, athlete) → f64. 판매 호가·판매 하한·AI 팀 계획이 쓴다.
const RVA_BASE_VALUE: usize = 0x1915b80;
const ORIG_BASE_VALUE: [u8; 15] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30];
const RVA_MARKET_VALUE: usize = 0x16ca8a0; // 시장가 = 연봉곡선 × P × 능력대 배율 : (market, 능력합 f64) → f64
const ORIG_MARKET_VALUE: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x70];
const RVA_CONTRACT_DAYS: usize = 0x1dd3f60; // 계약 잔여 일수 : (db, athlete) → f64
const ORIG_CONTRACT_DAYS: [u8; 10] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

// ── 구조체 오프셋 (0.8.0 · 0x5xx 이하 그대로 · 0x700 이상 +0x48 · Team +0x48 · DB 오늘 +0x88 · 근거 = REPORT\tfm2_salary_rework\02_구현정보.md) ──
const ATH_STATS: usize = 0xa8;         // u64 × 8 능력치
const ATH_CONTRACT_TAG: usize = 0x548; // i64, −1 = 무계약(FA)
const ATH_CONTRACT_TEAM: usize = 0x590;// u64 계약 팀 id
const ATH_WEEKLY: usize = 0x598;       // f64 계약 주급
const ATH_ID: usize = 0x748;           // u64 선수 id (0.8.0b 0x700 · 신 0x1915b80 @1915ba2 가 행의 선수 id 와 비교)
const ATH_AGE: usize = 0x7a8;          // u64 나이 (0.8.0b 0x760)
const TEAM_ID: usize = 0x610;          // u64 팀 id (0.8.0b 0x5c8)
const DB_TODAY: usize = 105280;        // i32 오늘 (연도 = >>13) · 0x19b40 (0.8.0b 105144 = 0x19ab8)
const FLOOR: f64 = 20_000_000.0;

static TRAMP: AtomicUsize = AtomicUsize::new(0);
static CURVE: AtomicUsize = AtomicUsize::new(0);
static N_CALL: AtomicU64 = AtomicU64::new(0);
static N_SET: AtomicU64 = AtomicU64::new(0);
static N_SKIP: AtomicU64 = AtomicU64::new(0);
static N_UP: AtomicU64 = AtomicU64::new(0);
static N_DOWN: AtomicU64 = AtomicU64::new(0);
static SUM_RATIO_MILLI: AtomicU64 = AtomicU64::new(0);
static CFG: OnceLock<Cfg> = OnceLock::new();
static F_TRAMP: AtomicUsize = AtomicUsize::new(0);
static F_MARKET: AtomicUsize = AtomicUsize::new(0);
static F_DAYS: AtomicUsize = AtomicUsize::new(0);
static F_CALL: AtomicU64 = AtomicU64::new(0);
static F_SET: AtomicU64 = AtomicU64::new(0);
static F_DOWN: AtomicU64 = AtomicU64::new(0);
static F_SUM_MILLI: AtomicU64 = AtomicU64::new(0);

type BOOL = i32; type DWORD = u32; type HMODULE = usize;
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetModuleHandleExW(flags: u32, addr: *const u16, h: *mut HMODULE) -> BOOL;
    fn GetModuleFileNameW(h: HMODULE, buf: *mut u16, sz: DWORD) -> DWORD;
    fn VirtualProtect(addr: usize, size: usize, new_protect: u32, old: *mut u32) -> BOOL;
    fn VirtualQuery(addr: *const core::ffi::c_void, buf: *mut MemBasicInfo, len: usize) -> usize;
    fn VirtualAlloc(addr: usize, size: usize, alloc_type: u32, protect: u32) -> usize;
    fn FlushInstructionCache(proc: usize, addr: usize, sz: usize) -> BOOL;
    fn GetCurrentProcess() -> usize;
}
#[repr(C)] #[derive(Default)]
struct MemBasicInfo { base: usize, alloc_base: usize, alloc_protect: u32, _p0: u32,
    region_size: usize, state: u32, protect: u32, typ: u32, _p1: u32 }

#[inline] fn ptr_ok(a: usize) -> bool { a >= 0x10000 && a < (1usize << 48) }
unsafe fn readable(addr: usize, len: usize) -> bool {
    if !ptr_ok(addr) || len == 0 { return false; }
    let mut mbi = MemBasicInfo::default();
    if VirtualQuery(addr as *const _, &mut mbi, core::mem::size_of::<MemBasicInfo>()) == 0 { return false; }
    const COMMIT: u32 = 0x1000; const RD: u32 = 0x02|0x04|0x20|0x40; const GUARD: u32 = 0x01|0x100;
    if mbi.state != COMMIT || mbi.protect & GUARD != 0 || mbi.protect & RD == 0 { return false; }
    addr + len <= mbi.base + mbi.region_size
}
#[inline] unsafe fn rd_u64(a: usize) -> u64 { core::ptr::read_unaligned(a as *const u64) }
#[inline] unsafe fn rd_f64(a: usize) -> f64 { core::ptr::read_unaligned(a as *const f64) }

fn now_ms() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }
fn dir() -> Option<PathBuf> { unsafe {
    let mut h: HMODULE = 0;
    if GetModuleHandleExW(0x4|0x2, dir as *const () as *const u16, &mut h) == 0 || h == 0 { return None; }
    let mut b = [0u16; 4096];
    let n = GetModuleFileNameW(h, b.as_mut_ptr(), b.len() as DWORD);
    if n == 0 { return None; }
    let mut p = PathBuf::from(String::from_utf16_lossy(&b[..n as usize])); p.pop(); Some(p)
}}
fn log(s: &str) {
    if let Some(mut p) = dir() {
        p.push(LOG_NAME);
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = write!(f, "{}", s); let _ = f.flush();
        }
    }
}

// ───────────────────────────── 설정 ─────────────────────────────

#[derive(Clone)]
struct Cfg {
    enabled: bool, dry_run: bool, log_samples: u64,
    salary_enabled: bool,
    market_scale: f64,
    growth_half: f64, growth_cap: f64, growth_per_year: [f64; 5], // 나이 ≤18 · 19-20 · 21-22 · 23-24 · 25+
    perf_enabled: bool, perf_years: i32, perf_cap: f64,
    award_points: [f64; 10], award_tournament_mult: f64, // perf::CATEGORY_NAMES 순서
    total_cap: f64, total_cap_star: f64, star_perf: f64,
    follow_vanilla: bool, follow_age: f64, follow_age_up: f64, follow_years: f64, follow_status: f64, // v0.5.0 바닐라 나이·연수·위상 효과 따라가기(0~1)
    salary_only_lower: bool, perf_above_vanilla: bool, // v0.5.1 바닐라 상한 · 실적 할증만 예외
    renew_min: f64, renew_max: f64,   // renew_max 0 = 상한 없음
    poach_min: f64, poach_max: f64,   // poach_max 0 = 상한 없음
    fee_enabled: bool, fee_only_lower: bool, fee_scale: f64,
    fee_growth_half: f64, fee_growth_cap: f64, fee_total_cap: f64, fee_total_cap_star: f64,
    spread_fix: bool, spread_c: f64, spread_default: f64,
    mult_clamp: bool, mult_min: f64, mult_max: f64,
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg { enabled: true, dry_run: false, log_samples: 30,
              salary_enabled: true,
              market_scale: 1.0,
              growth_half: 0.5, growth_cap: 0.30, growth_per_year: [60.0, 45.0, 25.0, 10.0, 0.0],
              perf_enabled: true, perf_years: 2, perf_cap: 0.80,
              award_points: [0.20, 0.05, 0.05, 0.05, 0.05, 0.15, 0.10, 0.05, 0.15, 0.25], award_tournament_mult: 1.5,
              total_cap: 0.50, total_cap_star: 1.00, star_perf: 0.30,
              follow_vanilla: true, follow_age: 1.0, follow_age_up: 0.5, follow_years: 1.0, follow_status: 1.0,
              salary_only_lower: true, perf_above_vanilla: true,
              renew_min: 0.0, renew_max: 0.0,
              poach_min: 0.0, poach_max: 0.0,
              fee_enabled: true, fee_only_lower: true, fee_scale: 1.0,
              fee_growth_half: 0.5, fee_growth_cap: 0.30, fee_total_cap: 0.50, fee_total_cap_star: 1.00,
              spread_fix: true, spread_c: 0.95, spread_default: 0.23,
              mult_clamp: true, mult_min: 0.0, mult_max: 5.0 }
    }
}

const CFG_TEMPLATE: &str = "\
# ============================================================================
#  Transfer & Salary Rework 설정 (tfm2_salary_rework · 게임 0.8.0)
# ============================================================================
#  형식: 키 = 값    # 로 시작하는 줄은 무시합니다.
#  고친 뒤 게임을 다시 켜야 적용됩니다. 이 파일을 지우면 다음 실행 때 기본값으로 다시 만들어집니다.
#
#  이 모드는 네 부분으로 되어 있고, 각각 따로 끌 수 있습니다.
#    [1] 선수 요구 연봉        salary_enabled
#    [2] 이적료 기준가         fee_enabled
#    [3] 판매 호가 배수        spread_floor_fix
#    [4] 시장 배율 안전 상한   salary_mult_clamp
# ============================================================================

# 모드 전체 (1 = 켬, 0 = 끔 → 완전히 바닐라)
enabled = 1
# 1 = 계산만 하고 게임 값은 바꾸지 않음([1][2]만 해당 · 로그로 바닐라 값과 비교할 때). 평소엔 0
dry_run = 0
# 로그(tfm2_salary_rework.txt)에 남길 계산 표본 수 (0 = 표본 안 남김)
#   연봉은 종류별(같은 팀 재계약·다른 팀 영입·FA·기타·수상 보유)로 각각 이만큼, 이적료는 합쳐서 이만큼
log_samples = 30

# ----------------------------------------------------------------------------
# [1] 선수 요구 연봉
#   요구 연봉 = 같은 능력의 시세 × market_scale × (1 + 성장 할증 + 실적 할증) × 바닐라 보정(나이·계약 기간·팀 내 위상)
#   「같은 능력의 시세」 = 게임 자신의 연봉 곡선 × 시장 배율 → 시즌마다 오르는 물가는 게임 그대로입니다.
#   바닐라 보정 = 게임 원래 식을 계약 기간·팀 내 위상만 바꿔 다시 불러 얻은 비율입니다.
#     나이  : 바닐라(1년·주전 기준) ÷ 시세 — 노장의 하락 전망 등 바닐라가 시세보다 낮게 부르는 만큼 따라감
#     기간  : 바닐라(제시 기간) ÷ 바닐라(1년) — 노장은 길게 묶을수록 싸지고, 유망주는 비싸짐
#     위상  : 바닐라(제시 위상) ÷ 바닐라(주전)
#   나이 성분 중 바닐라가 시세보다 높게 부르는 쪽(유망주 프리미엄 등)은 follow_age_up 만큼만,
#   그것도 아래 할증 합계 상한(total_cap) 안에서만 따라갑니다 → 루키 폭등 방지.
#   계약 기간·팀 내 위상 효과는 올라가는 쪽도 상한 밖에서 바닐라 그대로 따라갑니다.
# ----------------------------------------------------------------------------
salary_enabled = 1
# 전체 물가 배율 (1.0 = 게임 시세 그대로 · 더 비싸게 하려면 1.2 등)
market_scale = 1.0

# 성장 할증: 어리고 클 선수에게 「1년 뒤 시세 상승분 × growth_half」 (상한 growth_cap)
growth_half = 0.5
growth_cap = 0.30
# 1년 동안 오를 것으로 보는 능력합 (18세 이하 / 19~20 / 21~22 / 23~24 / 25세 이상)  ※ [2] 이적료도 같이 씀
growth_le18 = 60
growth_19_20 = 45
growth_21_22 = 25
growth_23_24 = 10
growth_ge25 = 0

# 실적 할증: 최근 perf_years 시즌(올해 포함)의 개인 수상 점수 합 (상한 perf_cap)  ※ [2] 이적료도 같이 씀
#   게임이 팀 우승을 선수 기록에 남기지 않아, 우승은 그 대회 수상(결승 MVP 등)으로 반영됩니다.
perf_enabled = 1
perf_years = 2
perf_cap = 0.80
# 수상 하나당 할증 (0.25 = +25%)
award_set_mvp = 0.20
award_rating_king = 0.05
award_kill_king = 0.05
award_assist_king = 0.05
award_solo_kill_king = 0.05
award_all_pro_1 = 0.15
award_all_pro_2 = 0.10
award_all_pro_3 = 0.05
award_playoff_mvp = 0.15
award_finals_mvp = 0.25
# 국제대회 수상은 위 점수에 이 배수를 곱합니다
award_tournament_mult = 1.5

# 할증 합계 상한 (실적 할증이 star_perf 이상이면 「스타」 상한) — 성장·실적 할증과 바닐라 나이 성분의 올라가는 쪽이 이 안에 들어감
total_cap = 0.50
total_cap_star = 1.00
star_perf = 0.30

# 바닐라 보정 (1 = 바닐라만큼 따라감 · 0 = 무시 · 0.5 = 절반만)
follow_vanilla = 1
# 나이: 바닐라가 시세보다 낮게 부를 때 따라가는 정도 / 높게 부를 때 따라가는 정도(할증 상한 안)
follow_age = 1.0
follow_age_up = 0.5
# 계약 기간·팀 내 위상 효과를 따라가는 정도
follow_years = 1.0
follow_status = 1.0

# 바닐라 상한: 1 = 새 요구액이 바닐라보다 높아지지 않게 합니다(곱셈 누적으로 커지는 쪽만 줄임).
#   perf_above_vanilla = 1 이면 수상 실적 할증만큼은 바닐라 위로 허용합니다(우승·MVP 현역 우대).
salary_only_lower = 1
perf_above_vanilla = 1

# 현재 연봉과의 관계 (배수)
#   같은 팀 재계약: 현재 연봉의 renew_min 배 아래로는 요구하지 않습니다(0 = 하한 없음 · 바닐라와 같음).
#   다른 팀 소속 선수 영입: 현재 연봉의 poach_min 배 아래로는 요구하지 않습니다(0 = 하한 없음 · 바닐라와 같음).
#     ※ 바닐라도 영입 때 현재 연봉보다 낮게 부르는 경우가 많습니다. 하한·상한은 바닐라 상한보다 나중에 적용됩니다.
#   renew_max / poach_max = 현재 연봉 대비 상한 (0 = 상한 없음)
#   무소속(FA)은 현재 연봉과 상관없습니다.
renew_min = 0
renew_max = 0
poach_min = 0
poach_max = 0

# ----------------------------------------------------------------------------
# [2] 이적료 기준가
#   게임은 이적료 기준가를 「앞으로 최대 6년 동안의 예상 능력 평균」으로 매겨, 어린 유망주가
#   지금 더 잘하는 현역보다 비싸게 나옵니다. 이 모드는 「지금 능력의 시장가 × (1 + 성장 할증 + 실적 할증)」
#   × 남은 계약 배율로 다시 계산합니다. 판매 구단 호가·판매 하한·AI 의 트레이드·임대 판단이 이 값을 씁니다.
# ----------------------------------------------------------------------------
fee_enabled = 1
# 1 = 바닐라보다 낮아질 때만 바꿈(올리지 않음) · 0 = 새 계산값으로 항상 바꿈
fee_only_lower = 1
# 이적료 전체 배율
fee_scale = 1.0
fee_growth_half = 0.5
fee_growth_cap = 0.30
fee_total_cap = 0.50
fee_total_cap_star = 1.00

# ----------------------------------------------------------------------------
# [3] 판매 호가 배수 (구 tfm2_transfer_fix ①)
#   바닐라: AI 가 선수를 팔 때 늘 기준가의 2.59배 이상을 부릅니다(식의 바닥값 때문).
#   켜면: 시장 상황에 따라 약 1.25배부터 움직입니다. 같은 값이 판매 하한과 트레이드·임대 판단에도 쓰입니다.
# ----------------------------------------------------------------------------
spread_floor_fix = 1
# 호가 폭 기준값 c (바닐라 0.95). 배수 범위 = e^(0.238c) ~ e^(2c)
spread_c = 0.95
# 비교할 시장 표본이 없을 때의 호가 폭 (바닐라 0.95 = 2.59배 · 0.23 = 1.26배)
spread_default = 0.23

# ----------------------------------------------------------------------------
# [4] 시장 배율 안전 상한 (구 tfm2_transfer_fix ②)
#   바닐라: 연봉·이적료 시장 배율이 해마다 상한 없이 누적돼 시즌이 쌓이면 크게 치솟을 수 있습니다.
#   기본 상한 5.0 = 평소엔 거의 걸리지 않고 폭주할 때만 자릅니다. 너무 오른다 싶으면 3.0 → 2.0 으로 낮추세요.
# ----------------------------------------------------------------------------
salary_mult_clamp = 1
salary_mult_max = 5.0
# 하한 (0 = 없음 · 낮은 연봉이 너무 떨어질 때만 0.05 ~ 1 사이 값, 예: 0.8)
salary_mult_min = 0
";

fn load_config() -> (Cfg, Vec<String>) {
    let mut c = Cfg::default();
    let mut notes = Vec::new();
    let path = match dir() { Some(mut p) => { p.push(CFG_NAME); p }, None => {
        notes.push("cfg 경로 확인 실패 → 기본값".into()); return (c, notes); } };
    if !path.exists() {
        let _ = fs::write(&path, CFG_TEMPLATE);   // BOM 없는 UTF-8
        notes.push(format!("{} 없음 → 기본값으로 생성", CFG_NAME));
        return (c, notes);
    }
    let text = match fs::read_to_string(&path) { Ok(t) => t, Err(e) => {
        notes.push(format!("cfg 읽기 실패({}) → 기본값", e)); return (c, notes); } };
    for raw in text.trim_start_matches('\u{feff}').lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") { continue; }
        let Some((k, v)) = l.split_once('=') else { notes.push(format!("무시(= 없음): {}", l)); continue; };
        let (k, v) = (k.trim(), v.trim());
        let b = |v: &str| matches!(v, "1" | "true" | "on" | "yes");
        let fr = |v: &str, lo: f64, hi: f64| v.parse::<f64>().ok().filter(|x| x.is_finite() && *x >= lo && *x <= hi);
        let bad = |k: &str, v: &str, lo: f64, hi: f64| format!("{}={} 범위({}~{}) 밖 → 기본값", k, v, lo, hi);
        macro_rules! num { ($field:expr, $lo:expr, $hi:expr) => {
            match fr(v, $lo, $hi) { Some(x) => $field = x, None => notes.push(bad(k, v, $lo, $hi)) } } }
        match k {
            "enabled" => c.enabled = b(v),
            "dry_run" => c.dry_run = b(v),
            "log_samples" => match v.parse::<u64>() { Ok(x) if x <= 100_000 => c.log_samples = x, _ => notes.push(bad(k, v, 0.0, 100000.0)) },
            "market_scale" => num!(c.market_scale, 0.1, 10.0),
            "growth_half" => num!(c.growth_half, 0.0, 2.0),
            "growth_cap" => num!(c.growth_cap, 0.0, 3.0),
            "growth_le18" => num!(c.growth_per_year[0], 0.0, 400.0),
            "growth_19_20" => num!(c.growth_per_year[1], 0.0, 400.0),
            "growth_21_22" => num!(c.growth_per_year[2], 0.0, 400.0),
            "growth_23_24" => num!(c.growth_per_year[3], 0.0, 400.0),
            "growth_ge25" => num!(c.growth_per_year[4], 0.0, 400.0),
            "perf_enabled" => c.perf_enabled = b(v),
            "perf_years" => match v.parse::<i32>() { Ok(x) if (1..=20).contains(&x) => c.perf_years = x, _ => notes.push(bad(k, v, 1.0, 20.0)) },
            "perf_cap" => num!(c.perf_cap, 0.0, 5.0),
            "award_tournament_mult" => num!(c.award_tournament_mult, 0.0, 10.0),
            k2 if perf::CATEGORY_NAMES.contains(&k2) => {
                let i = perf::CATEGORY_NAMES.iter().position(|x| *x == k2).unwrap_or(0);
                num!(c.award_points[i], 0.0, 5.0)
            }
            "total_cap" => num!(c.total_cap, 0.0, 5.0),
            "total_cap_star" => num!(c.total_cap_star, 0.0, 5.0),
            "star_perf" => num!(c.star_perf, 0.0, 5.0),
            "salary_enabled" => c.salary_enabled = b(v),
            "follow_vanilla" => c.follow_vanilla = b(v),
            "follow_age" => num!(c.follow_age, 0.0, 1.0),
            "follow_age_up" => num!(c.follow_age_up, 0.0, 1.0),
            "follow_years" => num!(c.follow_years, 0.0, 1.0),
            "follow_status" => num!(c.follow_status, 0.0, 1.0),
            "salary_only_lower" => c.salary_only_lower = b(v),
            "perf_above_vanilla" => c.perf_above_vanilla = b(v),
            "renew_min" => num!(c.renew_min, 0.0, 10.0),
            "renew_max" => num!(c.renew_max, 0.0, 10.0),
            "renew_max_star" => {}   // v0.4.0 삭제(상한 없음이 기본) — 옛 cfg 줄은 조용히 넘긴다
            "poach_min" => num!(c.poach_min, 0.0, 10.0),
            "poach_max" => num!(c.poach_max, 0.0, 10.0),
            "spread_floor_fix" => c.spread_fix = b(v),
            "spread_c" => num!(c.spread_c, 0.05, 3.0),
            "spread_default" => num!(c.spread_default, 0.01, 3.0),
            "salary_mult_clamp" => c.mult_clamp = b(v),
            "salary_mult_max" => num!(c.mult_max, 1.0, 100.0),
            "salary_mult_min" => match fr(v, 0.0, 1.0) {
                Some(x) if x == 0.0 || x >= 0.05 => c.mult_min = x,
                _ => notes.push(bad(k, v, 0.05, 1.0)) },
            "fee_enabled" => c.fee_enabled = b(v),
            "fee_only_lower" => c.fee_only_lower = b(v),
            "fee_scale" => num!(c.fee_scale, 0.05, 10.0),
            "fee_growth_half" => num!(c.fee_growth_half, 0.0, 2.0),
            "fee_growth_cap" => num!(c.fee_growth_cap, 0.0, 3.0),
            "fee_total_cap" => num!(c.fee_total_cap, 0.0, 5.0),
            "fee_total_cap_star" => num!(c.fee_total_cap_star, 0.0, 5.0),
            _ => notes.push(format!("모르는 키 무시: {}", k)),
        }
    }
    if c.renew_max > 0.0 && c.renew_max < c.renew_min { notes.push("renew_max < renew_min → renew_max = renew_min".into()); c.renew_max = c.renew_min; }
    if c.poach_max > 0.0 && c.poach_max < c.poach_min { notes.push("poach_max < poach_min → poach_max = poach_min".into()); c.poach_max = c.poach_min; }
    if c.total_cap_star < c.total_cap { c.total_cap_star = c.total_cap; }
    if c.fee_total_cap_star < c.fee_total_cap { c.fee_total_cap_star = c.fee_total_cap; }
    (c, notes)
}

// ───────────────────────────── 실적 (수상·우승) ─────────────────────────────
mod perf;

// ───────────────────────────── 시장 보정 (구 tfm2_transfer_fix) ─────────────────────────────
mod market_fix;

// ───────────────────────────── 계산 ─────────────────────────────

type DemandFn = unsafe extern "win64" fn(usize, usize, usize, usize, usize, usize, usize) -> usize;
type CurveFn = unsafe extern "win64" fn(*const u64, u64) -> f64;

#[inline] unsafe fn curve(market: usize, level: f64) -> f64 {
    let f = CURVE.load(Ordering::Relaxed);
    if f == 0 { return f64::NAN; }
    let cf: CurveFn = core::mem::transmute(f);
    let arg = [0u64, market as u64];
    cf(arg.as_ptr(), level.max(0.0).round() as u64)
}

fn growth_per_year(c: &Cfg, age: u64) -> f64 {
    let i = match age { 0..=18 => 0, 19..=20 => 1, 21..=22 => 2, 23..=24 => 3, _ => 4 };
    c.growth_per_year[i]
}

struct Calc { orig: f64, new: f64, level: f64, age: u64, base: f64, growth: f64, perf: f64, awards: u32, cur: f64, kind: &'static str,
              v1: f64, vr: f64, fa: f64, fy: f64, fs: f64 }

// 바닐라 원본을 연수·지위만 바꿔 다시 부른다(출력은 버리는 임시 버퍼). 실패·비정상이면 None.
unsafe fn vanilla_alt(tr: DemandFn, db: usize, market: usize, ath: usize, team: usize, st: usize, yrs: usize) -> Option<f64> {
    let mut buf = [0u64; 32];   // out 구조체(최종 칸 +0x38)보다 넉넉히
    let p = buf.as_mut_ptr() as usize;
    tr(p, db, market, ath, team, st, yrs);
    let v = core::ptr::read_unaligned((p + OUT_DEMAND) as *const f64);
    if v.is_finite() && v > 0.0 { Some(v) } else { None }
}

const STATUS_REF: usize = 2;   // 팀 내 위상 기준 = 주전(General) · 0 핵심 1 주요 2 주전 3 후보 4 유망주 (재계약 창 실측 2026-12-09)

#[allow(clippy::too_many_arguments)]
unsafe fn compute(c: &Cfg, tr: DemandFn, out: usize, db: usize, market: usize, ath: usize, team: usize, st: usize, yrs: usize) -> Option<Calc> {
    if !ptr_ok(out) || !ptr_ok(ath) || !ptr_ok(market) { return None; }
    let orig = rd_f64(out + OUT_DEMAND);
    if !orig.is_finite() || orig <= 0.0 { return None; }
    // 능력합
    let mut level = 0.0;
    for i in 0..8 {
        let v = rd_u64(ath + ATH_STATS + 8 * i);
        if v > 1000 { return None; }   // 오프셋 어긋남 방어
        level += v as f64;
    }
    let age = rd_u64(ath + ATH_AGE);
    if age > 80 { return None; }
    // 시세 M(L) = 게임 곡선 × P
    let base = curve(market, level);
    if !base.is_finite() || base <= 0.0 { return None; }
    // 성장 할증 = (1년 뒤 시세 / 지금 시세 − 1) × growth_half, 상한
    let g = growth_per_year(c, age);
    let growth = if g > 0.0 {
        let nxt = curve(market, level + g);
        if nxt.is_finite() && nxt > base { ((nxt / base - 1.0) * c.growth_half).min(c.growth_cap) } else { 0.0 }
    } else { 0.0 };
    // 실적 할증
    let year = if ptr_ok(db) { (core::ptr::read_unaligned((db + DB_TODAY) as *const i32) >> 13) as i32 } else { 0 };
    let (perf, awards) = if c.perf_enabled { let (p, n) = perf::premium(c, ath, year); (p.min(c.perf_cap), n) } else { (0.0, 0) };
    let star = perf >= c.star_perf && perf > 0.0;
    let cap = if star { c.total_cap_star } else { c.total_cap };
    // 바닐라 보정 (v0.5.0): 바닐라 자신의 나이·연수·위상 효과를 비율로 뽑는다
    //   V  = 실제 인자(orig) · V1 = 연수 1 · Vr = 연수 1 + 위상 주전
    //   fa = Vr / 시세(나이·시장 상황) · fy = V / V1(계약 기간) · fs = V1 / Vr(팀 내 위상)
    let (mut v1, mut vr, mut fa, mut fy, mut fs) = (orig, orig, 1.0, 1.0, 1.0);
    if c.follow_vanilla {
        let y1 = (yrs & !0xff) | 1;
        let sr = (st & !0xff) | STATUS_REF;
        v1 = if yrs & 0xff == 1 { orig } else { vanilla_alt(tr, db, market, ath, team, st, y1).unwrap_or(orig) };
        vr = if st & 0xff == STATUS_REF { v1 } else { vanilla_alt(tr, db, market, ath, team, sr, y1).unwrap_or(v1) };
        fa = vr / base; fy = orig / v1; fs = v1 / vr;
        if !(fa.is_finite() && fy.is_finite() && fs.is_finite()) { fa = 1.0; fy = 1.0; fs = 1.0; }
    }
    // 내려가는 쪽은 그대로(follow_*). 나이 성분의 올라가는 쪽은 follow_age_up 만큼 할증 상한 안에서,
    // 계약 기간·위상의 올라가는 쪽은 상한 밖에서 바닐라 그대로(v0.5.2 — 상한에 같이 잘리던 문제 정정)
    let down = fa.min(1.0).powf(c.follow_age) * fy.min(1.0).powf(c.follow_years) * fs.min(1.0).powf(c.follow_status);
    let up_terms = fy.max(1.0).powf(c.follow_years) * fs.max(1.0).powf(c.follow_status);
    let up = ((1.0 + growth + perf) * fa.max(1.0).powf(c.follow_age_up)).min(1.0 + cap) * up_terms;
    let mut new = base * c.market_scale * up * down;
    // 바닐라 상한 (v0.5.1): 바닐라보다 높게 부르지 않는다 — 수상 실적 할증만 예외
    if c.salary_only_lower {
        let lim = orig * c.market_scale * if c.perf_above_vanilla { 1.0 + perf } else { 1.0 };
        new = new.min(lim);
    }
    // 현재 연봉에 묶기 (사용자가 켠 하한·상한은 바닐라 상한보다 나중)
    let tag = rd_u64(ath + ATH_CONTRACT_TAG) as i64;
    let mut cur = 0.0;
    let mut kind = "fa";
    if tag != -1 {
        let w = rd_f64(ath + ATH_WEEKLY);
        if w.is_finite() && w > 0.0 { cur = w * 52.0; }
        let cteam = rd_u64(ath + ATH_CONTRACT_TEAM);
        let tid = if ptr_ok(team) { rd_u64(team + TEAM_ID) } else { u64::MAX };
        if cur >= FLOOR {
            if cteam == tid {
                kind = "renew";
                new = new.max(cur * c.renew_min);
                if c.renew_max > 0.0 { new = new.min(cur * c.renew_max); }
            } else {
                kind = "poach";
                new = new.max(cur * c.poach_min);
                if c.poach_max > 0.0 { new = new.min(cur * c.poach_max); }
            }
        } else { kind = if cteam == tid { "renew0" } else { "poach0" }; }
    }
    let new = new.max(FLOOR);
    if !new.is_finite() { return None; }
    Some(Calc { orig, new, level, age, base, growth, perf, awards, cur, kind, v1, vr, fa, fy, fs })
}

// 표본 로그: 종류별(renew·poach·fa·기타)·수상 보유 각각 log_samples 개까지
static SAMPLE_N: [AtomicU64; 5] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
fn sample_slot(k: &Calc) -> usize {
    if k.awards > 0 { return 4; }
    match k.kind { "renew" => 0, "poach" => 1, "fa" => 2, _ => 3 }
}

unsafe extern "win64" fn detour(out: usize, db: usize, market: usize, ath: usize, team: usize, st: usize, yrs: usize) -> usize {
    let tr: DemandFn = core::mem::transmute(TRAMP.load(Ordering::Relaxed));
    let r = tr(out, db, market, ath, team, st, yrs);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(c) = CFG.get() else { return; };
        let n = N_CALL.fetch_add(1, Ordering::Relaxed);
        match compute(c, tr, out, db, market, ath, team, st, yrs) {
            None => { N_SKIP.fetch_add(1, Ordering::Relaxed); }
            Some(k) => {
                if !c.dry_run { core::ptr::write_unaligned((out + OUT_DEMAND) as *mut f64, k.new); }
                N_SET.fetch_add(1, Ordering::Relaxed);
                if k.new > k.orig { N_UP.fetch_add(1, Ordering::Relaxed); } else if k.new < k.orig { N_DOWN.fetch_add(1, Ordering::Relaxed); }
                let ratio = (k.new / k.orig * 1000.0).clamp(0.0, 1.0e9) as u64;
                SUM_RATIO_MILLI.fetch_add(ratio, Ordering::Relaxed);
                let slot = sample_slot(&k);
                if SAMPLE_N[slot].fetch_add(1, Ordering::Relaxed) < c.log_samples {
                    let id = rd_u64(ath + ATH_ID);
                    log(&format!("[표본 {}] 선수id={} 나이={} 능력합={} 상태={} 지위={} 연수={} | 시세={:.2}억 성장+{:.0}% 실적+{:.0}%(수상{}) 현재연봉={:.2}억 | 바닐라 1년={:.2} 1년·주전={:.2} → 나이×{:.2} 기간×{:.2} 위상×{:.2} | 바닐라={:.2}억 → 새={:.2}억 (×{:.2}){}\n",
                        n, id, k.age, k.level, k.kind, st & 0xff, yrs & 0xff, k.base / 1e8, k.growth * 100.0, k.perf * 100.0, k.awards,
                        k.cur / 1e8, k.v1 / 1e8, k.vr / 1e8, k.fa, k.fy, k.fs, k.orig / 1e8, k.new / 1e8, k.new / k.orig, if c.dry_run { " [dry_run]" } else { "" }));
                }
            }
        }
    }));
    r
}

// ───────────────────────────── 이적 기준가 B ─────────────────────────────

type BaseValueFn = unsafe extern "win64" fn(usize, usize, usize, usize) -> f64;
type MarketValueFn = unsafe extern "win64" fn(usize, f64) -> f64;
type DaysFn = unsafe extern "win64" fn(usize, usize) -> f64;

// 계약 잔여 일수 → 배율 (게임 표 RVA 0x4998d08(0.8.0 · 0.8.0b 0x479b930) 과 같은 값 · BASE_VALUE 가 B 에 곱함)
const CONTRACT_MULT: [(f64, f64); 6] = [(0.0, 0.05), (90.0, 0.40), (180.0, 0.54), (365.0, 0.82), (730.0, 0.94), (1460.0, 1.00)];
fn contract_mult(days: f64) -> f64 {
    let d = days.max(0.0);
    if d <= 0.0 { return 0.05; }
    for w in CONTRACT_MULT.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if d <= x1 { return y0 + (y1 - y0) * (d - x0) / (x1 - x0); }
    }
    1.0
}

unsafe fn market_value(market: usize, level: f64) -> f64 {
    let f = F_MARKET.load(Ordering::Relaxed);
    if f == 0 { return f64::NAN; }
    let mf: MarketValueFn = core::mem::transmute(f);
    mf(market, level.max(0.0))
}

unsafe fn level_age(ath: usize) -> Option<(f64, u64)> {
    let mut level = 0.0;
    for i in 0..8 {
        let v = rd_u64(ath + ATH_STATS + 8 * i);
        if v > 1000 { return None; }
        level += v as f64;
    }
    let age = rd_u64(ath + ATH_AGE);
    if age > 80 { return None; }
    Some((level, age))
}

struct FeeCalc { new: f64, level: f64, age: u64, now: f64, growth: f64, perf: f64, cm: f64 }

unsafe fn fee_compute(c: &Cfg, db: usize, market: usize, ath: usize, orig: f64) -> Option<FeeCalc> {
    if !ptr_ok(db) || !ptr_ok(market) || !ptr_ok(ath) { return None; }
    let (level, age) = level_age(ath)?;
    let now = market_value(market, level);
    if !now.is_finite() || now <= 0.0 { return None; }
    let g = growth_per_year(c, age);
    let growth = if g > 0.0 {
        let nxt = market_value(market, level + g);
        if nxt.is_finite() && nxt > now { ((nxt / now - 1.0) * c.fee_growth_half).min(c.fee_growth_cap) } else { 0.0 }
    } else { 0.0 };
    let year = (core::ptr::read_unaligned((db + DB_TODAY) as *const i32) >> 13) as i32;
    let perf = if c.perf_enabled { perf::premium(c, ath, year).0.min(c.perf_cap) } else { 0.0 };
    let star = perf >= c.star_perf && perf > 0.0;
    let prem = (growth + perf).min(if star { c.fee_total_cap_star } else { c.fee_total_cap });
    let df = F_DAYS.load(Ordering::Relaxed);
    if df == 0 { return None; }
    let days: f64 = (core::mem::transmute::<usize, DaysFn>(df))(db, ath);
    let cm = if days.is_finite() { contract_mult(days) } else { return None; };
    let mut new = now * (1.0 + prem) * cm * c.fee_scale;
    if c.fee_only_lower { new = new.min(orig); }
    if !new.is_finite() || new < 0.0 { return None; }
    Some(FeeCalc { new, level, age, now, growth, perf, cm })
}

unsafe extern "win64" fn fee_detour(db: usize, market: usize, plan: usize, ath: usize) -> f64 {
    let tr: BaseValueFn = core::mem::transmute(F_TRAMP.load(Ordering::Relaxed));
    let orig = tr(db, market, plan, ath);
    if !orig.is_finite() || orig <= 0.0 { return orig; }   // +∞ = 거래 막힘 / 못 찾음 — 그대로
    let r = catch_unwind(AssertUnwindSafe(|| {
        let c = CFG.get()?;
        let n = F_CALL.fetch_add(1, Ordering::Relaxed);
        let k = fee_compute(c, db, market, ath, orig)?;
        F_SET.fetch_add(1, Ordering::Relaxed);
        if k.new < orig { F_DOWN.fetch_add(1, Ordering::Relaxed); }
        F_SUM_MILLI.fetch_add((k.new / orig * 1000.0).clamp(0.0, 1.0e9) as u64, Ordering::Relaxed);
        if n < c.log_samples {
            log(&format!("[이적 표본 {}] 선수id={} 나이={} 능력합={} | 지금 시장가={:.2}억 성장+{:.0}% 실적+{:.0}% 계약배율={:.2} | 바닐라 기준가={:.2}억 → 새={:.2}억 (×{:.2}){}\n",
                n, rd_u64(ath + ATH_ID), k.age, k.level, k.now / 1e8, k.growth * 100.0, k.perf * 100.0, k.cm,
                orig / 1e8, k.new / 1e8, k.new / orig, if c.dry_run { " [dry_run]" } else { "" }));
        }
        if c.dry_run { None } else { Some(k.new) }
    }));
    match r { Ok(Some(v)) => v, _ => orig }
}

// ───────────────────────────── 설치 ─────────────────────────────

unsafe fn alloc_near(target: usize, size: usize) -> usize {
    const MEM_CR: u32 = 0x1000 | 0x2000; const RWX: u32 = 0x40;
    let base = target & !0xFFFF;
    for step in 1..0x7F00usize {
        for d in [1i64, -1] {
            let addr = (base as i64 + d * (step as i64) * 0x10000) as usize;
            if addr < 0x10000 { continue; }
            let p = VirtualAlloc(addr, size, MEM_CR, RWX);
            if p != 0 {
                let dist = (p as i64) - (target as i64);
                if dist.abs() < 0x7000_0000 { return p; }
            }
        }
    }
    0
}

unsafe fn write_code(addr: usize, bytes: &[u8]) -> Result<(), String> {
    const RWX: u32 = 0x40;
    let mut old: u32 = 0;
    if VirtualProtect(addr, bytes.len(), RWX, &mut old) == 0 { return Err("VirtualProtect 실패".into()); }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len());
    VirtualProtect(addr, bytes.len(), old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), addr, bytes.len());
    let mut back = vec![0u8; bytes.len()];
    core::ptr::copy_nonoverlapping(addr as *const u8, back.as_mut_ptr(), bytes.len());
    if back != bytes { return Err(format!("쓰기 미반영 landed={:02x?}", back)); }
    Ok(())
}

fn movabs_jmp(tgt: u64) -> [u8; 12] {
    let mut j = [0u8; 12];
    j[0] = 0x48; j[1] = 0xb8; j[2..10].copy_from_slice(&tgt.to_le_bytes()); j[10] = 0xff; j[11] = 0xe0;
    j
}

/// 요구액 함수 입구 훅. 원본이면 12B 를 떼어 트램폴린에, 외부 훅(48 b8 … ff e0)이면 그 대상으로 체인.
unsafe fn install(base: usize) -> Result<String, String> {
    let curve_at = base.wrapping_add(RVA_CURVE);
    if !readable(curve_at, ORIG_CURVE.len()) { return Err("곡선 함수 읽기 불가".into()); }
    let cb = core::slice::from_raw_parts(curve_at as *const u8, ORIG_CURVE.len());
    if cb != ORIG_CURVE { return Err(format!("곡선 함수 바이트 불일치 {:02x?} (RVA stale?)", cb)); }
    let site = base.wrapping_add(RVA_DEMAND);
    CURVE.store(curve_at, Ordering::Relaxed);
    let d = detour as *const () as usize;
    let (page, how) = hook_entry(site, &ORIG_DEMAND, d, &TRAMP).map_err(|e| format!("요구액 함수: {}", e))?;
    Ok(format!("요구액 훅 @0x{:x} ({}) tramp=0x{:x}", site, how, page))
}

/// 함수 입구 훅 공용. 원본이면 입구 바이트(위치 무관 명령만)를 트램폴린에 옮기고, 외부 훅(48 b8 … ff e0)이면 그 대상으로 체인.
unsafe fn hook_entry(site: usize, orig: &[u8], detour: usize, tramp_slot: &AtomicUsize) -> Result<(usize, String), String> {
    let n = orig.len();
    if n < 12 { return Err("입구 길이 < 12".into()); }
    if !readable(site, n) { return Err("읽기 불가".into()); }
    let cur = core::slice::from_raw_parts(site as *const u8, n).to_vec();
    let page = alloc_near(site, 0x1000);
    if page == 0 { return Err("트램폴린 페이지 확보 실패".into()); }
    let mut t: Vec<u8> = Vec::new();
    let how;
    if cur == orig {
        t.extend_from_slice(orig);
        t.extend_from_slice(&movabs_jmp((site + n) as u64));
        how = "원본 입구".to_string();
    } else if cur[0] == 0x48 && cur[1] == 0xb8 && cur[10] == 0xff && cur[11] == 0xe0 {
        let ext = u64::from_le_bytes(cur[2..10].try_into().unwrap());
        t.extend_from_slice(&movabs_jmp(ext));
        how = format!("외부 훅 체인 → 0x{:x}", ext);
    } else {
        return Err(format!("입구 불일치 {:02x?} (RVA stale?)", cur));
    }
    core::ptr::copy_nonoverlapping(t.as_ptr(), page as *mut u8, t.len());
    FlushInstructionCache(GetCurrentProcess(), page, t.len());
    tramp_slot.store(page, Ordering::Relaxed);
    write_code(site, &movabs_jmp(detour as u64))?;
    Ok((page, how))
}

unsafe fn check_bytes(at: usize, orig: &[u8], what: &str) -> Result<(), String> {
    if !readable(at, orig.len()) { return Err(format!("{} 읽기 불가", what)); }
    let b = core::slice::from_raw_parts(at as *const u8, orig.len());
    if b != orig { return Err(format!("{} 바이트 불일치 {:02x?} (RVA stale?)", what, b)); }
    Ok(())
}

/// 이적 기준가 훅. 시장가·계약일수 함수 입구를 대조한 뒤 기준가 함수 입구에 건다.
unsafe fn install_fee(base: usize) -> Result<String, String> {
    let mv = base.wrapping_add(RVA_MARKET_VALUE);
    let dy = base.wrapping_add(RVA_CONTRACT_DAYS);
    check_bytes(mv, &ORIG_MARKET_VALUE, "시장가 함수")?;
    check_bytes(dy, &ORIG_CONTRACT_DAYS, "계약일수 함수")?;
    F_MARKET.store(mv, Ordering::Relaxed);
    F_DAYS.store(dy, Ordering::Relaxed);
    let site = base.wrapping_add(RVA_BASE_VALUE);
    let d = fee_detour as *const () as usize;
    let (page, how) = hook_entry(site, &ORIG_BASE_VALUE, d, &F_TRAMP).map_err(|e| format!("기준가 함수: {}", e))?;
    Ok(format!("이적 기준가 훅 @0x{:x} ({}) tramp=0x{:x}", site, how, page))
}

// ───────────────────────────── 진입 ─────────────────────────────

fn init(host: &StableHost) -> StableMod {
    let (cfg, notes) = load_config();
    log(&format!("\n[{}ms] === {} INIT (게임 {}) ===\n", now_ms(), MOD_ID, GAME_VER));
    for n in &notes { log(&format!("[cfg] {}\n", n)); }
    log(&format!("[cfg] 켬={} dry_run={} 물가배율={} | 성장 ×{} 상한 {} 연간능력 {:?} | 실적 {} 최근{}시즌 상한 {} 수상점수 {:?} 국제×{} | 합계상한 {} (스타 {} · 실적≥{}) | 재계약 ×{}~{} {} | 영입 ×{}~{}\n",
        cfg.enabled, cfg.dry_run, cfg.market_scale, cfg.growth_half, cfg.growth_cap, cfg.growth_per_year,
        cfg.perf_enabled, cfg.perf_years, cfg.perf_cap, cfg.award_points, cfg.award_tournament_mult, cfg.total_cap, cfg.total_cap_star, cfg.star_perf,
        cfg.renew_min, cfg.renew_max, "(0=상한없음)", cfg.poach_min, cfg.poach_max));
    log(&format!("[cfg] 바닐라 보정 켬={} 나이↓×{} 나이↑×{} 기간×{} 위상×{} | 바닐라 상한={} (실적 예외={})\n",
        cfg.follow_vanilla, cfg.follow_age, cfg.follow_age_up, cfg.follow_years, cfg.follow_status, cfg.salary_only_lower, cfg.perf_above_vanilla));
    log(&format!("[cfg] 연봉 켬={} | 호가 바닥 제거={} c={} 표본없음={} | 시장 배율 상한={} [{}, {}]\n",
        cfg.salary_enabled, cfg.spread_fix, cfg.spread_c, cfg.spread_default, cfg.mult_clamp, cfg.mult_min, cfg.mult_max));
    log(&format!("[perf] {}\n", perf::describe()));
    if !cfg.enabled {
        log("[selfcheck] 꺼짐(enabled=0) — 아무것도 걸지 않음\n");
        return StableMod::new(MOD_ID);
    }
    log(&format!("[cfg] 이적 기준가: 켬={} 내릴때만={} 배율={} | 성장 ×{} 상한 {} | 합계상한 {} (스타 {})\n",
        cfg.fee_enabled, cfg.fee_only_lower, cfg.fee_scale, cfg.fee_growth_half, cfg.fee_growth_cap, cfg.fee_total_cap, cfg.fee_total_cap_star));
    let fee_on = cfg.fee_enabled;
    let salary_on = cfg.salary_enabled;
    let mc = market_fix::MarketCfg {
        spread_fix: cfg.spread_fix, spread_c: cfg.spread_c, spread_default: cfg.spread_default,
        mult_clamp: cfg.mult_clamp, mult_min: cfg.mult_min, mult_max: cfg.mult_max,
    };
    let _ = CFG.set(cfg);
    let base = unsafe { GetModuleHandleW(core::ptr::null()) };
    let r = if !salary_on { Err("꺼짐(salary_enabled=0)".to_string()) }
            else if base == 0 { Err("exe base 없음".to_string()) }
            else { unsafe { install(base) } };
    match &r {
        Ok(m) => log(&format!("[selfcheck] 연봉 PASS — {}\n", m)),
        Err(e) if !salary_on => log(&format!("[selfcheck] 연봉 걸지 않음 — {}\n", e)),
        Err(e) => {
            log(&format!("[selfcheck] 연봉 FAIL — {} · 게임 버전이 {} 가 아니면 재핀 필요 · 바닐라 동작\n", e, GAME_VER));
            host.log(LogLevel::Warn, "tfm2_salary_rework: salary hook not installed");
        }
    }
    let rf = if !fee_on { Err("꺼짐(fee_enabled=0)".to_string()) }
             else if base == 0 { Err("exe base 없음".to_string()) }
             else { unsafe { install_fee(base) } };
    match &rf {
        Ok(m) => log(&format!("[selfcheck] 이적 PASS — {}\n", m)),
        Err(e) => {
            log(&format!("[selfcheck] 이적 걸지 않음 — {}\n", e));
            if fee_on { host.log(LogLevel::Warn, "tfm2_salary_rework: transfer value hook not installed"); }
        }
    }
    let (m_ok, m_total) = if base == 0 { (0, 0) } else { unsafe { market_fix::install(base, &mc) } };
    if m_total > 0 {
        log(&format!("[selfcheck] 시장 {} — {}/{} 지점\n", if m_ok == m_total { "PASS" } else { "부분" }, m_ok, m_total));
        if m_ok < m_total { host.log(LogLevel::Warn, "tfm2_salary_rework: some market patches skipped (see log)"); }
    }
    if r.is_ok() || rf.is_ok() || m_ok > 0 {
        std::thread::spawn(|| {
            let (mut last, mut flast, mut mlast) = (u64::MAX, u64::MAX, u64::MAX);
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                let calls = N_CALL.load(Ordering::Relaxed);
                if calls != 0 && calls != last {
                    last = calls;
                    let set = N_SET.load(Ordering::Relaxed).max(1);
                    log(&format!("[{}ms] 연봉 호출={} 재계산={} 건너뜀={} | 올림={} 내림={} | 바닐라 대비 평균 ×{:.2}\n",
                        now_ms(), calls, N_SET.load(Ordering::Relaxed), N_SKIP.load(Ordering::Relaxed),
                        N_UP.load(Ordering::Relaxed), N_DOWN.load(Ordering::Relaxed),
                        SUM_RATIO_MILLI.load(Ordering::Relaxed) as f64 / 1000.0 / set as f64));
                }
                let fc = F_CALL.load(Ordering::Relaxed);
                if fc != 0 && fc != flast {
                    flast = fc;
                    let fs = F_SET.load(Ordering::Relaxed);
                    log(&format!("[{}ms] 이적 기준가 호출={} 재계산={} 내림={} | 바닐라 대비 평균 ×{:.2}\n",
                        now_ms(), fc, fs, F_DOWN.load(Ordering::Relaxed),
                        F_SUM_MILLI.load(Ordering::Relaxed) as f64 / 1000.0 / fs.max(1) as f64));
                }
                if let Some(s) = unsafe { market_fix::stats_line(&mut mlast) } {
                    log(&format!("[{}ms] {}\n", now_ms(), s));
                }
            }
        });
    }
    host.log(LogLevel::Info, "tfm2_salary_rework (stable shell)");
    StableMod::new(MOD_ID)
}
declare_stable_mod!(init);
