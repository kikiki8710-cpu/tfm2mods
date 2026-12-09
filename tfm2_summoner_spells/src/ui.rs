//! 팀전술 화면: 「소환사 주문」 버튼 → 모달(선발 5명 × 풀다운 2개) · 오른쪽 선수 목록 초상화 옆 아이콘 2개.
//! 버튼·모달·풀다운 패턴 = tfm2_detail_tactics ui.rs (0.7.4 1호기 확인된 방식) · 풀다운 = ui_kit dropdown_stable.
use crate::{lang, picks, roster, spells};
use mod_api_stable::StableClient;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
#[path = "../../ui_kit/dropdown_stable.rs"] mod dd;

const PARENT: &str = "main.contents.strategy";
const POP: &str = "main.ss_modal";
const LIST: &str = "main.ss_modal.choices";
const W: usize = 760;
const ROW_Y: usize = 120;
const ROW_H: usize = 64;
const DD_W: usize = 180;
const SLOT_X: [usize; 2] = [270, 520];
const ITEM_H: usize = 40;
/// 펼친 목록 높이 = 항목 수 × 칸. ⚠0.3.1 까지 `7` 고정이었다 — 0.8.0b 에 텔레포트(8번째)가 들어오며 그 칸이 목록 바탕 밖으로 나가
/// 클릭이 바탕 아래 「확인」으로 갔다(03 §19 · 12-10 고침).
const LIST_H: usize = ITEM_H * ITEMS.len();
/// 펼친 목록의 화면 사각형(열려 있을 때만) — 목록 아래 깔린 버튼(확인·취소·기본값·다른 풀다운)이 같은 클릭을 받지 않게 한다.
static LIST_RECT: Mutex<Option<(f32, f32, f32, f32)>> = Mutex::new(None);
/// ⚠열림 플래그는 보지 않는다 — 같은 프레임에 항목 핸들러가 먼저 돌아 목록을 닫아도 뒤이은 확인 핸들러가 막혀야 한다(사각형은 다음 tick 이 지운다).
fn over_list() -> bool {
    let r = *LIST_RECT.lock().unwrap_or_else(|e| e.into_inner());
    match (r, dd::cursor_ui()) { (Some(r), Some(p)) => dd::inside(r, p), _ => false }
}

/// draft[포지션] = (이번 세트 챔피언(스왑 때 기억) · 주문 두 개)
struct Editor { open: bool, draft: Vec<(Option<String>, [u8; 2])>, dropdown: Option<(usize, usize)>, dirty: bool }
static EDIT: Mutex<Editor> = Mutex::new(Editor { open: false, draft: Vec::new(), dropdown: None, dirty: true });
static DD_OPEN: AtomicBool = AtomicBool::new(false);
static FIRED: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
static LANG_GEN: Mutex<(u64, u64)> = Mutex::new((u64::MAX, u64::MAX)); // (전술 버튼, 모달)에 마지막으로 쓴 언어 세대
const HINT_KO: &str = "포지션·챔피언 조합마다 저장됩니다. 다음에 같은 포지션에서 같은 챔피언을 쓰면 자동으로 이 주문이 들어갑니다(세이브와 무관).";
const HINT_EN: &str = "Saved per position + champion. Next time this position plays this champion, these spells are used automatically (any save).";
const NOCHAMP_KO: &str = "이번 세트 챔피언을 아직 모릅니다(밴픽 스왑 단계를 거친 뒤 전술 화면에서 열 것). 지금은 포지션 기본값만 보입니다.";
const NOCHAMP_EN: &str = "This set's champions aren't known yet (open this on the tactics screen after the pick/ban swap phase). Showing position defaults only.";
const ITEMS: [&str; 8] = ["s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7"];

