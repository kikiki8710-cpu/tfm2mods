//! ★v0.2.6(12-03) 「순위」 화면 플레이오프 대진표.
//! 게임 대진표(rank.ui `league_playoff` 8칸 · `league_tournament` 5칸)는 원래 리그 형식의 고정 칸이라 커스텀 대진을
//! 그리지 못한다(DC 제보 12-03 · 지식베이스 조회 rank.ui 0.7.1). 모드가 바꾼 리그의 현재 시즌을 보고 있으면
//! 게임 대진표를 숨기고 같은 자리에 모드가 직접 그린다(칸·색·글꼴은 게임 것을 따름).
//! 서버 진행 콜백이 `View` 를 만들어 브리지에 올리고(season::bracket_views), 클라이언트가 매 프레임 그린다.

use mod_api_stable::StableClient;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// 대진표 한 칸의 한 자리
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Side {
    /// 정해진 팀(이름·로고는 클라이언트가 채움)
    pub team: Option<usize>,
    /// 팀이 아직 없을 때 보일 문구(「3경기 승자」·「정규 2위」…)
    pub caption: String,
    /// 끝난 경기의 세트 점수
    pub score: Option<u8>,
    pub won: bool,
    /// Team 레코드의 logo 값(ui_set_team_logo 에 그대로)
    pub logo: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Game {
    /// 칸 위 문구(「5경기」·「결승전」)
    pub label: String,
    pub sides: [Side; 2],
    /// 각 자리가 받는 앞 경기(`View::games` 인덱스) — 연결선
    pub feeds: [Option<usize>; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Column {
    pub title: String,
    /// `View::games` 인덱스(위에서 아래 순서는 layout 이 정함)
    pub games: Vec<usize>,
}

/// 한 리그 시즌의 대진표. competition = LeagueCompetition id(순위 화면 선택 항목과 맞춰 볼 키).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct View {
    pub competition: usize,
    pub games: Vec<Game>,
    pub columns: Vec<Column>,
}

// ───────────── 배치(순수 계산 · 단위 검증) ─────────────

pub const AREA_W: i32 = 1600;
pub const HEADER_H: i32 = 56;
pub const DATA_H: i32 = 860;
const LABEL_H: i32 = 22;
const FULL_BOX_W: i32 = 327;
const FULL_BOX_H: i32 = 107;

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub box_w: i32,
    pub box_h: i32,
    /// 열마다 x
    pub column_x: Vec<i32>,
    /// 경기마다 (x, 칸 위쪽 y) — data 영역 기준
    pub boxes: Vec<(i32, i32)>,
}

pub fn layout(view: &View) -> Layout {
    let n = view.columns.len().max(1) as i32;
    let box_w = FULL_BOX_W.min(AREA_W / n - 24).max(150);
    let column_x: Vec<i32> = (0..n)
        .map(|i| if n == 1 { (AREA_W - box_w) / 2 } else { i * (AREA_W - box_w) / (n - 1) })
        .collect();
    let most = view.columns.iter().map(|c| c.games.len()).max().unwrap_or(1).max(1) as i32;
    let slot = DATA_H / most;
    let box_h = FULL_BOX_H.min(slot - LABEL_H - 10).max(44);
    let pitch = LABEL_H + box_h + 10;
    let mut boxes = vec![(0, 0); view.games.len()];
    let mut centre = vec![None::<i32>; view.games.len()];
    for (c, column) in view.columns.iter().enumerate() {
        let count = column.games.len() as i32;
        // 앞 경기에서 넘어오는 칸은 넘겨주는 칸들의 가운데에, 나머지는 열 안에 고르게
        let mut wanted: Vec<(i32, usize)> = column
            .games
            .iter()
            .enumerate()
            .map(|(k, &g)| {
                let even = DATA_H * (2 * k as i32 + 1) / (2 * count.max(1));
                let fed: Vec<i32> = view.games[g].feeds.iter().flatten().filter_map(|&f| centre[f]).collect();
                let want = if fed.is_empty() { even } else { fed.iter().sum::<i32>() / fed.len() as i32 };
                (want, g)
            })
            .collect();
        wanted.sort_by_key(|&(want, g)| (want, g));
        // 겹치지 않게 위에서부터 밀어 내리고, 아래로 넘치면 위로 당긴다
        let mut tops: Vec<i32> = vec![];
        let mut floor = 0;
        for &(want, _) in &wanted {
            // want = 칸(라벨 제외) 가운데
            let top = (want - LABEL_H - box_h / 2).max(floor);
            tops.push(top);
            floor = top + pitch;
        }
        let overflow = floor - 10 - DATA_H;
        if overflow > 0 {
            let lift = overflow.min(tops.first().copied().unwrap_or(0));
            tops.iter_mut().for_each(|t| *t -= lift);
            if floor - 10 - lift > DATA_H {
                // 그래도 넘치면 고르게
                tops = (0..count).map(|k| k * DATA_H / count.max(1)).collect();
            }
        }
        for (&(_, g), &top) in wanted.iter().zip(&tops) {
            boxes[g] = (column_x[c], top + LABEL_H);
            centre[g] = Some(top + LABEL_H + box_h / 2);
        }
    }
    Layout { box_w, box_h, column_x, boxes }
}

// ───────────── 클라이언트 그리기 ─────────────

const RANK: &str = "main.top.right.rank";
const ROOT_NAME: &str = "cpo_bracket";
const STOCK: [&str; 2] = ["league_playoff", "league_tournament"];
const LINE: &str = "#667085ff";
const WIN: &str = "#3ed2b6ff";

#[derive(Default)]
pub struct Overlay {
    key: Option<u64>,
    /// 숨긴 게임 대진표 노드(되돌릴 것)
    hidden: Vec<String>,
    last_target: Option<usize>,
    last_probe: String,
    /// 순위 화면을 보는 동안 프레임 수(주기적 새로 고침 요청)
    frames: u64,
}

fn root() -> String {
    format!("{RANK}.{ROOT_NAME}")
}

/// 지금 순위 화면이 보여 주는 리그 플레이오프의 LeagueCompetition id. 화면이 만들어질 때 게임이 넘긴 선택 항목(tag 1 = 리그 플레이오프)을
/// native 썽크가 적어 둔 것(RE 2026-12-03 순위화면). 탭·드롭다운 상태는 SDK 로 못 읽는다(탭 selectable 상태 없음).
fn shown(client: &StableClient<'_>) -> Option<usize> {
    if client.ui_visible(RANK) != Some(true) {
        return None;
    }
    // 게임은 리그 플레이오프를 그릴 때 정규시즌 표(`league`)를 숨긴다(RE create 0x354d466). 표가 보이면 정규시즌 화면 —
    // 저장 뒤처럼 썽크를 거치지 않고 화면이 바뀌어 기록한 선택이 낡은 경우를 거른다(메인 PC 12-03 실측).
    if client.ui_visible(&format!("{RANK}.league")) != Some(false) {
        return None;
    }
    match crate::native::rank_selection()? {
        (1, competition) => Some(competition),
        _ => None,
    }
}

fn hide_stock(client: &mut StableClient<'_>, overlay: &mut Overlay) {
    for name in STOCK {
        let path = format!("{RANK}.{name}");
        if client.ui_visible(&path) == Some(true) {
            client.ui_set_visible(&path, false);
            if !overlay.hidden.contains(&path) {
                overlay.hidden.push(path);
            }
        }
    }
}

fn clear(client: &mut StableClient<'_>, overlay: &mut Overlay, still_playoff: bool) {
    if client.ui_exists(&root()) {
        client.ui_remove_node(&root());
    }
    overlay.key = None;
    // 같은 플레이오프 화면에 머무는 동안(다른 지역·부로 바꿈)만 숨긴 게임 대진표를 되돌린다.
    // 정규 시즌으로 바꿨다면 게임이 스스로 가시성을 정한다.
    let hidden = std::mem::take(&mut overlay.hidden);
    if still_playoff {
        for path in hidden {
            if client.ui_exists(&path) {
                client.ui_set_visible(&path, true);
            }
        }
    }
}

fn label(id: &str, x: i32, y: i32, w: i32, h: i32, size: i32, color: &str, align: &str) -> String {
    format!(
        "#{id}:label {{ @\"asset/base/style/main#label\"; ignore_event:true; x:{x}px; y:{y}px; width:{w}px; height:{h}px;
         align_x:{align}; align_y:Center; color:{color}; size:{size}; text:\"\"; }}\n"
    )
}

fn line(id: &str, x: i32, y: i32, w: i32, h: i32) -> String {
    format!("#{id}:image {{ source:\"asset/base/sprite/white\"; ignore_event:true; x:{x}px; y:{y}px; width:{w}px; height:{h}px; color:{LINE}; }}\n")
}

fn source(view: &View, l: &Layout) -> String {
    let mut s = format!(
        "{ROOT_NAME}:color {{ x:0px; y:52px; width:{AREA_W}px; height:{}px; z:50; color:#161721ff;\n",
        HEADER_H + DATA_H
    );
    for (c, column) in view.columns.iter().enumerate() {
        let _ = column;
        s += &format!(
            "#h{c}:color {{ x:{}px; width:{}px; height:{HEADER_H}px; stroke:1; color:#4a4c56ff; back_color:#0f1016ff; rounding:Uniform {{ rounding:12; }}\n",
            l.column_x[c], l.box_w
        );
        s += &label("text", 0, 0, l.box_w, HEADER_H, 18, "#e8e8e8ff", "Center");
        s += "}\n";
    }
    s += &format!("#data:empty {{ y:{HEADER_H}px; width:{AREA_W}px; height:{DATA_H}px;\n");
    // 연결선(칸 아래에 깔리도록 먼저)
    let mut k = 0;
    for (g, game) in view.games.iter().enumerate() {
        let (tx, ty) = l.boxes[g];
        for (side, feed) in game.feeds.iter().enumerate() {
            let Some(f) = *feed else { continue };
            let (fx, fy) = l.boxes[f];
            if fx >= tx {
                continue;
            }
            let x1 = fx + l.box_w;
            let y1 = fy + l.box_h / 2;
            let y2 = ty + l.box_h / 4 + side as i32 * (l.box_h / 2);
            let xm = x1 + (tx - x1) / 2;
            s += &line(&format!("l{k}a"), x1, y1, xm - x1 + 1, 1);
            s += &line(&format!("l{k}b"), xm, y1.min(y2), 1, (y1 - y2).abs() + 1);
            s += &line(&format!("l{k}c"), xm, y2, tx - xm, 1);
            k += 1;
        }
    }
    let row = l.box_h / 2;
    // 좁은 칸(열이 많을 때)은 로고를 빼고 글자를 줄여 팀 이름이 한 줄에 들어가게 한다(MSI 8팀 더블 = 8열 → 칸 176px · 1차 인게임에서 이름이 두 줄로 꺾임)
    let wide = l.box_w >= 240;
    let logo = wide && row >= 34;
    let size = if wide && row >= 40 { 18 } else { 15 };
    let score_w = if wide { 40 } else { 28 };
    for (g, game) in view.games.iter().enumerate() {
        let (x, y) = l.boxes[g];
        s += &label(&format!("g{g}_label"), x, y - LABEL_H, l.box_w, 20, size, "#e8e8e8ff", "Left");
        s += &format!(
            "#g{g}:color {{ x:{x}px; y:{y}px; width:{}px; height:{}px; color:#1d1f2cff; rounding:Uniform {{ rounding:12; }}\n",
            l.box_w, l.box_h
        );
        for (t, side) in game.sides.iter().enumerate() {
            s += &format!("#t{t}:empty {{ y:{}px; width:{}px; height:{row}px;\n", t as i32 * row, l.box_w);
            let name_x = if logo && side.team.is_some() {
                s += "#logo_slot:color { width:40px; height:40px; x:10px; anchor_y:0.5; pivot_y:0.5; color:#161721ff; rounding:Uniform { rounding:8; }
                    #logo:image { width:32px; height:32px; anchor_x:0.5; pivot_x:0.5; anchor_y:0.5; pivot_y:0.5; ignore_event:true; source:\"asset/base/aseprite_resources/team_logo\"; } }\n";
                56
            } else {
                if wide { 10 } else { 8 }
            };
            let (align, name_w) = if side.team.is_some() { ("Left", l.box_w - name_x - score_w - 12) } else { ("Center", l.box_w - 20) };
            s += &label("name", name_x, 0, name_w, row, size, if side.team.is_some() { "#e8e8e8ff" } else { "#a1a1a1ff" }, align);
            if side.team.is_some() {
                s += &label("score", l.box_w - score_w - 8, 0, score_w, row, size, if side.won { WIN } else { "#e8e8e8ff" }, "Center");
            }
            s += "}\n";
        }
        s += &format!(
            "#divider:image {{ source:\"asset/base/sprite/white\"; ignore_event:true; width:{}px; height:1px; x:10px; y:{row}px; color:#161721ff; }}\n",
            l.box_w - 20
        );
        s += "}\n";
    }
    s += "}\n}\n";
    s
}

fn fill(client: &mut StableClient<'_>, view: &View) {
    let base = format!("{}.data", root());
    for (c, column) in view.columns.iter().enumerate() {
        client.ui_set_text(&format!("{}.h{c}.text", root()), &column.title);
    }
    for (g, game) in view.games.iter().enumerate() {
        client.ui_set_text(&format!("{base}.g{g}_label"), &game.label);
        for (t, side) in game.sides.iter().enumerate() {
            let row = format!("{base}.g{g}.t{t}");
            let name = side.team.and_then(|team| client.team_name(team)).unwrap_or_else(|| side.caption.clone());
            client.ui_set_text(&format!("{row}.name"), &name);
            if side.team.is_some() {
                let score = side.score.map_or_else(|| "-".to_string(), |n| n.to_string());
                client.ui_set_text(&format!("{row}.score"), &score);
            }
            if let Some(logo) = &side.logo {
                let path = format!("{row}.logo_slot.logo");
                if client.ui_exists(&path) {
                    client.ui_set_team_logo(&path, logo);
                }
            }
        }
    }
}

/// 진단 로그 — 모드 폴더에 `cpo_debug.txt` 가 있을 때만 `cpo_debug.log` 에 쓴다(배포본 기본 꺼짐).
fn debug_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::ui::mod_dir().is_some_and(|dir| dir.join("cpo_debug.txt").exists()))
}

