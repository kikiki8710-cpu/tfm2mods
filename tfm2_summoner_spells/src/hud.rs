//! 경기 화면: 선수 목록 각 줄(「Lv.7 bubble (F1)」) 의 사람 모양(카메라) 아이콘 **왼쪽**에 소환사 주문 아이콘 두 개(12-02 사용자 지시).
//!   · 일반 화면 = `ingame.center_data.camera_buttons.<포지션>` · 전체 화면 = `ingame.wide_data.camera_buttons.<포지션>`(0.7.4 1호기 덤프 12-02) — 줄마다 파랑·빨강 두 칸.
//!   · 칸 안에서 가장 오른쪽 자식 = 사람 아이콘으로 보고, 넣은 뒤 실제 위치를 읽어 그 왼쪽에 붙인다(가로 자동 배치일 수 있음 — 전술 화면 매치업 교훈).
//!   · 쓰고 나면 아이콘을 회색으로 + 남은 초(죽었을 때 초상화 카운트다운처럼). 남은 초 = 모드 경기 계산이 모은 「누가 몇 틱에 썼나」 + 화면 시계.
//!   · ~~왼쪽 위 구석 패널(ingame.ss_hud)~~ 폐기(12-02 사용자: 선수 목록 줄에).
//! 경기 화면 판정 = `ingame.header.game_time` 존재 · 경기마다 트리가 새로 만들어져 없으면 다시 스폰.
//! ⚠바탕(컨테이너)에 z 를 주면 자식에도 z 를 줘야 보인다(12-02 모달 교훈).
use crate::{matchhook, spells};
use mod_api_stable::StableClient;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;

const MODES: [&str; 2] = ["ingame.center_data.camera_buttons", "ingame.wide_data.camera_buttons"];
const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
const SZ: i32 = 24;
/// 칸 경로 → (지금 준 x·y, 화면에 쓴 주문 2개, 남은 초 2개)
static CELLS: Mutex<Option<HashMap<String, ((f32, f32), [u8; 2], [i64; 2])>>> = Mutex::new(None);
static DUMPED: AtomicU8 = AtomicU8::new(0);
fn idx(id: &str) -> u8 { spells::ALL.iter().position(|x| x.0 == id).unwrap_or(0) as u8 }
fn cd_of(id: &str) -> f64 {
    let c = crate::spcfg::c();
    match id { "flash" => c.cd_flash, "heal" => c.cd_heal, "barrier" => c.cd_barrier, "ignite" => c.cd_ignite, "exhaust" => c.cd_exhaust, "cleanse" => c.cd_cleanse, _ => c.cd_ghost }
}
fn walk(ctx: &StableClient<'_>, path: &str, depth: usize, out: &mut Vec<String>) {
    let kind = ctx.ui_runner_name(path).unwrap_or_default();
    let r = ctx.ui_node_rect(path).map(|(x, y, w, h)| format!("{x:.0},{y:.0} {w:.0}x{h:.0}")).unwrap_or_default();
    let t = if kind == "label" { ctx.ui_text(path).map(|t| format!(" \"{t}\"")).unwrap_or_default() } else { String::new() };
    out.push(format!("{}{path} [{kind}] {r}{t}", "  ".repeat(depth)));
    if depth >= 5 { return; }
    for c in ctx.ui_child_names(path) { walk(ctx, &format!("{path}.{c}"), depth + 1, out); }
}