fn text(ctx: &mut StableClient<'_>, p: &str, s: &str) { if ctx.ui_text(p).as_deref() != Some(s) { ctx.ui_set_text(p, s); } }
fn button(id: &str, x: usize, y: usize, w: usize, label: &str) -> String {
    format!("#{id}:color_icon_button {{ @\"asset/base/style/main#tertiary_button\"; x:{x}px; y:{y}px; width:{w}px; height:38px; #caption:label {{ ignore_event:true; width:100%; height:100%; text:\"{label}\"; font:\"asset/base/font/set/bold\"; size:16; align_x:Center; align_y:Center; }} }}\n")
}
fn label(id: &str, x: usize, y: usize, w: usize, h: usize, size: usize, s: &str) -> String {
    format!("#{id}:label {{ @\"asset/base/style/main#label\"; x:{x}px; y:{y}px; width:{w}px; height:{h}px; size:{size}; align_y:Center; text:\"{s}\"; }}\n")
}
fn image(id: &str, x: usize, y: usize, sz: usize, src: &str) -> String {
    format!("#{id}:image {{ ignore_event:true; x:{x}px; y:{y}px; width:{sz}px; height:{sz}px; source:\"{src}\"; }}\n")
}
/// 풀다운 목록(아이콘 + 이름) — dropdown_stable::list_source 에 아이콘 칸을 더한 것
fn list_source() -> String {
    let ih = ITEM_H;
    let mut s = format!("#choices:color {{ visible:false; x:0px; y:0px; width:{DD_W}px; height:{LIST_H}px; color:#4a4c56ff; stroke:1; back_color:#1d1f2cff; rounding:Uniform{{rounding:8;}} padding:{{left:0px;right:0px;top:0px;bottom:0px;}} child_type:TopToBottom{{spacing:0px;}}\n");
    for (k, iid) in ITEMS.iter().enumerate() {
        s += &format!("  #{iid}:color_icon_button {{ width:{DD_W}px; height:{ih}px; btn:{{color:#00000000; stroke:0; back_color:#00000000; rounding:Uniform{{rounding:8;}}}} hover_sound:\"asset/base/sound/sfx/UI_mouse_hover\"; click_sound:\"asset/base/sound/sfx/UI_mouse_click\";\n");
        s += &format!("    #ico:image {{ ignore_event:true; x:10px; y:6px; width:28px; height:28px; source:\"{}\"; }}\n", spells::icon(k as u8));
        s += &format!("    #label:label {{ ignore_event:true; x:46px; y:0px; width:{}px; height:{ih}px; font:\"asset/base/font/set/regular\"; size:16; color:{}; align_y:Center; text:\"{}\"; }}\n", DD_W - 46 - 30, dd::COL_ITEM, spells::name(k as u8));
        s += "    #check:image { ignore_event:true; visible:false; anchor_x:1; pivot_x:1; x:-14px; anchor_y:0.5; pivot_y:0.5; width:14px; height:10px; source:\"asset/base/ui/icons/check\"; color:#a5a5abff; }\n  }\n";
    }
    s + "}\n"
}
fn source() -> String {
    let h = ROW_Y + ROW_H * 5 + 80 + ITEM_H; // +한 칸(12-10): 둘째 줄 목록도 아래로 다 펼쳐지게
    // ⚠바탕에 z 를 주면 자식(z 없음)이 바탕 아래에 그려져 내용이 안 보인다(12-02 1호기 실측) — 상세전술 모달처럼 z 없이
    let mut s = format!("ss_modal:color {{ width:{W}px; height:{h}px; anchor_x:0.5; pivot_x:0.5; anchor_y:0.5; pivot_y:0.5; visible:false; color:#161721ff; rounding:Uniform{{rounding:12;}}\n");
    s += &label("title", 30, 18, 600, 42, 26, ""); // 글자는 tick 에서(언어 — lang.rs)
    s += &label("hint", 30, 62, 700, 44, 15, "");
    for r in 0..5 {
        let y = ROW_Y + r * ROW_H;
        s += &format!("#sep{r}:color {{ ignore_event:true; x:30px; y:{y}px; width:{}px; height:1px; color:#3a3e52ff; }}\n", W - 60);
        s += &label(&format!("name{r}"), 30, y + 12, 220, 40, 18, "");
        for k in 0..2 {
            s += &image(&format!("i{r}_{k}"), SLOT_X[k], y + 14, 36, &spells::icon(0));
            s += &dd::button_source(&format!("d{r}_{k}"), (SLOT_X[k] + 44) as i32, (y + 13) as i32, DD_W as i32, 38, "", 16);
        }
    }
    let by = ROW_Y + ROW_H * 5 + 22 + ITEM_H;
    s += &button("reset", 30, by, 200, "");
    s += &button("cancel", W - 30 - 2 * 160 - 12, by, 160, "");
    s += &button("ok", W - 30 - 160, by, 160, "");
    s += &list_source(); // 마지막 자식 = 다른 노드 위에 그려진다
    s + "}\n"
}
fn register(ctx: &mut StableClient<'_>, id: &str, f: impl Fn() + Send + Sync + 'static) {
    let key = format!("{POP}.{id}");
    let k2 = key.clone();
    ctx.ui_register_click(&key, "", move |_| {
        let frame = crate::FRAME.load(Relaxed);
        { let mut g = FIRED.lock().unwrap_or_else(|e| e.into_inner()); let m = g.get_or_insert_with(Default::default); if m.get(&k2) == Some(&frame) { return; } m.insert(k2.clone(), frame); }
        f();
    });
}
fn close_dd(e: &mut Editor) { e.dropdown = None; DD_OPEN.store(false, Relaxed); }
fn register_popup(ctx: &mut StableClient<'_>) {
    register(ctx, "cancel", || { if over_list() { return; } let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner()); close_dd(&mut e); e.open = false; });
    register(ctx, "ok", || {
        if over_list() { return; } // 목록 항목을 누른 클릭이 아래 깔린 확인으로도 가지 않게(03 §19)
        let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
        if !e.open { return; }
        for (r, (ch, s)) in e.draft.iter().enumerate() { if let Some(c) = ch { picks::set(r, c, *s); } }
        crate::log(&format!("확인: {:?} → 표 {}개", e.draft, picks::count()));
        close_dd(&mut e); e.open = false;
    });
    register(ctx, "reset", || { if over_list() { return; } let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner()); close_dd(&mut e); for (r, d) in e.draft.iter_mut().enumerate() { if d.0.is_some() { d.1 = picks::default_for(r); } } e.dirty = true; });
    for r in 0..5 { for k in 0..2 {
        register(ctx, &format!("d{r}_{k}"), move || {
            if over_list() { return; } // 목록이 덮은 다른 풀다운(또는 자기 버튼)은 무시 — 항목 클릭이 이긴다
            let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
            if !e.open || r >= e.draft.len() || e.draft[r].0.is_none() { return; } // 챔피언을 모르면 저장할 곳이 없다
            if e.dropdown == Some((r, k)) && DD_OPEN.load(Relaxed) { close_dd(&mut e); } else { e.dropdown = Some((r, k)); DD_OPEN.store(true, Relaxed); }
            e.dirty = true;
        });
    } }
    for (i, iid) in ITEMS.iter().enumerate() {
        register(ctx, &format!("choices.{iid}"), move || {
            let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
            let Some((r, k)) = e.dropdown else { return };
            if !e.open || !DD_OPEN.load(Relaxed) || r >= e.draft.len() { return; }
            let s = &mut e.draft[r].1;
            let i = i as u8;
            if s[1 - k] == i { s[1 - k] = s[k]; } // 같은 주문 두 개 금지 → 서로 바꾼다
            s[k] = i;
            close_dd(&mut e); e.dirty = true;
        });
    }
}
pub fn tick(ctx: &mut StableClient<'_>, frame: u64) {
    if !ctx.ui_exists(PARENT) { leave(); if ctx.ui_exists(POP) { ctx.ui_set_visible(POP, false); } return; }
    let entry = format!("{PARENT}.ss_open");
    if !ctx.ui_exists(&entry) {
        let src = button("ss_open", 940, 15, 200, "").replacen('#', "", 1);
        if ctx.ui_spawn_source(PARENT, &src) {
            crate::log("전술 화면 버튼 생성"); LANG_GEN.lock().unwrap_or_else(|e| e.into_inner()).0 = u64::MAX;
            ctx.ui_register_click(&entry, "", move |_| {
                let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
                if e.open { return; }
                close_dd(&mut e); dd::reset_cache();
                let l = picks::live();
                e.draft = (0..5).map(|p| { let c = l.champs[p].clone(); let s = picks::lookup(p, c.as_deref()).0; (c, s) }).collect();
                e.open = true; e.dirty = true;
            });
        }
    }
    { let g = lang::gen(); let mut lg = LANG_GEN.lock().unwrap_or_else(|e| e.into_inner()); if lg.0 != g && ctx.ui_exists(&entry) { text(ctx, &format!("{entry}.caption"), lang::t("소환사 주문", "Summoner Spells")); lg.0 = g; } }
    row_icons(ctx, frame);
    let open = EDIT.lock().unwrap_or_else(|e| e.into_inner()).open;
    if open && !ctx.ui_exists(POP) { if !ctx.ui_spawn_source("main", &source()) { crate::log("모달 생성 실패"); return; } register_popup(ctx); crate::log("모달 생성"); LANG_GEN.lock().unwrap_or_else(|e| e.into_inner()).1 = u64::MAX; }
    if ctx.ui_exists(POP) && ctx.ui_visible(POP) != Some(open) { ctx.ui_set_visible(POP, open); }
    if !open { *LIST_RECT.lock().unwrap_or_else(|e| e.into_inner()) = None; return; }
    let st = roster::starters();
    let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
    // 열린 풀다운: 목록을 그 버튼 아래로
    if let Some((r, k)) = e.dropdown {
        let btn = format!("{POP}.d{r}_{k}");
        match (ctx.ui_node_rect(&btn), ctx.ui_node_rect(POP)) {
            (Some((bx, by, _, bh)), Some((mx, my, _, mh))) => {
                // 아래 → 안 되면 위 → 둘 다 모달 밖이면 모달 안으로 붙인다(모달 밖 자식은 그려져도 클릭이 안 닿는다 — 03 §19)
                let lh = LIST_H as f32; let below = by - my + bh + 2.0; let above = by - my - lh - 2.0;
                let ly = if below + lh <= mh { below } else if above >= 0.0 { above } else { (mh - lh).max(0.0) };
                ctx.ui_set_properties(LIST, &format!("x:{}px; y:{}px;", (bx - mx) as i32, ly as i32));
                let sel = e.draft.get(r).map(|d| d.1[k] as usize).unwrap_or(usize::MAX);
                let edge = dd::click_edge();
                dd::tick(ctx, &btn, LIST, &ITEMS, &DD_OPEN, sel, spells::name(sel as u8), edge);
                if !DD_OPEN.load(Relaxed) { e.dropdown = None; e.dirty = true; }
                *LIST_RECT.lock().unwrap_or_else(|e| e.into_inner()) = Some((bx, ly + my, DD_W as f32, lh));
            }
            _ => close_dd(&mut e),
        }
    } else { *LIST_RECT.lock().unwrap_or_else(|e| e.into_inner()) = None; let _ = dd::click_edge(); if ctx.ui_visible(LIST) == Some(true) { ctx.ui_set_visible(LIST, false); } }
    // 언어(lang.rs): 고정 문구는 언어가 바뀌었거나 모달을 새로 만들었을 때만 다시 쓴다
    { let g = lang::gen(); let mut lg = LANG_GEN.lock().unwrap_or_else(|e| e.into_inner()); if lg.1 != g {
        text(ctx, &format!("{POP}.title"), lang::t("소환사 주문", "Summoner Spells"));
        text(ctx, &format!("{POP}.hint"), lang::t(HINT_KO, HINT_EN));
        text(ctx, &format!("{POP}.reset.caption"), lang::t("포지션 기본값", "Position defaults"));
        let (c, o) = (lang::cancel(ctx), lang::ok(ctx));
        text(ctx, &format!("{POP}.cancel.caption"), &c); text(ctx, &format!("{POP}.ok.caption"), &o);
        for (k, iid) in ITEMS.iter().enumerate() { text(ctx, &format!("{LIST}.{iid}.label"), spells::name(k as u8)); }
        lg.1 = g; e.dirty = true; } }
    if !e.dirty && frame % 60 != 0 { return; }
    e.dirty = false;
    for r in 0..5 {
        let show = r < e.draft.len();
        for id in [format!("name{r}"), format!("i{r}_0"), format!("i{r}_1"), format!("d{r}_0"), format!("d{r}_1")] {
            let p = format!("{POP}.{id}"); if ctx.ui_visible(&p) != Some(show) { ctx.ui_set_visible(&p, show); }
        }
        if !show { continue; }
        let nm = st.get(r).map(|x| x.1.clone()).unwrap_or_default();
        let ch = match e.draft[r].0.clone() { Some(c) => lang::champ(ctx, &c), None => lang::t("(챔피언 모름 · 기본값)", "(champion unknown · default)").into() };
        let ln = lang::lane(ctx, r);
        text(ctx, &format!("{POP}.name{r}"), &format!("{ln} · {nm} · {ch}"));
        for k in 0..2 {
            let s = e.draft[r].1[k];
            text(ctx, &format!("{POP}.d{r}_{k}.label"), spells::name(s));
            ctx.ui_set_properties(&format!("{POP}.i{r}_{k}"), &format!("source:\"{}\";", spells::icon(s)));
        }
    }
    text(ctx, &format!("{POP}.hint"), if e.draft.iter().all(|d| d.0.is_none()) { lang::t(NOCHAMP_KO, NOCHAMP_EN) } else { lang::t(HINT_KO, HINT_EN) });
}
// 오른쪽 「매치업」 목록: 팀전술 화면 sub4.matchup.<포지션>.<blue|red> (0.7.4 1호기 덤프 12-02 · 칸 203×42 = 포지션 아이콘 32 · 막대 5 · 초상화 40 · 이름)
// 내 팀 쪽(blue/red)은 칸의 이름 글자가 선발 이름과 같은지로 고른다. 아이콘 2개 = 초상화 바로 오른쪽 세로 · 이름은 그만큼 오른쪽으로 민다.
const MATCHUP: &str = "main.contents.strategy.sub4.matchup";
const LANES: [&str; 5] = ["top", "jungle", "mid", "bottom", "support"];
static ROW_SRC: Mutex<[[u8; 2]; 5]> = Mutex::new([[255; 2]; 5]);
static ROW_X: Mutex<[f32; 5]> = Mutex::new([0.0; 5]); // 아이콘 칸에 지금 준 x(가로 배치 보정값)
fn row_icons(ctx: &mut StableClient<'_>, frame: u64) {
    if frame % 15 != 0 { return; }
    let st = roster::starters();
    for (r, lane) in LANES.iter().enumerate() {
        let Some((_aid, nm)) = st.get(r) else { continue };
        let side = ["blue", "red"].into_iter().find(|sd| ctx.ui_text(&format!("{MATCHUP}.{lane}.{sd}.name")).as_deref() == Some(nm.as_str()));
        let Some(side) = side else { continue };
        crate::MY_SIDE.store(if side == "blue" { 0 } else { 1 }, Relaxed);
        let cell = format!("{MATCHUP}.{lane}.{side}");
        let s = picks::current(r);
        let box_ = format!("{cell}.ss_ic");
        // ⚠칸은 가로 자동 배치(1호기 12-02 실측) — x 는 "앞 노드(이름) 뒤로부터의 거리"라, 넣은 뒤 실제 위치를 읽어 칸 오른쪽 끝 고정 열로 보정한다
        let sz = 19;
        let Some((cx, _, cw, ch)) = ctx.ui_node_rect(&cell) else { continue };
        let want_x = cx + cw - sz as f32 - 4.0;
        if !ctx.ui_exists(&box_) {
            let y0 = ((ch as i32) - 2 * sz - 2) / 2;
            let src = format!("ss_ic:empty {{ ignore_event:true; x:0px; y:{y0}px; width:{sz}px; height:{}px;\n  #a:image {{ ignore_event:true; x:0px; y:0px; width:{sz}px; height:{sz}px; source:\"{}\"; }}\n  #b:image {{ ignore_event:true; x:0px; y:{}px; width:{sz}px; height:{sz}px; source:\"{}\"; }}\n}}\n", 2 * sz + 2, spells::icon(s[0]), sz + 2, spells::icon(s[1]));
            if ctx.ui_spawn_source(&cell, &src) { crate::log(&format!("매치업 아이콘 {lane}.{side} 생성 (칸 {cx},{cw})")); }
            ROW_X.lock().unwrap_or_else(|e| e.into_inner())[r] = 0.0; // 새로 넣은 칸은 x:0 부터 보정
            ROW_SRC.lock().unwrap_or_else(|e| e.into_inner())[r] = s;
            continue;
        }
        if let Some((bx, _, _, _)) = ctx.ui_node_rect(&box_) {
            let cur = ROW_X.lock().unwrap_or_else(|e| e.into_inner())[r];
            if (bx - want_x).abs() > 0.5 { let nx = cur + (want_x - bx); ctx.ui_set_properties(&box_, &format!("x:{}px;", nx.round() as i32)); ROW_X.lock().unwrap_or_else(|e| e.into_inner())[r] = nx.round(); }
        }
        let mut g = ROW_SRC.lock().unwrap_or_else(|e| e.into_inner());
        if g[r] != s {
            ctx.ui_set_properties(&format!("{box_}.a"), &format!("source:\"{}\";", spells::icon(s[0])));
            ctx.ui_set_properties(&format!("{box_}.b"), &format!("source:\"{}\";", spells::icon(s[1])));
            g[r] = s;
        }
    }
}
pub fn leave() {
    let mut e = EDIT.lock().unwrap_or_else(|e| e.into_inner());
    close_dd(&mut e); dd::reset_cache(); e.open = false; e.dirty = true;
    *ROW_SRC.lock().unwrap_or_else(|e| e.into_inner()) = [[255; 2]; 5];
    *ROW_X.lock().unwrap_or_else(|e| e.into_inner()) = [0.0; 5];
}