fn debug(message: &str) {
    use std::io::Write;
    if !debug_on() {
        return;
    }
    let Some(dir) = crate::ui::mod_dir() else { return };
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("cpo_debug.log")) {
        let _ = writeln!(file, "{message}");
    }
}

/// 매 프레임: 순위 화면이 모드가 바꾼 리그의 플레이오프를 보여 주면 게임 대진표 대신 모드 대진표를 그린다.
pub fn frame(client: &mut StableClient<'_>, views: &[View], overlay: &mut Overlay, lang_gen: u64) {
    let target = shown(client);
    // 진단(cpo_debug.txt 있을 때만 · 프로세스 시작 때 한 번 확인) — 화면 상태가 바뀔 때마다 한 줄
    let probe = if !debug_on() { String::new() } else { format!(
        "rank exists={:?} visible={:?} right_children={:?} selection={:?} dropdown={:?} stock={:?}",
        client.ui_exists(RANK), client.ui_visible(RANK), client.ui_child_names("main.top.right"),
        crate::native::rank_selection(),
        client.ui_dropdown_selected_item(&format!("{RANK}.sub_selector.sub_dropdown")),
        STOCK.map(|s| client.ui_visible(&format!("{RANK}.{s}"))),
    ) };
    if probe != overlay.last_probe {
        debug(&probe);
        overlay.last_probe = probe;
    }
    // 순위 화면 리그 플레이오프를 열 때와 보는 동안 ~5초마다 서버에 대진표 새로 고침을 요청한다(경기 결과 반영)
    if target.is_some() {
        if target != overlay.last_target || overlay.frames % 300 == 0 {
            client.send_command(crate::BRACKET_COMMAND, b"");
        }
        overlay.frames += 1;
    } else {
        overlay.frames = 0;
    }
    if target != overlay.last_target {
        overlay.last_target = target;
        if debug_on() { debug(&format!(
            "target={target:?} views={:?} rank_exists={:?} rank_visible={:?} children={:?} dropdown={:?}",
            views.iter().map(|v| (v.competition, v.games.len())).collect::<Vec<_>>(),
            client.ui_exists(RANK), client.ui_visible(RANK), client.ui_child_names(RANK),
            client.ui_dropdown_selected_item(&format!("{RANK}.sub_selector.sub_dropdown")),
        )); }
    }
    let view = target.and_then(|competition| views.iter().find(|v| v.competition == competition));
    let Some(view) = view else {
        if overlay.key.is_some() || !overlay.hidden.is_empty() || client.ui_exists(&root()) {
            clear(client, overlay, target.is_some());
        }
        return;
    };
    let mut hasher = DefaultHasher::new();
    view.hash(&mut hasher);
    lang_gen.hash(&mut hasher);
    let key = hasher.finish();
    if overlay.key != Some(key) || !client.ui_exists(&root()) {
        if client.ui_exists(&root()) {
            client.ui_remove_node(&root());
        }
        let l = layout(view);
        let src = source(view, &l);
        let spawned = client.ui_spawn_source(RANK, &src);
        if debug_on() { debug(&format!(
            "spawn={spawned} bytes={} after: rank_visible={:?} root_exists={:?} children={:?}\n--- source ---\n{src}\n--- end ---",
            src.len(), client.ui_visible(RANK), client.ui_exists(&root()), client.ui_child_names(RANK)
        )); }
        if spawned {
            fill(client, view);
            overlay.key = Some(key);
        } else {
            overlay.key = None;
            return;
        }
    }
    hide_stock(client, overlay);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(team: Option<usize>) -> Side {
        Side { team, caption: String::new(), score: None, won: false, logo: None }
    }

    fn game(feeds: [Option<usize>; 2]) -> Game {
        Game { label: String::new(), sides: [side(Some(1)), side(Some(2))], feeds }
    }

    #[test]
    fn layout_keeps_boxes_inside_and_centres_rounds_on_their_feeders() {
        // 8강(4) → 4강(2) → 결승(1)
        let games = vec![
            game([None, None]), game([None, None]), game([None, None]), game([None, None]),
            game([Some(0), Some(1)]), game([Some(2), Some(3)]),
            game([Some(4), Some(5)]),
        ];
        let view = View {
            competition: 0, games,
            columns: vec![
                Column { title: "R1".into(), games: vec![0, 1, 2, 3] },
                Column { title: "R2".into(), games: vec![4, 5] },
                Column { title: "F".into(), games: vec![6] },
            ],
        };
        let l = layout(&view);
        assert_eq!(l.box_w, 327);
        assert_eq!(l.box_h, 107);
        assert_eq!(l.column_x, vec![0, (1600 - 327) / 2, 1600 - 327]);
        for &(x, y) in &l.boxes {
            assert!(x >= 0 && x + l.box_w <= AREA_W);
            assert!(y >= LABEL_H && y + l.box_h <= DATA_H, "y {y}");
        }
        let centre = |g: usize| l.boxes[g].1 + l.box_h / 2;
        // 4강 칸은 넘겨주는 두 칸의 가운데 근처, 결승은 4강 두 칸의 가운데
        assert!((centre(4) - (centre(0) + centre(1)) / 2).abs() <= 2);
        assert!((centre(6) - (centre(4) + centre(5)) / 2).abs() <= 2);
    }

    #[test]
    fn eight_match_columns_shrink_boxes_without_overlap() {
        let games: Vec<Game> = (0..8).map(|_| game([None, None])).collect();
        let view = View {
            competition: 0, games,
            columns: vec![Column { title: "S1".into(), games: (0..8).collect() }],
        };
        let l = layout(&view);
        assert!(l.box_h < 107 && l.box_h >= 44);
        let mut ys: Vec<i32> = l.boxes.iter().map(|b| b.1).collect();
        ys.sort();
        for w in ys.windows(2) {
            assert!(w[1] - w[0] >= l.box_h + LABEL_H, "{w:?}");
        }
        assert!(ys.last().unwrap() + l.box_h <= DATA_H);
    }
}
