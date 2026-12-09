//! ★v0.2.6(12-03) 「순위」 화면 플레이오프 대진표. ★v0.2.11(12-07) 국제대회 녹아웃 화면(tag 3)도 같은 방식으로 덮는다.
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
    /// 각 자리가 앞 경기 **패자**를 받는가(더블 엘리미네이션 패자조) — 겹치는 패자 선을 빼는 데 쓴다
    pub from_loser: [bool; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Column {
    pub title: String,
    /// `View::games` 인덱스(위에서 아래 순서는 layout 이 정함)
    pub games: Vec<usize>,
    /// ★v0.2.11 단(위아래 칸 묶음). 0 = 위. 국제대회 플레이인(0)·본선(1)처럼 열이 많아 한 줄에 못 넣는 단계를 아래 단으로 내린다
    /// (MSI 8팀 더블 8열 + 플레이인 4팀 더블 5열 = 13열 → 칸 폭이 최소 150px 아래로 겹침). 같은 단 열은 이어서 둔다.
    pub section: u8,
}

/// 한 대회 시즌의 대진표. competition = LeagueCompetition id(cup=false) 또는 TournamentCompetition id(cup=true) —
/// 순위 화면 선택 항목(tag 1 = 리그 플레이오프 · tag 3 = 국제대회 녹아웃)과 맞춰 볼 키.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct View {
    pub competition: usize,
    pub cup: bool,
    /// ★v0.2.13 조 편성이 없는 국제대회(규칙이 녹아웃·스위스 — 모드가 `groups`·`group_matches` 를 비움).
    /// 게임은 이런 대회에도 단계 드롭다운에 tag 2 「그룹 스테이지」를 조건 없이 넣고, 4개 조 고정 틀을 기본 글자
    /// (`Team`·`Group {Group}`) 그대로 그린다(디스코드 제보 12-08 · RE 2026-12-08 단계드롭다운 (2)). 그래서 tag 2 에서도 이 대진표를 그린다.
    pub no_groups: bool,
    /// ★v0.2.14 모드 조별 규칙의 조 수(조별 규칙이 아니면 0). 게임 조별 틀(`tournament_group`)은 4칸 고정이라
    /// 조가 4개보다 적으면 남는 칸이 기본 글자(`{Group}조`·`팀`·`0`·`+0`)로 보인다 — 그 칸을 숨기는 데 쓴다(1호기 12-08 2차).
    pub groups: usize,
    pub games: Vec<Game>,
    pub columns: Vec<Column>,
}

// ───────────── 배치(순수 계산 · 단위 검증) ─────────────

pub const AREA_W: i32 = 1600;
pub const HEADER_H: i32 = 56;
pub const DATA_H: i32 = 860;
const LABEL_H: i32 = 22;
/// ★v0.2.11 칸 모양은 게임 rank.ui 두 가지를 따른다(bundle_ui_cur/ui/layout/rank.ui):
/// 큰 칸 = league_playoff·tournament_knockout(높이 107 · 줄 53 · 로고 자리 40/로고 32 · 글자 18 · 점수 40),
/// 작은 칸 = tournament_double_elim(260×86 · 줄 43 · 로고 자리 32/로고 26 · 글자 16 · 점수 30).
const FULL_BOX_H: i32 = 107;
const COMPACT_BOX_H: i32 = 86;
/// 이 폭 이상이면 큰 칸
const LARGE_MIN_W: i32 = 300;
/// 이 폭보다 좁으면 로고 자리를 뺀다(이름 자리 확보)
const NARROW_W: i32 = 200;
/// 단 사이 틈(아래 단 머리글 위)
const SECTION_GAP: i32 = 14;

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub box_w: i32,
    pub box_h: i32,
    /// 열마다 x
    pub column_x: Vec<i32>,
    /// 열마다 머리글 y(대진표 맨 위 기준). 단이 하나면 전부 0.
    pub column_y: Vec<i32>,
    /// 열마다 승자조·패자조 사이 가로줄 y(data 기준) — 게임 더블 엘리미네이션의 div_col 처럼 패자조 경기가 있는 열에만
    pub divider_y: Vec<Option<i32>>,
    /// 경기마다 (x, 칸 위쪽 y) — data 영역 기준
    pub boxes: Vec<(i32, i32)>,
}