pub fn tick(ctx: &mut StableClient<'_>, frame: u64) {
    if frame % 6 != 0 { return; }
    if !ctx.ui_exists("ingame.header.game_time") { return; }
    // 한 번씩: 두 화면의 첫 줄 구조를 로그로(전체 화면 쪽은 켰을 때 크기가 생긴다)
    for (m, bit) in MODES.iter().zip([1u8, 2]) {
        if DUMPED.load(Relaxed) & bit != 0 { continue; }
        let row = format!("{m}.top");
        if ctx.ui_node_rect(&row).map_or(true, |r| r.2 < 1.0) { continue; }
        DUMPED.fetch_or(bit, Relaxed);
        let mut out = vec![]; walk(ctx, &row, 0, &mut out);
        crate::log(&format!("== 선수 목록 줄 구조 {m}\n{}", out.join("\n")));
    }
    let tv = ctx.ui_text("ingame.header.game_time.value").or_else(|| ctx.ui_text("ingame.header.game_time"));
    let now = tv.and_then(|t| { let (m, s) = t.trim().split_once(':')?; Some((m.parse::<i64>().ok()? * 60 + s.parse::<i64>().ok()?) * matchhook::TPS as i64) });
    let Some((players, casts)) = matchhook::VIEW.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|v| (v.players.clone(), v.casts.clone())) else { return };
    let mut g = CELLS.lock().unwrap_or_else(|e| e.into_inner());
    let cells = g.get_or_insert_with(HashMap::new);
    for m in MODES {
        for (ln, lane) in LANES.iter().enumerate() {
            let row = format!("{m}.{lane}");
            let kids: Vec<String> = ctx.ui_child_names(&row).into_iter().filter(|c| !c.starts_with("ss_")).collect();
            for (side, name) in [(0u64, "blue"), (1, "red")] {
                // 칸 이름에 blue/red 가 들어 있다고 본다 — 아니면 순서(0 = 파랑 · 1 = 빨강)
                let Some(cell_name) = kids.iter().find(|c| c.contains(name)).or_else(|| kids.get(side as usize)) else { continue };
                let cell = format!("{row}.{cell_name}");
                let Some((cx, cy, cw, ch)) = ctx.ui_node_rect(&cell) else { continue };
                if cw < 1.0 { continue; } // 이 화면 방식이 아님(숨김)
                // 이 칸의 선수(경기 계산 쪽: 같은 팀·같은 포지션)
                let Some((pi, (_, _, sl))) = players.iter().enumerate().find(|(_, (tm, l, _))| *tm == side && *l as usize == ln) else { continue };
                if sl.len() != 2 { continue; }
                let sp = [idx(&sl[0]), idx(&sl[1])];
                let rem = |k: usize| -> i64 {
                    let Some(now) = now else { return 0 };
                    let last = casts.iter().filter(|(i, s, tk)| *i == pi && *s == sl[k] && (*tk as i64) <= now).map(|c| c.2 as i64).max();
                    let cd = crate::spcfg::tk(cd_of(&sl[k]), matchhook::TPS) as i64;
                    last.map_or(0, |t| ((t + cd - now).max(0) + 59) / 60)
                };
                let want = [rem(0), rem(1)];
                // 사람(카메라) 아이콘 = 칸 안에서 가장 오른쪽 자식
                let anchor = ctx.ui_child_names(&cell).into_iter().filter(|c| !c.starts_with("ss_"))
                    .filter_map(|c| ctx.ui_node_rect(&format!("{cell}.{c}")).filter(|r| r.2 > 0.0))
                    .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let (ax, ay, _, ah) = anchor.unwrap_or((cx + cw, cy, 0.0, ch));
                let want_x = ax - 6.0 - (2 * SZ + 4) as f32;
                let want_y = ay + ah / 2.0 - SZ as f32 / 2.0;
                let bx = format!("{cell}.ss_sp");
                if !ctx.ui_exists(&bx) {
                    let mut s = format!("ss_sp:empty {{ ignore_event:true; x:0px; y:0px; width:{}px; height:{SZ}px;\n", 2 * SZ + 4); // 12-02 z 없음: z:300 이면 게임 설명 창(챔피언·아이템·능력치) 위로 올라왔다
                    for k in 0..2 {
                        let x = k as i32 * (SZ + 4);
                        s += &format!("  #i{k}:image {{ ignore_event:true; x:{x}px; y:0px; width:{SZ}px; height:{SZ}px; source:\"{}\"; }}\n", spells::icon(sp[k]));
                        s += &format!("  #t{k}:label {{ @\"asset/base/style/main#bold_label\"; ignore_event:true; x:{x}px; y:0px; width:{SZ}px; height:{SZ}px; size:14; align_x:Center; align_y:Center; text:\"\"; }}\n");
                    }
                    s += "}\n";
                    if !ctx.ui_spawn_source(&cell, &s) { continue; }
                    cells.insert(cell.clone(), ((0.0, 0.0), sp, [0; 2]));
                    continue; // 다음 틱에 실제 위치를 읽어 맞춘다
                }
                let e = cells.entry(cell.clone()).or_insert(((0.0, 0.0), [255; 2], [-1; 2]));
                // 위치 보정: 지금 위치와 원하는 위치의 차이만큼 x·y 를 옮긴다(가로 자동 배치여도 수렴)
                if let Some((nx, ny, _, _)) = ctx.ui_node_rect(&bx) {
                    if (nx - want_x).abs() > 0.5 || (ny - want_y).abs() > 0.5 {
                        e.0 .0 += want_x - nx; e.0 .1 += want_y - ny;
                        ctx.ui_set_properties(&bx, &format!("x:{}px; y:{}px;", e.0 .0.round() as i32, e.0 .1.round() as i32));
                    }
                }
                for k in 0..2 {
                    if e.1[k] != sp[k] { ctx.ui_set_properties(&format!("{bx}.i{k}"), &format!("source:\"{}\";", spells::icon(sp[k]))); }
                    if e.2[k] != want[k] {
                        ctx.ui_set_text(&format!("{bx}.t{k}"), &if want[k] > 0 { want[k].to_string() } else { String::new() });
                        ctx.ui_set_properties(&format!("{bx}.i{k}"), if want[k] > 0 { "color:#5a5a5aff;" } else { "color:#ffffffff;" });
                    }
                }
                e.1 = sp; e.2 = want;
            }
        }
    }
}
pub fn leave() { *CELLS.lock().unwrap_or_else(|e| e.into_inner()) = None; DUMPED.store(0, Relaxed); *matchhook::VIEW.lock().unwrap_or_else(|e| e.into_inner()) = None; }