pub fn layout(view: &View) -> Layout {
    let band = bands(view);
    let order = bracket_order(view);
    // 단마다 열 목록(열 순서대로)
    let mut sections: Vec<(u8, Vec<usize>)> = vec![];
    for (c, column) in view.columns.iter().enumerate() {
        match sections.iter_mut().find(|s| s.0 == column.section) {
            Some(s) => s.1.push(c),
            None => sections.push((column.section, vec![c])),
        }
    }
    sections.sort_by_key(|s| s.0);
    if sections.is_empty() {
        sections.push((0, vec![]));
    }
    // 띠(승자조·패자조) 줄 수 — 그 단 열 가운데 가장 많은 것(위 띠 = 승자조+합류, 아래 띠 = 패자조)
    let count_in = |cols: &[usize], lower: bool| {
        cols.iter().map(|&c| view.columns[c].games.iter().filter(|&&g| (band[g] == Band::Lower) == lower).count()).max().unwrap_or(0) as i32
    };
    let bands_of = |cols: &[usize]| (count_in(cols, false), count_in(cols, true));
    let widest = sections.iter().map(|s| s.1.len()).max().unwrap_or(1).max(1) as i32;
    // 칸 폭 = 게임 화면의 열 수별 칸 폭(3열 knockout 480 · 4열 league_playoff 327 · 5열 double_elim 260), 그보다 많으면 같은 비율로 줄인다
    let box_w = match widest {
        1..=3 => 480,
        4 => 327,
        5 => 260,
        n => AREA_W / n * 13 / 16,
    };
    let full_h = if box_w >= LARGE_MIN_W { FULL_BOX_H } else { COMPACT_BOX_H };
    let mut column_x = vec![0; view.columns.len()];
    let mut column_y = vec![0; view.columns.len()];
    // 단마다 data 안 (위, 아래) 범위
    let mut ranges: Vec<(i32, i32)> = vec![];
    let box_h;
    if sections.len() == 1 {
        // 단이 하나(리그 플레이오프 · 플레이인 없는 국제대회): v0.2.6~0.2.10 그대로
        let most = view.columns.iter().map(|c| c.games.len()).max().unwrap_or(1).max(1) as i32;
        box_h = full_h.min(DATA_H / most - LABEL_H - 10).max(44);
        ranges.push((0, DATA_H));
    } else {
        // 단마다 줄 수(띠 줄 합)에 비례해 높이를 나눈다. 아래 단은 자기 머리글 자리를 data 안에서 쓴다.
        let rows: Vec<i32> = sections.iter().map(|s| { let (u, l) = bands_of(&s.1); (u + l).max(1) }).collect();
        let avail = DATA_H - (sections.len() as i32 - 1) * (HEADER_H + SECTION_GAP);
        let per_row = avail / rows.iter().sum::<i32>();
        box_h = full_h.min(per_row - LABEL_H - 10).max(44);
        let mut top = 0;
        for (i, &r) in rows.iter().enumerate() {
            let bottom = if i + 1 == rows.len() { DATA_H } else { top + per_row * r };
            ranges.push((top, bottom));
            top = bottom + SECTION_GAP + HEADER_H;
        }
    }
    for (s, (_, cols)) in sections.iter().enumerate() {
        for (i, &c) in cols.iter().enumerate() {
            // 열 간격은 가장 넓은 단 기준 — 열이 적은 단은 왼쪽부터(플레이인 1R 과 본선 1R 이 같은 x).
            // 게임 화면처럼: 4열(league_playoff)은 양 끝에 붙여 고르게, 나머지(knockout 3열 · double_elim 5열)는 열 칸 가운데.
            let i = i as i32;
            column_x[c] = if widest == 4 {
                i * (AREA_W - box_w) / 3
            } else {
                i * AREA_W / widest + (AREA_W / widest - box_w) / 2
            };
            // 아래 단 머리글은 그 단 data 범위 바로 위(대진표 기준 y = data 기준 y + HEADER_H)
            column_y[c] = if s == 0 { 0 } else { ranges[s].0 };
        }
    }
    let pitch = LABEL_H + box_h + 10;
    let mut boxes = vec![(0, 0); view.games.len()];
    let mut centre = vec![None::<i32>; view.games.len()];
    let mut divider_y = vec![None; view.columns.len()];
    // 더블 엘리미네이션은 승자조를 위, 패자조를 아래 띠에 둔다(열마다 승자조·패자조가 섞여 선이 엇갈리던 것 — 1호기 12-03 사진 03·04).
    // 패자를 받는 경기와 그 뒤를 잇는 경기 = 패자조, 양쪽에서 받는 경기(그랜드 파이널) = 가운데. 패자조가 없으면 전체가 한 띠.
    for (s, (_, cols)) in sections.iter().enumerate() {
        let (lo_s, hi_s) = ranges[s];
        let (upper_n, lower_n) = bands_of(cols);
        let split = if lower_n == 0 { hi_s } else { lo_s + (hi_s - lo_s) * upper_n.max(1) / (upper_n.max(1) + lower_n) };
        for &c in cols {
            let column = &view.columns[c];
            if column.games.iter().any(|&g| band[g] == Band::Lower) {
                divider_y[c] = Some(split);
            }
            // 앞 경기 승자를 받는 칸은 넘겨주는 칸들의 가운데에, 나머지는 자기 띠 안에 고르게(패자 자리는 위치를 끌지 않는다)
            let fed = |g: usize| -> Vec<i32> {
                let game = &view.games[g];
                (0..2).filter(|&s| !game.from_loser[s]).filter_map(|s| game.feeds[s]).filter_map(|f| centre.get(f).copied().flatten()).collect()
            };
            let mut loose: Vec<(usize, usize)> = column.games.iter().filter(|&&g| fed(g).is_empty()).map(|&g| (order[g], g)).collect();
            loose.sort();
            let mut wanted: Vec<(i32, usize)> = column
                .games
                .iter()
                .map(|&g| {
                    let feeders = fed(g);
                    let want = if feeders.is_empty() {
                        let (lo, hi) = if band[g] == Band::Lower { (split, hi_s) } else { (lo_s, split) };
                        let same: Vec<usize> = loose.iter().map(|l| l.1).filter(|&h| (band[h] == Band::Lower) == (band[g] == Band::Lower)).collect();
                        let k = same.iter().position(|&h| h == g).unwrap_or(0) as i32;
                        lo + (hi - lo) * (2 * k + 1) / (2 * same.len().max(1) as i32)
                    } else {
                        feeders.iter().sum::<i32>() / feeders.len() as i32
                    };
                    (want, g)
                })
                .collect();
            // 위아래 순서는 결승에서 거꾸로 따라간 대진 순서(위 자리를 넘겨주는 경기가 위) — 「넘겨주는 칸 가운데」 순으로 정하면
            // 아래 자리로 가는 경기가 위에 놓여 두 선이 엇갈린다(1호기 12-03 LCK컵: 4경기가 3경기 위 → 5경기 앞에서 「+」 교차).
            wanted.sort_by_key(|&(_, g)| (order[g], g));
            // 겹치지 않게 위에서부터 밀어 내리고, 아래로 넘치면 위로 당긴다
            let mut tops: Vec<i32> = vec![];
            let mut floor = lo_s;
            for &(want, _) in &wanted {
                // want = 칸(라벨 제외) 가운데
                let top = (want - LABEL_H - box_h / 2).max(floor);
                tops.push(top);
                floor = top + pitch;
            }
            let overflow = floor - 10 - hi_s;
            if overflow > 0 {
                let lift = overflow.min(tops.first().map_or(0, |t| t - lo_s));
                tops.iter_mut().for_each(|t| *t -= lift);
                if floor - 10 - lift > hi_s {
                    // 그래도 넘치면 고르게
                    let count = column.games.len() as i32;
                    tops = (0..count).map(|k| lo_s + k * (hi_s - lo_s) / count.max(1)).collect();
                }
            }
            for (&(_, g), &top) in wanted.iter().zip(&tops) {
                boxes[g] = (column_x[c], top + LABEL_H);
                centre[g] = Some(top + LABEL_H + box_h / 2);
            }
        }
    }
    // 가로줄은 단 하나에 한 높이(게임 div_col 처럼) — 그 단 승자조 칸 맨 아래와 패자조 「N경기」 글자 맨 위의 가운데
    // (띠 경계에 그으면 낮은 칸에서 글자에 걸친다)
    for (_, cols) in &sections {
        let games = || cols.iter().flat_map(|&c| view.columns[c].games.iter().copied());
        let upper = games().filter(|&g| band[g] != Band::Lower).map(|g| boxes[g].1 + box_h).max();
        let lower = games().filter(|&g| band[g] == Band::Lower).map(|g| boxes[g].1 - LABEL_H).min();
        for &c in cols {
            if let Some(split) = divider_y[c] {
                divider_y[c] = Some(match (upper, lower) {
                    (Some(u), Some(l)) if u < l => (u + l) / 2,
                    (_, Some(l)) => (l - 6).min(split),
                    _ => split,
                });
            }
        }
    }
    Layout { box_w, box_h, column_x, column_y, divider_y, boxes }
}

/// 경기마다 위아래 순서 열쇠. 승자를 넘겨받는 선만 따라 결승(어디로도 승자를 안 넘기는 경기)에서 거꾸로 내려가며
/// 「위 자리 쪽 → 자기 → 아래 자리 쪽」 순으로 번호를 매긴다(트리 중위 순회) — 같은 열 안 경기를 이 순서로 쌓으면 승자 선이 서로 엇갈리지 않는다.
/// 선으로 이어지지 않은 경기(스위스·조별 앞 단계)는 원래 순서대로 자기 차례에 번호를 받는다.
fn bracket_order(view: &View) -> Vec<usize> {
    let n = view.games.len();
    let mut sends_winner = vec![false; n];
    for game in &view.games {
        for s in 0..2 {
            if let Some(f) = game.feeds[s].filter(|&f| f < n && !game.from_loser[s]) {
                sends_winner[f] = true;
            }
        }
    }
    fn visit(view: &View, g: usize, order: &mut Vec<usize>, next: &mut usize) {
        if order[g] != usize::MAX {
            return;
        }
        order[g] = usize::MAX - 1; // 방문 중(순환 방지)
        let game = &view.games[g];
        let feeder = |s: usize| game.feeds[s].filter(|&f| f < view.games.len() && !game.from_loser[s]);
        if let Some(f) = feeder(0) {
            visit(view, f, order, next);
        }
        order[g] = *next;
        *next += 1;
        if let Some(f) = feeder(1) {
            visit(view, f, order, next);
        }
    }
    let mut order = vec![usize::MAX; n];
    let mut next = 0;
    for g in 0..n {
        if !sends_winner[g] {
            visit(view, g, &mut order, &mut next);
        }
    }
    for g in 0..n {
        if order[g] >= usize::MAX - 1 {
            order[g] = next;
            next += 1;
        }
    }
    order
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Band {
    Upper,
    Lower,
    Join,
}

/// 경기마다 승자조(위)·패자조(아래)·합류(가운데). 앞 경기를 뒤 인덱스가 받는 순서(시간순)라 한 번 훑으면 된다.
fn bands(view: &View) -> Vec<Band> {
    let mut band = vec![Band::Upper; view.games.len()];
    for (g, game) in view.games.iter().enumerate() {
        if game.from_loser.iter().any(|&l| l) {
            band[g] = Band::Lower;
            continue;
        }
        let from: Vec<Band> = game.feeds.iter().flatten().filter(|&&f| f < g).map(|&f| band[f]).collect();
        let lower = from.iter().any(|&b| b == Band::Lower);
        let upper = from.iter().any(|&b| b != Band::Lower);
        band[g] = match (upper, lower) {
            (true, true) => Band::Join,
            (false, true) => Band::Lower,
            _ => Band::Upper,
        };
    }
    band
}

// ───────────── 클라이언트 그리기 ─────────────

const RANK: &str = "main.top.right.rank";
const ROOT_NAME: &str = "cpo_bracket";
/// 숨길 게임 화면 절과 그 절을 쓰는 순위 화면 선택 tag — 리그 플레이오프(tag 1 · 8칸·5칸) + ★v0.2.11 국제대회 녹아웃(tag 3 ·
/// len<14 `tournament_knockout` 7칸 · len≥14 `tournament_double_elim` 14칸 — RE 2026-12-07 순위화면_국제대회) +
/// ★v0.2.13 조 없는 국제대회의 조별·스위스 표(tag 2 · rank.ui `tournament_group` 4조 고정 · `tournament_swiss`). 보이는 것만 숨긴다.
const STOCK: [(u8, &str); 6] = [
    (1, "league_playoff"), (1, "league_tournament"),
    (3, "tournament_knockout"), (3, "tournament_double_elim"),
    (2, "tournament_group"), (2, "tournament_swiss"),
];
const LINE: &str = "#667085ff";
const WIN: &str = "#3ed2b6ff";

#[derive(Default)]
pub struct Overlay {
    key: Option<u64>,
    /// 숨긴 게임 화면 노드(그 노드의 tag, 경로 — 되돌릴 것)
    hidden: Vec<(u8, String)>,
    last_target: Option<(u8, usize)>,
    last_probe: String,
    /// 순위 화면을 보는 동안 프레임 수(주기적 새로 고침 요청)
    frames: u64,
    /// ★v0.2.14 숨긴 남는 조 칸(`tournament_group.group{n}` 경로). `hidden` 과 따로 둔다 — 조가 있는 대회의 tag 2 는
    /// 대진표를 안 그려 `clear` 가 매 프레임 돌 수 있고, 다른 화면으로 가면 tag 와 상관없이 늘 되돌려야 해서
    /// (부모 `tournament_group` 이 꺼진 화면에선 되돌려도 안 보인다 · 4조 대회에서 칸이 사라진 채 남으면 안 됨).
    spare: Vec<String>,
}

/// 게임 조별 틀의 조 칸 수(rank.ui `#tournament_group` 아래 `#group0`~`#group3` 고정 · 번들 rank.ui 1619·2291·2966·3640줄)
const GROUP_SLOTS: usize = 4;

/// 지금 화면에서 숨길 남는 조 칸 번호. tag 2(국제대회 조별 표) + 모드 조별 규칙 대회 + 조 수 1~3 일 때만 `조 수..4`.
fn spare_group_slots(views: &[View], target: Option<(u8, usize)>) -> std::ops::Range<usize> {
    let Some((2, competition)) = target else { return 0..0 };
    match views.iter().find(|v| v.cup && !v.no_groups && v.competition == competition) {
        Some(v) if (1..GROUP_SLOTS).contains(&v.groups) => v.groups..GROUP_SLOTS,
        _ => 0..0,
    }
}

/// 남는 조 칸을 숨기고, 더는 숨길 필요 없는 칸은 되돌린다(매 프레임 · 칸이 이미 숨어 있으면 아무것도 안 함).
fn trim_groups(client: &mut StableClient<'_>, overlay: &mut Overlay, slots: std::ops::Range<usize>) {
    let want: Vec<String> = slots.map(|n| format!("{RANK}.tournament_group.group{n}")).collect();
    overlay.spare.retain(|path| {
        if want.contains(path) {
            return true;
        }
        if client.ui_exists(path) {
            client.ui_set_visible(path, true);
        }
        false
    });
    for path in want {
        if client.ui_visible(&path) == Some(true) {
            client.ui_set_visible(&path, false);
            if !overlay.spare.contains(&path) {
                overlay.spare.push(path);
            }
        }
    }
}

fn root() -> String {
    format!("{RANK}.{ROOT_NAME}")
}

/// 지금 순위 화면이 보여 주는 대진 (tag, 대회 id). 화면이 만들어질 때 게임이 넘긴 선택 항목을 native 썽크가 적어 둔 것
/// (RE 2026-12-03 순위화면). tag 1 = 리그 플레이오프(id = LeagueCompetition) · ★v0.2.11 tag 3 = 국제대회 녹아웃(id = TournamentCompetition,
/// RE 2026-12-07 순위화면_국제대회) · ★v0.2.13 tag 2 = 국제대회 조별/스위스 표(id = TournamentCompetition — 조 없는 대회만 덮는다,
/// `matches`) · tag 4 = 별도 플래그 화면은 손대지 않음.
/// 탭·드롭다운 상태는 SDK 로 못 읽는다(탭 selectable 상태 없음).
fn shown(client: &StableClient<'_>) -> Option<(u8, usize)> {
    if client.ui_visible(RANK) != Some(true) {
        return None;
    }
    // 게임은 리그 플레이오프·국제대회 녹아웃을 그릴 때 정규시즌 표(`league`)를 숨긴다(RE create 0x354d466 · 0.7.4 0x2e57b3d). 표가 보이면 정규시즌 화면 —
    // 저장 뒤처럼 썽크를 거치지 않고 화면이 바뀌어 기록한 선택이 낡은 경우를 거른다(메인 PC 12-03 실측).
    if client.ui_visible(&format!("{RANK}.league")) != Some(false) {
        return None;
    }
    match crate::native::rank_selection()? {
        (tag @ 1..=3, competition) => Some((tag, competition)),
        _ => None,
    }
}

/// 이 대진표가 순위 화면 선택 (tag, id) 에 맞는가. tag 1 = 리그 · tag 3 = 국제대회 · tag 2 = 조 없는 국제대회만
/// (조가 있으면 게임 조별 표가 맞는 화면이다).
fn matches(view: &View, tag: u8, competition: usize) -> bool {
    view.competition == competition && match tag {
        1 => !view.cup,
        2 => view.cup && view.no_groups,
        3 => view.cup,
        _ => false,
    }
}

fn hide_stock(client: &mut StableClient<'_>, overlay: &mut Overlay) {
    for (tag, name) in STOCK {
        let path = format!("{RANK}.{name}");
        if client.ui_visible(&path) == Some(true) {
            client.ui_set_visible(&path, false);
            if !overlay.hidden.iter().any(|(_, p)| *p == path) {
                overlay.hidden.push((tag, path));
            }
        }
    }
}

fn clear(client: &mut StableClient<'_>, overlay: &mut Overlay, next_tag: Option<u8>) {
    if client.ui_exists(&root()) {
        client.ui_remove_node(&root());
    }
    overlay.key = None;
    // 새로 고른 화면(같은 tag 의 다른 지역·부·대회)이 쓰는 절만 되돌린다. ★v0.2.13 tag 별로 — 조별 틀(tag 2)을 숨긴 채
    // 녹아웃(tag 3)으로 바꿨는데 조별 틀을 다시 켜면 게임 대진표 위에 겹친다. 정규 시즌 등은 게임이 스스로 가시성을 정한다.
    let hidden = std::mem::take(&mut overlay.hidden);
    for (tag, path) in hidden {
        if Some(tag) == next_tag && client.ui_exists(&path) {
            client.ui_set_visible(&path, true);
        }
    }
}

fn label(id: &str, x: i32, y: i32, w: i32, h: i32, size: i32, color: &str, align: &str) -> String {
    format!(
        "#{id}:label {{ @\"asset/base/style/main#label\"; ignore_event:true; x:{x}px; y:{y}px; width:{w}px; height:{h}px;
         align_x:{align}; align_y:Center; color:{color}; size:{size}; text:\"\"; }}\n"
    )
}

fn line(id: &str, seg: &Segment) -> String {
    let color = if seg.won { WIN } else { LINE };
    format!(
        "#{id}:image {{ source:\"asset/base/sprite/white\"; ignore_event:true; x:{}px; y:{}px; width:{}px; height:{}px; color:{color}; }}\n",
        seg.x, seg.y, seg.w, seg.h
    )
}

/// 연결선 한 토막(1px 가로 또는 세로 막대). won = 끝난 경기 승자가 지나는 길(초록).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub won: bool,
}

fn hseg(x1: i32, x2: i32, y: i32, won: bool) -> Segment {
    Segment { x: x1.min(x2), y, w: (x2 - x1).abs() + 1, h: 1, won }
}

fn vseg(x: i32, y1: i32, y2: i32, won: bool) -> Segment {
    Segment { x, y: y1.min(y2), w: 1, h: (y2 - y1).abs() + 1, won }
}

/// 연결선 경로 — 게임 기본 대진표(순위 화면 리그 플레이오프, 1호기·메인 PC 사진)를 따른다:
/// ① 보내는 칸의 두 팀 줄에서 짧은 선이 나와 「]」로 모이고 ② 가운데에서 가로로 나가 ③ **받는 칸 바로 앞 틈**에서 세로로 꺾어
/// ④ 받는 자리 줄로 들어간다. 끝난 경기는 승자 줄부터 다음 칸까지 초록.
/// 더블 엘리미네이션 패자 선은 바로 다음 열로 갈 때만, 그 경기 승자가 같은 열로 가지 않을 때만, 다른 칸에서 나온 선과
/// 엇갈리지 않을 때만 그린다(승자·패자가 같은 다음 열 두 칸으로 갈라지면 한 틈의 세로줄을 같이 써서 어디로 가는지 못 읽는다 — 1호기 12-03 사진 02·03).
/// 그리지 않은 자리는 칸 글자(「N경기 패자」)가 알려 준다. 여러 열을 건너는 선은 사이 열 칸을 피해 지나가고, 가능하면 다른 선과 덜 엇갈리는 높이로 간다.
pub fn segments(view: &View, l: &Layout) -> Vec<Segment> {
    let mut column_of = vec![usize::MAX; view.games.len()];
    for (c, column) in view.columns.iter().enumerate() {
        for &g in &column.games {
            if g < column_of.len() {
                column_of[g] = c;
            }
        }
    }
    let gap = |c: usize| -> i32 {
        match (l.column_x.get(c), l.column_x.get(c + 1)) {
            (Some(&a), Some(&b)) => (b - a - l.box_w).max(6),
            _ => 24,
        }
    };
    let row_y = |g: usize, side: usize| l.boxes[g].1 + l.box_h / 4 + side as i32 * (l.box_h / 2);
    let centre = |g: usize| l.boxes[g].1 + l.box_h / 2;
    // (보내는 경기, 받는 경기, 받는 자리, 패자 선인가)
    let mut links: Vec<(usize, usize, usize, bool)> = vec![];
    for (g, game) in view.games.iter().enumerate() {
        for side in 0..2 {
            let Some(f) = game.feeds[side] else { continue };
            if f >= view.games.len() || column_of[f] == usize::MAX || column_of[g] == usize::MAX || column_of[f] >= column_of[g] {
                continue;
            }
            links.push((f, g, side, game.from_loser[side]));
        }
    }
    // ②~④ 경로 한 줄의 토막들(가로 높이 yr 를 고르면 정해진다)
    let route = |f: usize, g: usize, side: usize, yr: i32, won: bool| -> Vec<Segment> {
        let xe = l.boxes[f].0 + l.box_w + gap(column_of[f]) / 3;
        let tx = l.boxes[g].0;
        let xb = tx - gap(column_of[g] - 1) / 3;
        let (ys, yt) = (centre(f), row_y(g, side));
        let mut v = vec![];
        if yr != ys {
            v.push(vseg(xe, ys, yr, won));
        }
        v.push(hseg(xe, xb, yr, won));
        if yr != yt {
            v.push(vseg(xb, yr, yt, won));
        }
        v.push(hseg(xb, tx, yt, won));
        v
    };
    // 가로 높이 후보: 보내는 칸 높이 → 받는 자리 높이 → 사이 열 칸들 위 → 아래 (사이 열 칸·라벨을 가로지르지 않는 것만)
    let heights = |f: usize, g: usize, side: usize| -> Vec<i32> {
        let (cf, cg) = (column_of[f], column_of[g]);
        let blockers: Vec<(i32, i32)> = (0..view.games.len())
            .filter(|&h| column_of[h] > cf && column_of[h] < cg && column_of[h] != usize::MAX)
            .map(|h| (l.boxes[h].1 - LABEL_H - 3, l.boxes[h].1 + l.box_h + 3))
            .collect();
        let clear = |y: i32| y >= 0 && y <= DATA_H && blockers.iter().all(|&(top, bottom)| y < top || y > bottom);
        let above = blockers.iter().map(|b| b.0).min().map(|t| t - 6);
        let below = blockers.iter().map(|b| b.1).max().map(|b| b + 6);
        let mut c: Vec<i32> = [Some(centre(f)), Some(row_y(g, side)), above, below].into_iter().flatten().filter(|&y| clear(y)).collect();
        if c.is_empty() {
            c.push(centre(f));
        }
        c
    };
    let touches = |a: &Segment, b: &Segment| {
        a.x <= b.x + b.w - 1 && b.x <= a.x + a.w - 1 && a.y <= b.y + b.h - 1 && b.y <= a.y + a.h - 1
    };
    // 다른 칸에서 나온 선과 닿는 횟수(같은 칸에서 나온 선끼리는 출구를 같이 쓰니 셈하지 않는다)
    let crossings = |placed: &[(usize, Segment)], f: usize, segs: &[Segment]| {
        segs.iter().map(|s| placed.iter().filter(|(pf, p)| *pf != f && touches(s, p)).count()).sum::<usize>()
    };
    let mut placed: Vec<(usize, Segment)> = vec![];
    let mut drawn: Vec<(usize, usize, usize, bool)> = vec![];
    // 승자 선은 전부 — 높이 후보 중 덜 엇갈리는 것
    for &(f, g, side, loser) in links.iter().filter(|d| !d.3) {
        let won = view.games[f].sides.iter().any(|s| s.won);
        let best = heights(f, g, side)
            .into_iter()
            .map(|y| route(f, g, side, y, won))
            .min_by_key(|segs| crossings(&placed, f, segs))
            .unwrap_or_default();
        placed.extend(best.into_iter().map(|s| (f, s)));
        drawn.push((f, g, side, loser));
    }
    // 패자 선은 바로 다음 열이고, 그 경기 승자가 같은 열로 가지 않고, 다른 선과 엇갈리지 않을 때만.
    // 한 칸이 받는 패자 선은 다 그리거나 다 빼거나(한 자리만 선이 있으면 짝이 안 맞아 보인다 — 미리보기 MSI 6경기).
    let mut targets: Vec<usize> = links.iter().filter(|d| d.3).map(|d| d.1).collect();
    targets.dedup();
    for g in targets {
        let mut trial = placed.clone();
        let mut add = vec![];
        let mut ok = true;
        // 패자를 받는 자리 전부(같은 열 안이라 선이 없는 자리도 포함)
        for side in (0..2).filter(|&s| view.games[g].from_loser[s] && view.games[g].feeds[s].is_some()) {
            let Some(&(f, _, _, loser)) = links.iter().find(|d| d.1 == g && d.2 == side) else { ok = false; break };
            let next = column_of[g] == column_of[f] + 1;
            let winner_same_column = links.iter().any(|&(f2, g2, _, l2)| f2 == f && !l2 && column_of[g2] == column_of[g]);
            let clean = (next && !winner_same_column)
                .then(|| heights(f, g, side).into_iter().map(|y| route(f, g, side, y, false)).find(|segs| crossings(&trial, f, segs) == 0))
                .flatten();
            let Some(segs) = clean else { ok = false; break };
            trial.extend(segs.into_iter().map(|s| (f, s)));
            add.push((f, g, side, loser));
        }
        if ok {
            placed = trial;
            drawn.extend(add);
        }
    }
    let mut out: Vec<Segment> = placed.into_iter().map(|(_, s)| s).collect();
    // ① 「]」 출구 — 선이 하나라도 나가는 칸마다 한 번
    let mut sources: Vec<usize> = drawn.iter().map(|d| d.0).collect();
    sources.sort_unstable();
    sources.dedup();
    for &f in &sources {
        let x1 = l.boxes[f].0 + l.box_w;
        let xe = x1 + gap(column_of[f]) / 3;
        let c = centre(f);
        // 승자 선이 실제로 나갈 때만 승자 줄 출구를 초록으로(패자 선만 나가는 칸은 회색)
        let winner_out = drawn.iter().any(|d| d.0 == f && !d.3);
        let winner = view.games[f].sides.iter().position(|s| s.won).filter(|_| winner_out);
        for side in 0..2 {
            let y = row_y(f, side);
            let won = winner == Some(side);
            out.push(hseg(x1, xe, y, won));
            out.push(vseg(xe, y, c, won));
        }
    }
    // 초록이 회색 위에 그려지도록 뒤로
    out.sort_by_key(|s| s.won);
    out
}

fn source(view: &View, l: &Layout) -> String {
    let mut s = format!(
        "{ROOT_NAME}:color {{ x:0px; y:52px; width:{AREA_W}px; height:{}px; z:50; color:#161721ff;\n",
        HEADER_H + DATA_H
    );
    for (c, column) in view.columns.iter().enumerate() {
        let _ = column;
        s += &format!(
            "#h{c}:color {{ x:{}px; y:{}px; width:{}px; height:{HEADER_H}px; stroke:1; color:#4a4c56ff; back_color:#0f1016ff; rounding:Uniform {{ rounding:12; }}\n",
            l.column_x[c], l.column_y[c], l.box_w
        );
        s += &label("text", 0, 0, l.box_w, HEADER_H, 18, "#e8e8e8ff", "Center");
        s += "}\n";
    }
    s += &format!("#data:empty {{ y:{HEADER_H}px; width:{AREA_W}px; height:{DATA_H}px;\n");
    // 연결선(칸 아래에 깔리도록 먼저)
    for (k, seg) in segments(view, l).iter().enumerate() {
        s += &line(&format!("l{k}"), seg);
    }
    // 승자조·패자조 사이 가로줄(게임 div_col: 2px #4a4c56)
    for (c, y) in l.divider_y.iter().enumerate() {
        if let Some(y) = y {
            s += &format!(
                "#div{c}:image {{ source:\"asset/base/sprite/white\"; ignore_event:true; x:{}px; y:{}px; width:{}px; height:2px; color:#4a4c56ff; }}\n",
                l.column_x[c], y - 1, l.box_w
            );
        }
    }
    let st = style(l);
    for (g, game) in view.games.iter().enumerate() {
        let (x, y) = l.boxes[g];
        s += &label(&format!("g{g}_label"), x, y - LABEL_H, l.box_w, 20, st.label, "#e8e8e8ff", "Left");
        s += &format!(
            "#g{g}:color {{ x:{x}px; y:{y}px; width:{}px; height:{}px; color:#1d1f2cff; rounding:Uniform {{ rounding:12; }}\n",
            l.box_w, l.box_h
        );
        for (t, side) in game.sides.iter().enumerate() {
            // 게임 칸과 같게: 위 팀 줄은 위에, 아래 팀 줄은 아래에 붙인다(가운데 1px 은 구분선)
            let anchor = if t == 0 { "" } else { " anchor_y:1; pivot_y:1;" };
            s += &format!("#t{t}:empty {{ width:{}px; height:{}px;{anchor}\n", l.box_w, st.row);
            // 로고 자리는 늘 그리고(게임 「TBD」 칸도 빈 자리), 로고 그림은 팀이 정해졌을 때만(source 만으론 첫 그림이 보인다).
            // 아주 좁은 칸(8열↑)은 이름이 두 줄로 꺾이지 않게 로고 자리를 뺀다(v0.2.7 1차 인게임: 176px 칸에서 이름 꺾임)
            if st.slot > 0 {
                s += &format!(
                    "#logo_slot:color {{ width:{0}px; height:{0}px; x:{1}px; anchor_y:0.5; pivot_y:0.5; color:#161721ff; rounding:Uniform {{ rounding:{2}; }}\n",
                    st.slot, st.pad, st.round
                );
                if side.team.is_some() {
                    s += &format!(
                        "#logo:image {{ width:{0}px; height:{0}px; anchor_x:0.5; pivot_x:0.5; anchor_y:0.5; pivot_y:0.5; ignore_event:true; source:\"asset/base/aseprite_resources/team_logo\"; }}\n",
                        st.logo
                    );
                }
                s += "}\n";
            }
            let name_x = if st.slot > 0 { st.pad + st.slot + 6 } else { st.pad };
            let name_w = l.box_w - name_x - st.score_w - st.pad - 4;
            s += &label("name", name_x, 0, name_w, st.row, st.text, if side.team.is_some() { "#e8e8e8ff" } else { "#a1a1a1ff" }, "Left");
            s += &format!(
                "#score:label {{ @\"asset/base/style/main#label\"; ignore_event:true; anchor_x:1; pivot_x:1; x:-{}px; width:{}px; height:{}px; align_x:Center; align_y:Center; color:{}; size:{}; text:\"-\"; }}\n",
                st.pad, st.score_w, st.row, if side.won { WIN } else { "#e8e8e8ff" }, st.text
            );
            s += "}\n";
        }
        s += &format!(
            "#divider:image {{ source:\"asset/base/sprite/white\"; ignore_event:true; width:{}px; height:1px; x:10px; anchor_y:0.5; pivot_y:0.5; color:#161721ff; }}\n",
            l.box_w - 20
        );
        s += "}\n";
    }
    s += "}\n}\n";
    s
}

/// 칸 안 크기 — 게임 rank.ui 의 큰 칸·작은 칸 값을 쓰고, 그보다 낮은 칸(열·경기가 많아 줄임)은 작은 칸 비율로 줄인다
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// 팀 한 줄 높이
    pub row: i32,
    /// 로고 자리(정사각) · 로고 그림 · 모서리
    pub slot: i32,
    pub logo: i32,
    pub round: i32,
    /// 왼쪽·오른쪽 여백
    pub pad: i32,
    pub score_w: i32,
    /// 팀 이름·점수 글자 · 칸 위 「N경기」 글자
    pub text: i32,
    pub label: i32,
}

pub fn style(l: &Layout) -> Style {
    let row = l.box_h / 2;
    if l.box_w >= LARGE_MIN_W && l.box_h >= FULL_BOX_H {
        // league_playoff: 줄 53 · 로고 자리 40(x 10 · 모서리 8) · 로고 32 · 이름 x 56 · 글자 18 · 점수 40(x -10)
        return Style { row, slot: 40, logo: 32, round: 8, pad: 10, score_w: 40, text: 18, label: 18 };
    }
    if l.box_w < NARROW_W {
        return Style { row, slot: 0, logo: 0, round: 6, pad: 8, score_w: 28, text: if row >= 36 { 15 } else { 14 }, label: 15 };
    }
    // tournament_double_elim: 줄 43 · 로고 자리 32(x 8 · 모서리 6) · 로고 26 · 이름 x 46 · 글자 16 · 점수 30(x -8)
    let slot = (32 * row / 43).clamp(18, 32);
    Style { row, slot, logo: slot * 26 / 32, round: 6, pad: 8, score_w: 30, text: if row >= 36 { 16 } else { 14 }, label: 16 }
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
            let score = side.score.map_or_else(|| "-".to_string(), |n| n.to_string());
            client.ui_set_text(&format!("{row}.score"), &score);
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

/// ★v0.2.16(12-09) 일정 한 단계 지연 진단(`cpo_debug.txt` 있을 때만 · ~2초마다 · 바뀔 때만 한 줄).
/// 마지막 적용이 서버에 쓴 경기(season::LAST_APPLIED)를 클라이언트 쪽 경기 사본과 날짜(앞 10자)·team1·team2 로 대조한다.
/// stale 이 남아 있으면 「달력이 옛 사본을 그린다」는 뜻이다.
/// ⚠클라에서 kind `Match`(14)는 다른 맵(+0xf8e0 · 0x368B 기록)이다 — 일정 사본은 `MatchNormal`(5 · 키 변형 1 · +0xf8b0).
pub fn schedule_probe(client: &StableClient<'_>, frame: u64) {
    if !debug_on() || frame % 120 != 0 {
        return;
    }
    let Some(line) = schedule_counts(client) else { return };
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last != line {
        debug(&format!("sched_probe {line}"));
        *last = line;
    }
}

/// 서버가 쓴 경기 ↔ 클라 사본 대조 한 줄 (적용 기록이 없으면 None)
fn schedule_counts(client: &StableClient<'_>) -> Option<String> {
    use mod_api_stable::RecordKindV1 as Kind;
    let written = crate::season::LAST_APPLIED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if written.is_empty() {
        return None;
    }
    let (mut same, mut stale, mut missing) = (0usize, 0usize, 0usize);
    let mut samples = vec![];
    for (id, date, team1, team2) in &written {
        let Some(seen) = client.record_get_json(Kind::MatchNormal, *id, "")
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()) else {
            missing += 1;
            continue;
        };
        let seen_date = seen.get("date").and_then(|d| d.as_str()).unwrap_or("");
        let ok = seen_date.get(..10) == date.get(..10) && seen.get("team1") == Some(team1) && seen.get("team2") == Some(team2);
        if ok {
            same += 1;
        } else {
            stale += 1;
            if samples.len() < 4 {
                samples.push(format!("{id}: client {} {} vs {} / server {} {} vs {}",
                    seen_date.get(..10).unwrap_or("?"), seen.get("team1").map_or("?".into(), |v| v.to_string()),
                    seen.get("team2").map_or("?".into(), |v| v.to_string()), date.get(..10).unwrap_or("?"), team1, team2));
            }
        }
    }
    Some(format!("applied={} same={same} stale={stale} missing={missing} {samples:?}", written.len()))
}

/// ★v0.2.16(12-09 · 네이티브) 적용 결과를 받은 프레임(클라 스레드 post_update)에서 클라 경기 사본의 기존 항목을 서버 값으로 덮고
/// 상태 줄에 붙일 일정 안내를 돌려준다 — 다 덮었으면 「바로 갱신」, 아니면 「저장 → 껐다 켜기」(fallback).
/// 진단(`cpo_debug.txt`): 덮기 전·후 stale 수를 `sched_fix` 한 줄로 남긴다.
pub fn refresh_schedule(client: &StableClient<'_>) -> String {
    let raw = std::mem::take(&mut *crate::season::SERVER_RAW.lock().unwrap_or_else(|e| e.into_inner()));
    if raw.is_empty() && crate::season::LAST_APPLIED.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        return String::new(); // 일정을 안 쓴 결과(예: 다음 시즌 규칙만 저장) — 붙일 안내 없음
    }
    let before = if debug_on() { schedule_counts(client) } else { None };
    // ★v0.2.17 치워 둔 남는 경기(parked)는 클라 사본에 있으면 덮고(달력에서 사라짐), 없으면 그만이다(서버가 그 달에 안 보낸다)
    let (parked, required): (Vec<_>, Vec<_>) = raw.into_iter().partition(|(_, _, parked)| *parked);
    let strip = |list: Vec<(usize, [u8; 0xa0], bool)>| list.into_iter().map(|(id, bytes, _)| (id, bytes)).collect::<Vec<_>>();
    let (parked, required) = (strip(parked), strip(required));
    let result = crate::native::refresh_client_matches(client, &required);
    let park = crate::native::refresh_client_matches(client, &parked);
    if debug_on() {
        debug(&format!("sched_fix {result:?} park={park:?} raw={} before=[{}] after=[{}]", required.len() + parked.len(),
            before.unwrap_or_default(), schedule_counts(client).unwrap_or_default()));
    }
    let required_done = result.is_ok_and(|fix| fix.wanted == 0 || fix.complete());
    let parked_done = park.is_ok_and(|fix| fix.skipped == 0);
    if required_done && parked_done && !(required.is_empty() && parked.is_empty()) {
        crate::lang::l("일정 화면도 바로 갱신했습니다.", "The schedule screen is updated too.").to_string()
    } else {
        crate::lang::l("일정 화면은 저장한 뒤 게임을 껐다 켜야 갱신됩니다.", "Save, then quit and restart the game to refresh the schedule screen.").to_string()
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
        STOCK.map(|(_, s)| client.ui_visible(&format!("{RANK}.{s}"))),
    ) };
    if probe != overlay.last_probe {
        debug(&probe);
        overlay.last_probe = probe;
    }
    // 순위 화면 리그 플레이오프·국제대회 녹아웃을 열 때와 보는 동안 ~5초마다 서버에 대진표 새로 고침을 요청한다(경기 결과 반영)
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
            "target={target:?} views={:?} rank_exists={:?} rank_visible={:?} children={:?} group_children={:?} dropdown={:?}",
            views.iter().map(|v| (v.cup, v.no_groups, v.groups, v.competition, v.games.len())).collect::<Vec<_>>(),
            client.ui_exists(RANK), client.ui_visible(RANK), client.ui_child_names(RANK),
            client.ui_child_names(&format!("{RANK}.tournament_group")),
            client.ui_dropdown_selected_item(&format!("{RANK}.sub_selector.sub_dropdown")),
        )); }
    }
    trim_groups(client, overlay, spare_group_slots(views, target));
    let view = target.and_then(|(tag, competition)| views.iter().find(|v| matches(v, tag, competition)));
    let Some(view) = view else {
        if overlay.key.is_some() || !overlay.hidden.is_empty() || client.ui_exists(&root()) {
            clear(client, overlay, target.map(|(tag, _)| tag));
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
        Game { label: String::new(), sides: [side(Some(1)), side(Some(2))], feeds, from_loser: [false; 2] }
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
            competition: 0, cup: false, no_groups: false, groups: 0, games,
            columns: vec![
                Column { title: "R1".into(), games: vec![0, 1, 2, 3], section: 0 },
                Column { title: "R2".into(), games: vec![4, 5], section: 0 },
                Column { title: "F".into(), games: vec![6], section: 0 },
            ],
        };
        let l = layout(&view);
        // 3열 = 게임 tournament_knockout 칸(480×107 · 열 칸 가운데)
        assert_eq!(l.box_w, 480);
        assert_eq!(l.box_h, 107);
        assert_eq!(l.column_x, vec![26, 559, 1092]);
        assert_eq!(style(&l).slot, 40);
        for &(x, y) in &l.boxes {
            assert!(x >= 0 && x + l.box_w <= AREA_W);
            assert!(y >= LABEL_H && y + l.box_h <= DATA_H, "y {y}");
        }
        let centre = |g: usize| l.boxes[g].1 + l.box_h / 2;
        // 4강 칸은 넘겨주는 두 칸의 가운데 근처, 결승은 4강 두 칸의 가운데
        assert!((centre(4) - (centre(0) + centre(1)) / 2).abs() <= 2);
        assert!((centre(6) - (centre(4) + centre(5)) / 2).abs() <= 2);
    }

    /// ★v0.2.11 칸 소스: 괄호 짝 · 팀이 정해진 줄만 로고 그림 · 모든 줄에 로고 자리·점수 · 패자조 열 가로줄
    #[test]
    fn source_draws_logo_slots_scores_and_band_divider() {
        let mut lower = game([Some(0), Some(1)]);
        lower.from_loser = [true, true];
        lower.sides[1].team = None;
        let view = View {
            competition: 0, cup: true, no_groups: false, groups: 0,
            games: vec![game([None, None]), game([None, None]), lower, game([Some(0), Some(1)])],
            columns: vec![
                Column { title: "R1".into(), games: vec![0, 1, 2], section: 0 },
                Column { title: "F".into(), games: vec![3], section: 0 },
            ],
        };
        let l = layout(&view);
        let src = source(&view, &l);
        let depth = src.chars().fold(0i32, |d, c| match c { '{' => d + 1, '}' => { assert!(d > 0); d - 1 }, _ => d });
        assert_eq!(depth, 0);
        assert_eq!(src.matches("#logo_slot:color").count(), 8);
        assert_eq!(src.matches("#logo:image").count(), 7);
        assert_eq!(src.matches("#score:label").count(), 8);
        assert!(src.contains("#div0:image") && !src.contains("#div1:image"));
    }

    /// ★v0.2.13 tag 2(그룹 스테이지)는 조 없는 국제대회 대진표만 덮는다 — 조가 있으면 게임 조별 표, 리그 대진표는 tag 1 만
    #[test]
    fn group_stage_tag_draws_only_cups_without_groups() {
        let view = |cup, no_groups| View { competition: 7, cup, no_groups, groups: 0, games: vec![], columns: vec![] };
        let knockout_cup = view(true, true);
        assert!(matches(&knockout_cup, 2, 7) && matches(&knockout_cup, 3, 7));
        assert!(!matches(&knockout_cup, 1, 7) && !matches(&knockout_cup, 2, 8));
        let group_cup = view(true, false);
        assert!(!matches(&group_cup, 2, 7) && matches(&group_cup, 3, 7));
        let league = view(false, false);
        assert!(matches(&league, 1, 7) && !matches(&league, 2, 7) && !matches(&league, 3, 7));
    }

    /// ★v0.2.14 남는 조 칸: tag 2 + 모드 조별 규칙 대회 + 조 1~3개일 때만 `조 수..4`. 4조·조 없음·다른 tag·다른 대회는 안 숨김.
    #[test]
    fn spare_group_slots_only_for_group_cups_with_fewer_than_four_groups() {
        let view = |competition, cup, no_groups, groups| View { competition, cup, no_groups, groups, games: vec![], columns: vec![] };
        let views = [view(7, true, false, 2), view(8, true, false, 4), view(9, true, true, 0), view(7, false, false, 0), view(10, true, false, 1)];
        assert_eq!(spare_group_slots(&views, Some((2, 7))), 2..4);
        assert_eq!(spare_group_slots(&views, Some((2, 10))), 1..4);
        assert!(spare_group_slots(&views, Some((3, 7))).is_empty(), "녹아웃 화면은 조별 틀을 안 씀");
        assert!(spare_group_slots(&views, Some((1, 7))).is_empty(), "같은 id 의 리그 대진표는 무관");
        assert!(spare_group_slots(&views, Some((2, 8))).is_empty(), "4조면 남는 칸 없음");
        assert!(spare_group_slots(&views, Some((2, 9))).is_empty(), "조 없는 대회는 v0.2.13 대진표가 덮음");
        assert!(spare_group_slots(&views, Some((2, 11))).is_empty(), "모드 규칙 없는 대회(바닐라 4조)");
        assert!(spare_group_slots(&views, None).is_empty());
    }

    #[test]
    fn eight_match_columns_shrink_boxes_without_overlap() {
        let games: Vec<Game> = (0..8).map(|_| game([None, None])).collect();
        let view = View {
            competition: 0, cup: false, no_groups: false, groups: 0, games,
            columns: vec![Column { title: "S1".into(), games: (0..8).collect(), section: 0 }],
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
