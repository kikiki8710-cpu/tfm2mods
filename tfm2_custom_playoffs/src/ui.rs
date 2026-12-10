use crate::format::{self, Bracket, Format, Preset, Seed, Slot};
use crate::native::Dropdowns;
use crate::presets::{self, Kind as PresetKind, Library};
use crate::tournament::{entrant_count, CupSeed, PlayIn, MAX_CUP_ENTRANTS, MAX_PLAY_IN_TEAMS};
use crate::{Bridge, Competition, Request, SavedFormat, Target, Timing, COMMAND, LIST_COMMAND};
use mod_api_stable::{ClientSceneKindV1, StableClient, StableExtension};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static FRAME: AtomicU64 = AtomicU64::new(0);
static LANG_GEN: AtomicU64 = AtomicU64::new(0);

const OPTIONS: &str = "pause_ui.option.option";
const CONTENTS: &str = "pause_ui.option.option.contents";
const ROOT: &str = "pause_ui.option.option.playoff_editor";
const PANEL: &str = "pause_ui.option.option.playoff_editor.panel";
const ROWS: [&str; 3] = ["league_rule", "cup_rule", "group_stage_rule"];
const PAGE: usize = 8;
/// ★v0.2.12 프리셋 관리 창 한 쪽의 줄 수
const PRESET_ROWS: usize = 10;
const BEST_OF: [u8; 4] = [1, 3, 5, 7];

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Opening,
    Bracket,
    Qualifiers,
    PlayIn,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Target,
    Preset,
    Entrants,
    Knockout,
    Setting(usize),
    Group(usize, usize),
    Swiss(usize, usize),
    Slot(bool, usize, usize),
    BestOf(bool, usize),
    Region(usize),
    Rank(usize),
    PlayInMode,
    PlayInTeams,
    PlayInSeed,
    PlayInSeed2,
    SeedMode,
}

#[derive(Clone)]
enum Choice {
    Current,
    Target(Target),
    Format(Format),
    /// 프리셋(기본·내 프리셋) — 국제대회 편집이면 저장된 플레이인도 함께
    Preset(Format, Option<PlayIn>),
    Entrants(Seed),
    Knockout(bool),
    Setting(usize, u8),
    Seed(Seed),
    Slot(Slot),
    BestOf(u8),
    Region(Option<usize>),
    Rank(Seed),
    /// (더블 엘리미네이션, 2팀 진출) · None = 플레이인 없음
    PlayInMode(Option<(bool, bool)>),
    PlayInTeams(Seed),
    PlayInSeed(Seed),
    PlayInSeed2(Seed),
    SeedMode(bool),
}

struct Dropdown {
    path: String,
    field: Field,
    choices: Vec<(String, Choice)>,
    selected: usize,
}

#[derive(Clone, PartialEq, Eq)]
struct Draft {
    target: Target,
    format: Format,
    qualifiers: Vec<CupSeed>,
    play_in: Option<PlayIn>,
    /// 자유 지정이면 true, 게임 기준이면 false
    free: bool,
    /// 게임이 이 대회에 배정한 (리그, 순위) 자리 · 모르면 None
    berths: Option<Vec<(usize, Seed)>>,
}

impl Draft {
    /// 게임 기준이고 게임 배정을 알 때 그 자리 목록
    fn game_berths(&self) -> Option<&[(usize, Seed)]> {
        if self.free || !matches!(self.target, Target::Cup(_)) {
            return None;
        }
        self.berths.as_deref().filter(|berths| !berths.is_empty())
    }

    /// 게임 기준으로 바꿀 때: 게임 배정 밖 자리를 아직 안 쓴 배정 자리로 바꾼다.
    fn fit_to_berths(&mut self) {
        let Some(berths) = self.game_berths().map(<[_]>::to_vec) else {
            return;
        };
        let inside = |seed: &CupSeed| match *seed {
            CupSeed::League { id, rank } => berths.contains(&(id, rank)),
            CupSeed::Default(_) => false,
        };
        let mut used: Vec<CupSeed> = vec![];
        for index in 0..self.qualifiers.len() {
            let current = self.qualifiers[index];
            let current = match current {
                CupSeed::Default(n) => berths
                    .get(usize::from(n).wrapping_sub(1))
                    .map(|&(id, rank)| CupSeed::League { id, rank })
                    .unwrap_or(current),
                _ => current,
            };
            let keep = inside(&current) && !used.contains(&current);
            let pick = if keep {
                current
            } else {
                match berths
                    .iter()
                    .map(|&(id, rank)| CupSeed::League { id, rank })
                    .find(|seed| !used.contains(seed) && !self.qualifiers[index + 1..].contains(seed))
                {
                    Some(seed) => seed,
                    None => current,
                }
            };
            used.push(pick);
            self.qualifiers[index] = pick;
        }
    }

    fn with_format(&mut self, format: Format) {
        self.format = format;
        if let Some(stage) = &mut self.play_in {
            let main = self.format.entrants();
            stage.main_seed = stage.main_seed.min(main);
            if let Some(second) = &mut stage.second_seed {
                *second = (*second).min(main);
                if *second == stage.main_seed {
                    *second = if stage.main_seed > 1 { stage.main_seed - 1 } else { 2 };
                }
            }
        }
        self.resize_qualifiers();
    }

    fn resize_qualifiers(&mut self) {
        let count = entrant_count(&self.format, self.play_in.as_ref());
        self.qualifiers.truncate(count);
        if let Some(berths) = self.game_berths().map(<[_]>::to_vec) {
            for (id, rank) in berths {
                if self.qualifiers.len() == count {
                    break;
                }
                let berth = CupSeed::League { id, rank };
                if !self.qualifiers.contains(&berth) {
                    self.qualifiers.push(berth);
                }
            }
        }
        for seed in 1..=MAX_CUP_ENTRANTS {
            if self.qualifiers.len() == count {
                break;
            }
            let berth = CupSeed::Default(seed);
            if !self.qualifiers.contains(&berth) {
                self.qualifiers.push(berth);
            }
        }
    }

    fn bracket(&self, play_in: bool) -> &Bracket {
        if play_in {
            &self.play_in.as_ref().unwrap().bracket
        } else {
            self.format.bracket()
        }
    }

    fn bracket_mut(&mut self, play_in: bool) -> &mut Bracket {
        if play_in {
            &mut self.play_in.as_mut().unwrap().bracket
        } else {
            self.format.bracket_mut()
        }
    }

    fn validate(&self) -> Result<(), String> {
        self.format.validate()?;
        if let Some(stage) = &self.play_in {
            stage.validate(self.format.entrants())?;
        }
        if let Some(berths) = self.game_berths() {
            let outside = self.qualifiers.iter().any(|seed| match *seed {
                CupSeed::League { id, rank } => !berths.contains(&(id, rank)),
                CupSeed::Default(_) => true,
            });
            if self.qualifiers.len() > berths.len() || outside {
                return Err(crate::tr!(
                    "게임이 정한 진출 자리는 {}개입니다. 참가 자리를 줄이거나 선발 방식을 자유 지정으로 바꾸세요.", "The game gives {} berths. Use fewer entrant slots or switch the selection mode to Free pick.",
                    berths.len()
                ));
            }
        }
        Ok(())
    }

    fn change_qualifier(&mut self, index: usize, next: CupSeed) {
        if let Some(prior) = self.qualifiers.iter().position(|seed| *seed == next) {
            self.qualifiers.swap(prior, index);
        } else {
            self.qualifiers[index] = next;
        }
    }
}

struct State {
    catalog: Vec<Competition>,
    draft: Option<Draft>,
    baseline: Option<Draft>,
    undo: Option<Draft>,
    drafts: Vec<(Draft, Option<Draft>)>,
    active: [Option<Target>; 2],
    view: View,
    page: usize,
    dropdowns: Vec<Dropdown>,
    fields: Vec<(String, Field, String)>,
    refresh_dropdowns: bool,
    visible: bool,
    options_open: bool,
    open_after_list: Option<usize>,
    queued: Option<u64>,
    wait: Option<Instant>,
    status: String,
    last_error: Option<String>,
    /// ★v0.2.12 상태 아래 둘째 줄(일괄 적용 결과·확인 안내) — 비어 있으면 적용 시점 안내
    note: String,
    /// ★v0.2.12 두 번 눌러 확정하는 동작(다른 동작을 하면 풀린다)
    confirm: Option<Confirm>,
    library: Library,
    library_error: Option<String>,
    presets_open: bool,
    preset_page: usize,
    preset_pick: Option<usize>,
    preset_status: String,
}

#[derive(Clone, PartialEq, Eq)]
enum Confirm {
    AllLeagues,
    Remove(PresetKind),
    Overwrite(String),
}

impl Default for State {
    fn default() -> Self {
        Self {
            catalog: vec![],
            draft: None,
            baseline: None,
            undo: None,
            drafts: vec![],
            active: [None; 2],
            view: View::Opening,
            page: 0,
            dropdowns: vec![],
            fields: vec![],
            refresh_dropdowns: true,
            visible: false,
            options_open: false,
            open_after_list: None,
            queued: None,
            wait: None,
            status: String::new(),
            last_error: None,
            note: String::new(),
            confirm: None,
            library: Library::default(),
            library_error: None,
            presets_open: false,
            preset_page: 0,
            preset_pick: None,
            preset_status: String::new(),
        }
    }
}

impl State {
    fn select(&mut self, target: Target) {
        if self
            .draft
            .as_ref()
            .is_some_and(|draft| draft.target == target)
        {
            return;
        }
        let Some(entry) = self.catalog.iter().find(|entry| entry.target == target) else {
            return;
        };
        let cup = matches!(target, Target::Cup(_));
        let (format, qualifiers) = entry
            .saved
            .as_ref()
            .map(|saved| (saved.format.clone(), saved.qualifiers.clone()))
            .unwrap_or_else(|| {
                (
                    if cup {
                        Preset::WorldsGroups.format()
                    } else {
                        Format::Knockout {
                            bracket: format::seeded_bracket(entry.capacity.clamp(2, 6), 5, false),
                        }
                    },
                    vec![],
                )
            });
        let mut draft = Draft {
            target,
            format: format.clone(),
            qualifiers,
            play_in: entry.saved.as_ref().and_then(|saved| saved.play_in.clone()),
            free: entry.saved.as_ref().is_some_and(|saved| saved.free),
            berths: entry.berths.as_ref().map(|berths| berths.slots.clone()),
        };
        draft.with_format(format);
        draft.fit_to_berths();
        if self.dirty() {
            if let Some(draft) = self.draft.take() {
                self.drafts.push((draft, self.undo.take()));
            }
        }
        self.baseline = Some(draft.clone());
        self.undo = None;
        if let Some(index) = self
            .drafts
            .iter()
            .position(|(draft, _)| draft.target == target)
        {
            let (remembered, undo) = self.drafts.swap_remove(index);
            draft = remembered;
            self.undo = undo;
        }
        self.draft = Some(draft);
        self.active[usize::from(cup)] = Some(target);
        self.page = 0;
        self.view = if cup { View::Qualifiers } else { View::Opening };
        self.status = self.last_error.clone().unwrap_or_default();
        self.note.clear();
    }

    fn dirty(&self) -> bool {
        self.draft != self.baseline
    }

    fn remember_change(&mut self, previous: Draft) {
        if let Some(draft) = &self.draft {
            if *draft != previous {
                self.undo = Some(previous);
                self.status.clear();
                self.note.clear();
            }
        }
    }

    fn target(&self, cup: bool) -> Option<Target> {
        let mut entries = self
            .catalog
            .iter()
            .filter(|entry| matches!(entry.target, Target::Cup(_)) == cup);
        self.active[usize::from(cup)]
            .filter(|target| self.entry(*target).is_some())
            .or_else(|| {
                entries
                    .clone()
                    .find(|entry| entry.saved.is_some())
                    .or_else(|| entries.next())
                    .map(|entry| entry.target)
            })
    }
    fn entry(&self, target: Target) -> Option<&Competition> {
        self.catalog.iter().find(|entry| entry.target == target)
    }
}

pub struct Editor {
    bridge: Arc<Mutex<Bridge>>,
    state: Arc<Mutex<State>>,
    handlers: Mutex<Vec<String>>,
    /// ★v0.2.6 순위 화면 대진표
    overlay: Mutex<crate::bracket::Overlay>,
}

impl Editor {
    pub fn new(bridge: Arc<Mutex<Bridge>>) -> Self {
        Self {
            bridge,
            state: Default::default(),
            handlers: Default::default(),
            overlay: Default::default(),
        }
    }
}

fn label(id: &str, x: i32, y: i32, width: i32, height: i32, size: i32, value: &str) -> String {
    format!("#{id}:label {{ @\"asset/base/style/main#label\"; ignore_event:true; x:{x}px; y:{y}px; width:{width}px;
        height:{height}px; size:{size}; align_y:Center; text:\"{value}\"; }}\n")
}

fn button(id: &str, x: i32, y: i32, width: i32, height: i32, value: &str) -> String {
    format!("#{id}:color_icon_button {{ @\"asset/base/style/main#tertiary_button\";
        x:{x}px; y:{y}px; width:{width}px; height:{height}px;
        #caption:label {{ @\"asset/base/style/main#bold_label\"; ignore_event:true;
        width:100%; height:100%; size:16; align_x:Center; align_y:Center; text:\"{value}\"; }} }}\n")
}

fn dropdown(id: &str, x: i32, y: i32, width: i32, height: i32) -> String {
    format!(
        "#{id}:dropdown {{ @\"asset/base/style/main#dropdown\";
        x:{x}px; y:{y}px; width:{width}px; height:{height}px; max_items_height:280;
        text:{{ size:16; }} item_text:{{ size:16; }}
        text_layout:{{ x:12px; y:6px; width:{}px; height:28px; }}
        item_layout:{{ x:2px; width:{}px; height:34px; }}
        item_text_layout:{{ x:12px; y:3px; width:{}px; height:28px; }} }}\n",
        width - 36,
        width - 4,
        width - 38
    )
}

fn popup_source() -> String {
    let mut source = String::from(
        r#"playoff_editor:empty { width:100%; height:100%; z:600; visible:false;
      #shade:color_icon_button { width:100%; height:100%; btn:{ color:#00000080; } }
      #panel:color { width:1110px; height:892px; anchor_x:0.5; anchor_y:0.5; pivot_x:0.5; pivot_y:0.5;
        color:#161721ff; rounding:Uniform { rounding:12; }
    "#,
    );
    source += &label("title", 24, 12, 810, 34, 22, crate::lang::l("대회 규칙 편집", "Edit Competition Rules"));
    for (id, x, width, value) in [
        ("domestic", 24, 186, crate::lang::l("국내 리그", "Domestic League")),
        ("international", 221, 186, crate::lang::l("국제대회", "International")),
        ("presets_open", 754, 210, crate::lang::l("프리셋 관리", "Manage Presets")),
        ("close", 976, 110, crate::lang::l("닫기", "Close")),
    ] {
        source += &button(id, x, 55, width, 38, value);
    }
    for (id, x, width, value) in [
        ("target", 24, 306, crate::lang::l("편집할 대회", "Competition")),
        ("preset", 344, 306, crate::lang::l("진행 방식 · 프리셋", "Format · Preset")),
        ("entrants", 664, 128, crate::lang::l("참가 팀 수", "Teams")),
        ("knockout", 806, 280, crate::lang::l("플레이오프 방식", "Playoff Bracket")),
    ] {
        source += &label(&format!("{id}_label"), x, 103, width, 22, 14, value);
        source += &dropdown(id, x, 128, width, 40);
    }
    for i in 0..4 {
        let x = 24 + i * 267;
        source += &label(&format!("setting{i}_label"), x, 179, 250, 24, 14, "");
        source += &dropdown(&format!("setting{i}"), x, 206, 250, 38);
    }
    for (id, x, title) in [
        ("play_in_mode", 24, crate::lang::l("플레이인 진행 방식", "Play-in Format")),
        ("play_in_teams", 291, crate::lang::l("플레이인 참가 팀 수", "Play-in Teams")),
        ("play_in_seed", 558, crate::lang::l("우승팀이 들어갈 본선 자리", "Main-stage Slot for the Winner")),
        ("play_in_seed2", 825, crate::lang::l("2번 진출팀이 들어갈 본선 자리", "Main-stage Slot for Qualifier 2")),
    ] {
        source += &label(&format!("{id}_label"), x, 179, 250, 24, 14, title);
        source += &dropdown(id, x, 206, 250, 38);
    }
    source += &label("seed_mode_label", 24, 179, 250, 24, 14, crate::lang::l("참가팀 선발 방식", "Entrant Selection"));
    source += &dropdown("seed_mode", 24, 206, 250, 38);
    for line in 0..3 {
        source += &label(&format!("seed_info{line}"), 291, 180 + line * 24, 795, 24, 14, "");
    }
    for (id, x, value) in [
        ("qualifiers", 24, crate::lang::l("참가팀", "Entrants")),
        ("play_in", 294, crate::lang::l("플레이인", "Play-in")),
        ("opening", 564, crate::lang::l("조 편성", "Groups")),
        ("bracket", 834, crate::lang::l("플레이오프 대진", "Playoff Bracket")),
    ] {
        source += &button(id, x, 261, 252, 38, value);
    }
    source += &label("list_title", 24, 299, 1062, 22, 17, "");
    for (id, x, width) in [
        ("row_heading", 24, 155),
        ("a_heading", 190, 366),
        ("b_heading", 568, 366),
        ("bo_heading", 946, 140),
    ] {
        source += &label(id, x, 322, width, 18, 15, "");
    }
    for row in 0..PAGE {
        let y = 341 + row as i32 * 48;
        source += &format!("#row{row}:empty {{ y:{y}px; width:1110px; height:40px;\n");
        source += &label("caption", 24, 0, 155, 40, 16, "");
        for (id, x, width) in [("a", 190, 366), ("b", 568, 366), ("bo", 946, 140)] {
            source += &dropdown(id, x, 0, width, 38);
        }
        source += "}\n";
    }
    for (id, x, width, value) in [
        ("prev", 24, 95, crate::lang::l("이전", "Prev")),
        ("next", 131, 95, crate::lang::l("다음", "Next")),
        ("export", 662, 208, crate::lang::l("JSON 내보내기", "Export JSON")),
        ("load", 878, 208, crate::lang::l("JSON 가져오기", "Import JSON")),
    ] {
        source += &button(id, x, 733, width, 36, value);
    }
    source += &label("page", 242, 733, 408, 36, 15, "");
    source += &label("status", 24, 774, 1062, 25, 17, "");
    source += &label("apply_hint", 24, 800, 1062, 22, 15, "");
    source += &button("undo", 24, 828, 202, 43, crate::lang::l("마지막 변경 취소", "Undo Last Change"));
    source += &button("all_leagues", 236, 828, 374, 43, "");
    source += &format!(
        r##"#apply:color_icon_button {{ @"asset/base/style/main#secondary_button"; x:620px; y:828px; width:466px; height:43px;
      #caption:label {{ @"asset/base/style/main#bold_label"; ignore_event:true; width:100%; height:100%;
        color:#142523ff; size:17; align_x:Center; align_y:Center; text:"{}"; }} }}"##,
        crate::lang::l("규칙 적용", "Apply Rules")
    );
    source += &label("locked", 620, 828, 466, 43, 17, "");
    source += &presets_source();
    source += "}\n}\n";
    source
}

/// ★v0.2.12 프리셋 관리 창 — 편집 창 패널을 통째로 덮는다(뒤의 드롭다운은 덮개 버튼이 클릭을 먹는다).
fn presets_source() -> String {
    let mut source = String::from(
        "#presets:empty { width:100%; height:100%; visible:false;
        #shade:color_icon_button { width:100%; height:100%; btn:{ color:#161721ff; rounding:Uniform { rounding:12; } } }\n",
    );
    source += &label("title", 24, 12, 700, 34, 22, crate::lang::l("프리셋 관리", "Manage Presets"));
    source += &button("back", 976, 55, 110, 38, crate::lang::l("돌아가기", "Back"));
    source += &label(
        "help", 24, 55, 930, 38, 15,
        crate::lang::l("프리셋을 고르면 편집 중인 설정에 불러오거나 제거할 수 있습니다.", "Pick a preset to load it into the editor or remove it."),
    );
    source += &label(
        "list_head", 24, 103, 620, 22, 14,
        crate::lang::l("프리셋 목록 · 기본 프리셋은 제거해도 되살릴 수 있습니다.", "Presets · removed built-in presets can be restored."),
    );
    for row in 0..PRESET_ROWS {
        let y = 132 + row as i32 * 46;
        source += &format!(
            r##"#p{row}:color_icon_button {{ @"asset/base/style/main#tertiary_button"; x:24px; y:{y}px; width:620px; height:40px;
        #name:label {{ @"asset/base/style/main#bold_label"; ignore_event:true; x:14px; width:360px; height:100%; size:16; align_y:Center; text:""; }}
        #detail:label {{ @"asset/base/style/main#label"; ignore_event:true; x:382px; width:228px; height:100%; size:14; align_y:Center; text:""; }} }}
"##
        );
    }
    for (id, x, width, value) in [
        ("prev", 24, 95, crate::lang::l("이전", "Prev")),
        ("next", 131, 95, crate::lang::l("다음", "Next")),
    ] {
        source += &button(id, x, 598, width, 36, value);
    }
    source += &label("page", 242, 598, 400, 36, 15, "");
    for (id, y, height, size, value) in [
        ("sel_head", 103, 22, 14, crate::lang::l("선택한 프리셋", "Selected preset")),
        ("sel_name", 130, 30, 19, ""),
        ("sel_kind", 162, 22, 14, ""),
        ("sel_line1", 186, 22, 14, ""),
        ("sel_line2", 210, 22, 14, ""),
        ("cur_head", 348, 22, 14, crate::lang::l("지금 편집 중인 설정", "Settings in the editor")),
        ("cur_line1", 374, 22, 14, ""),
        ("cur_line2", 398, 22, 14, ""),
        ("name_head", 434, 22, 14, crate::lang::l("새 프리셋 이름", "New preset name")),
    ] {
        source += &label(id, 668, y, 418, height, size, value);
    }
    source += &button("load", 668, 242, 418, 40, crate::lang::l("편집 중인 설정에 불러오기", "Load into the Editor"));
    source += &button("remove", 668, 290, 418, 40, "");
    source += &format!(
        r##"#name:text_edit {{ @"asset/base/style/main#text_edit"; x:668px; y:460px; width:418px; height:42px;
        size:17; max_length:{}; align_y:Center; padding:{{ left:12px; right:8px; top:2px; bottom:2px; }} placeholder:"{}"; }}
"##,
        presets::MAX_NAME,
        crate::lang::l("비워 두면 「내 프리셋 1」처럼 이름이 붙습니다", "Leave empty to name it My preset 1")
    );
    source += &button("add", 668, 512, 418, 40, "");
    source += &button("restore", 668, 598, 418, 36, "");
    source += &label("status", 24, 650, 1062, 25, 17, "");
    source += &label(
        "file", 24, 680, 1062, 22, 14,
        crate::lang::l("프리셋은 모드 폴더의 presets.json 에 저장되어 모든 세이브에서 함께 씁니다.", "Presets are saved in presets.json in the mod folder and shared by every save."),
    );
    source += "}\n";
    source
}

fn path(id: &str) -> String {
    format!("{PANEL}.{id}")
}
fn node_text(client: &mut StableClient<'_>, path: &str, value: &str) {
    if client.ui_text(path).as_deref() != Some(value) {
        client.ui_set_text(path, value);
    }
}
fn text(client: &mut StableClient<'_>, id: &str, value: &str) {
    node_text(client, &path(id), value);
}
/// 플레이인 진행 방식 목록 글자
fn play_in_mode_caption(double: bool, two: bool) -> String {
    match (double, two) {
        (false, false) => crate::lang::l("싱글 엘리미네이션", "Single elimination").into(),
        (true, false) => crate::lang::l("더블 엘리미네이션", "Double elimination").into(),
        (false, true) => crate::lang::l("싱글 · 2팀 진출", "Single elim · top 2 advance").into(),
        (true, true) => crate::lang::l("더블 · 2팀 진출", "Double elim · top 2 advance").into(),
    }
}

/// 플레이인 최소 팀 수 — 2팀 진출은 결승 두 자리가 모두 앞 경기 결과여야 한다(싱글 3팀은 1번 시드가 바로 결승)
fn play_in_minimum(double: bool, two: bool) -> Seed {
    match (double, two) {
        (false, false) => 2,
        (true, _) => 3,
        (false, true) => 4,
    }
}

fn caption(client: &mut StableClient<'_>, id: &str, value: &str) {
    text(client, &format!("{id}.caption"), value);
}
fn visible(client: &mut StableClient<'_>, id: &str, show: bool) {
    client.ui_set_visible(&path(id), show);
}

fn seed_caption(state: &State, draft: &Draft, seed: Seed) -> String {
    if matches!(draft.target, Target::League(_)) {
        return crate::tr!("{seed}위 팀", "Rank {seed} team");
    }
    let index = match &draft.play_in {
        Some(stage) => match stage.direct_index(seed) {
            Some(index) => index,
            None if stage.second_seed.is_none() => return crate::lang::l("플레이인 우승팀", "Play-in winner").into(),
            None if seed == stage.main_seed => return crate::lang::l("플레이인 1번 진출팀", "Play-in qualifier 1").into(),
            None => return crate::lang::l("플레이인 2번 진출팀", "Play-in qualifier 2").into(),
        },
        None => usize::from(seed) - 1,
    };
    qualifier_caption(state, draft.qualifiers[index])
}

fn qualifier_caption(state: &State, qualifier: CupSeed) -> String {
    match qualifier {
        CupSeed::Default(n) => crate::tr!("기본 시드 {n}번", "Default seed {n}"),
        CupSeed::League { id, rank } => crate::tr!(
            "{} {rank}위", "{} #{rank}",
            state
                .entry(Target::League(id))
                .map_or(crate::lang::l("리그", "League"), |entry| entry.name.as_str())
        ),
    }
}

fn league_name(state: &State, id: usize) -> String {
    state
        .entry(Target::League(id))
        .map_or_else(|| crate::tr!("리그 {id}", "League {id}"), |entry| entry.name.clone())
}

fn seed_mode_caption(free: bool) -> &'static str {
    if free { crate::lang::l("자유 지정", "Free pick") } else { crate::lang::l("게임 기준", "Game berths") }
}

/// 참가팀 탭 위쪽 세 줄: 선발 방식 설명 + 게임이 정한 진출 자리 요약
fn berth_summary(state: &State, draft: &Draft) -> [String; 3] {
    use crate::tournament::BerthSource;
    if draft.free {
        return [
            crate::lang::l("자유 지정: 어느 리그·순위든 넣을 수 있습니다.", "Free pick: any league and rank can be entered.").into(),
            crate::lang::l("게임이 정한 리그별 진출 수를 따르지 않습니다.", "The game's berths per league are not enforced.").into(),
            String::new(),
        ];
    }
    let Some(berths) = state.entry(draft.target).and_then(|entry| entry.berths.as_ref()) else {
        return [
            crate::lang::l("게임 기준: 게임이 뽑은 진출팀 순서(기본 시드)로 채웁니다.", "Game berths: filled with the game's qualifiers in seed order.").into(),
            crate::lang::l("이 세이브에서 게임의 리그별 진출 배정을 읽지 못했습니다.", "Could not read the game's berth allocation from this save.").into(),
            String::new(),
        ];
    };
    let season = |season: u8| if season == 0 { crate::lang::l("봄", "Spring") } else { crate::lang::l("여름", "Summer") };
    let head = match berths.source {
        BerthSource::Drawn => crate::lang::l("게임 기준 · 이번 대회 진출팀", "Game berths · qualified teams of this event").to_string(),
        BerthSource::Season { year, season: s } => crate::tr!("게임 기준 · {year} {} 시즌 배정", "Game berths · {year} {} allocation", season(s)),
        BerthSource::Estimate { year, season: s } => {
            crate::tr!("게임 기준 · 이번 시즌 배정 전 — 최근 배정({year} {})으로 추정", "Game berths · not allocated yet — estimated from {year} {}", season(s))
        }
    };
    let mut parts: Vec<(usize, Seed, Seed)> = vec![];
    for &(id, rank) in &berths.slots {
        match parts.iter_mut().find(|part| part.0 == id) {
            Some(part) => {
                part.1 = part.1.min(rank);
                part.2 = part.2.max(rank);
            }
            None => parts.push((id, rank, rank)),
        }
    }
    let text: Vec<String> = parts
        .iter()
        .map(|&(id, low, high)| {
            let name = league_name(state, id);
            if low == high { crate::tr!("{name} {low}위", "{name} #{low}") } else { crate::tr!("{name} {low}~{high}위", "{name} #{low}-{high}") }
        })
        .collect();
    let half = text.len().div_ceil(2);
    [head, text[..half].join(" · "), text[half..].join(" · ")]
}

fn slot_caption(state: &State, draft: &Draft, slot: Slot, play_in: bool) -> String {
    match slot {
        Slot::Winner(index) => crate::tr!("{index}번 경기 승자", "Winner of match {index}"),
        Slot::Loser(index) => crate::tr!("{index}번 경기 패자", "Loser of match {index}"),
        Slot::Seed(seed) if play_in => qualifier_caption(
            state,
            draft.qualifiers[usize::from(draft.format.entrants()) - draft.play_in.as_ref().map_or(1, PlayIn::advance)
                + usize::from(seed) - 1],
        ),
        Slot::Seed(seed) => match &draft.format {
            Format::Knockout { .. } => seed_caption(state, draft, seed),
            Format::Swiss { .. } => crate::tr!("스위스 진출 {seed}번", "Swiss qualifier {seed}"),
            Format::Groups { groups, .. } => {
                let zero = usize::from(seed) - 1;
                crate::tr!(
                    "{}조 {}위", "Group {} #{}",
                    char::from(b'A' + (zero % groups.len()) as u8),
                    zero / groups.len() + 1
                )
            }
        },
    }
}

struct Row {
    name: String,
    values: [Option<(Field, String)>; 3],
}

fn rows(state: &State, draft: &Draft) -> Vec<Row> {
    match (state.view, &draft.format) {
        (View::Opening, Format::Groups { groups, .. }) => groups
            .iter()
            .enumerate()
            .flat_map(|(group, seeds)| {
                seeds.chunks(2).enumerate().map(move |(row, pair)| Row {
                    name: crate::tr!("{}조", "Group {}", char::from(b'A' + group as u8)),
                    values: std::array::from_fn(|column| {
                        pair.get(column).map(|&seed| {
                            (
                                Field::Group(group, row * 2 + column),
                                seed_caption(state, draft, seed),
                            )
                        })
                    }),
                })
            })
            .collect(),
        (View::Opening, Format::Swiss { first_round, .. }) => first_round
            .iter()
            .enumerate()
            .map(|(index, pair)| Row {
                name: crate::tr!("1라운드 · {}경기", "Round 1 · Match {}", index + 1),
                values: [
                    Some((Field::Swiss(index, 0), seed_caption(state, draft, pair[0]))),
                    Some((Field::Swiss(index, 1), seed_caption(state, draft, pair[1]))),
                    None,
                ],
            })
            .collect(),
        (View::Qualifiers, _) => draft
            .qualifiers
            .iter()
            .enumerate()
            .map(|(index, &selection)| {
                let (region, rank) = match selection {
                    CupSeed::League { id, rank } => (
                        state
                            .entry(Target::League(id))
                            .map_or(crate::lang::l("리그", "League"), |entry| entry.name.as_str()),
                        crate::tr!("{rank}위 팀", "Rank {rank} team"),
                    ),
                    CupSeed::Default(n) => (crate::lang::l("게임 기본 선발", "Game default"), crate::tr!("{n}번 시드", "Seed {n}")),
                };
                let name = if let Some(stage) = &draft.play_in {
                    let direct = stage.direct_seeds(draft.format.entrants());
                    match direct.get(index) {
                        Some(seed) => crate::tr!("본선 {}번", "Main {}", seed),
                        None => crate::tr!("플레이인 {}번", "Play-in {}", index - direct.len() + 1),
                    }
                } else {
                    crate::tr!("{}번", "{}", index + 1)
                };
                Row {
                    name,
                    values: [
                        Some((Field::Region(index), region.into())),
                        Some((Field::Rank(index), rank)),
                        None,
                    ],
                }
            })
            .collect(),
        (View::PlayIn, _) if draft.play_in.is_none() => vec![],
        _ => {
            let play_in = state.view == View::PlayIn;
            draft
                .bracket(play_in)
                .matches
                .iter()
                .enumerate()
                .map(|(index, fixture)| Row {
                    // ★v0.2.15 2팀 진출이면 플레이인 결승은 치르지 않는다 — 두 자리가 곧 본선 진출팀
                    name: if play_in && index + 1 > draft.play_in.as_ref().map_or(usize::MAX, |stage| stage.played().len()) {
                        crate::lang::l("본선 진출 (경기 없음)", "To main stage (not played)").to_string()
                    } else {
                        crate::tr!("{}라운드 · {}경기", "Round {} · Match {}", fixture.round, index + 1)
                    },
                    values: [
                        Some((
                            Field::Slot(play_in, index, 0),
                            slot_caption(state, draft, fixture.slots[0], play_in),
                        )),
                        Some((
                            Field::Slot(play_in, index, 1),
                            slot_caption(state, draft, fixture.slots[1], play_in),
                        )),
                        Some((
                            Field::BestOf(play_in, index),
                            series_caption(fixture.best_of),
                        )),
                    ],
                })
                .collect()
        }
    }
}

fn series_caption(best_of: u8) -> String {
    // 영어는 짧게(경기 길이 칸 폭 140px — "Best of 5 (first to 3)" 은 잘렸다 · 1호기 12-02)
    if !crate::lang::ko() {
        format!("BO{best_of}")
    } else if best_of == 1 {
        "단판 (BO1)".into()
    } else {
        format!("{best_of}전 {}선승", best_of.div_ceil(2))
    }
}

fn settings(format: &Format) -> Vec<(&'static str, String)> {
    match format {
        Format::Knockout { .. } => vec![],
        Format::Groups {
            groups,
            cycles,
            advance_per_group,
            best_of,
            ..
        } => vec![
            (crate::lang::l("조 수", "Groups"), crate::tr!("{}개 조", "{} groups", groups.len())),
            (crate::lang::l("조별 진출", "Advance per Group"), crate::tr!("상위 {advance_per_group}팀", "Top {advance_per_group}")),
            (crate::lang::l("맞대결 횟수", "Round Robins"), crate::tr!("{cycles}회", "{cycles}x")),
            (crate::lang::l("조별 경기", "Group Matches"), series_caption(*best_of)),
        ],
        Format::Swiss {
            advance_wins,
            eliminate_losses,
            best_of,
            decisive_best_of,
            ..
        } => vec![
            (crate::lang::l("진출 기준", "Wins to Advance"), crate::tr!("{advance_wins}승", "{advance_wins} wins")),
            (crate::lang::l("탈락 기준", "Losses to Exit"), crate::tr!("{eliminate_losses}패", "{eliminate_losses} losses")),
            (crate::lang::l("일반 경기", "Regular Matches"), series_caption(*best_of)),
            (crate::lang::l("진출·탈락 결정전", "Decider Matches"), series_caption(*decisive_best_of)),
        ],
    }
}

fn timing(state: &State, target: Target) -> Timing {
    state
        .entry(target)
        .map_or(Timing::Unknown, |entry| entry.timing)
}

fn can_submit(state: &State, draft: &Draft) -> bool {
    state.wait.is_none()
        && !matches!(
            timing(state, draft.target),
            Timing::Started | Timing::Unscheduled
        )
        && (state.dirty()
            || state
                .entry(draft.target)
                .is_some_and(|entry| entry.saved.is_none()))
}

fn render(client: &mut StableClient<'_>, state: &mut State) {
    if !state.visible {
        return;
    }
    let Some(draft) = &state.draft else {
        return;
    };
    let cup = matches!(draft.target, Target::Cup(_));
    let grouped = !matches!(draft.format, Format::Knockout { .. });
    if (!cup && matches!(state.view, View::Qualifiers | View::PlayIn))
        || (!grouped && state.view == View::Opening)
    {
        state.view = View::Bracket;
    }
    caption(
        client,
        "domestic",
        if cup {
            crate::lang::l("국내 리그", "Domestic League")
        } else {
            crate::lang::l("● 국내 리그", "● Domestic League")
        },
    );
    caption(
        client,
        "international",
        if cup {
            crate::lang::l("● 국제대회", "● International")
        } else {
            crate::lang::l("국제대회", "International")
        },
    );
    let mut fields = vec![
        (
            "target".into(),
            Field::Target,
            state
                .entry(draft.target)
                .map_or(crate::lang::l("대회", "Competition"), |entry| entry.name.as_str())
                .into(),
        ),
        ("preset".into(), Field::Preset, draft.format.title().into()),
        (
            "entrants".into(),
            Field::Entrants,
            crate::tr!("{}팀", "{} teams", draft.format.entrants()),
        ),
    ];
    visible(client, "knockout", grouped);
    visible(client, "knockout_label", grouped);
    text(
        client,
        "entrants_label",
        if cup {
            crate::lang::l("본선 참가 팀 수", "Main-stage Teams")
        } else {
            crate::lang::l("참가 팀 수", "Teams")
        },
    );
    if grouped {
        fields.push((
            "knockout".into(),
            Field::Knockout,
            draft.format.bracket().title().into(),
        ));
    }
    let playing_in = state.view == View::PlayIn;
    let qualifying = cup && state.view == View::Qualifiers;
    let controls = if playing_in || qualifying {
        vec![]
    } else {
        settings(&draft.format)
    };
    visible(client, "seed_mode", qualifying);
    visible(client, "seed_mode_label", qualifying);
    let info = if qualifying { berth_summary(state, draft) } else { [String::new(), String::new(), String::new()] };
    for (line, value) in info.iter().enumerate() {
        let id = format!("seed_info{line}");
        visible(client, &id, qualifying && !value.is_empty());
        text(client, &id, value);
    }
    if qualifying {
        fields.push(("seed_mode".into(), Field::SeedMode, seed_mode_caption(draft.free).into()));
    }
    for index in 0..4 {
        let id = format!("setting{index}");
        let label = format!("{id}_label");
        visible(client, &id, index < controls.len());
        visible(client, &label, index < controls.len());
        if let Some((name, value)) = controls.get(index) {
            text(client, &label, name);
            fields.push((id.clone(), Field::Setting(index), value.clone()));
        }
    }
    let stage = draft.play_in.as_ref();
    for (id, field, value) in [
        (
            "play_in_mode",
            Field::PlayInMode,
            playing_in.then(|| match stage {
                None => crate::lang::l("사용 안 함", "Off").into(),
                Some(stage) => play_in_mode_caption(stage.bracket.title() == crate::lang::l("더블 엘리미네이션", "Double elimination"), stage.second_seed.is_some()),
            }),
        ),
        (
            "play_in_teams",
            Field::PlayInTeams,
            stage
                .filter(|_| playing_in)
                .map(|stage| crate::tr!("{}팀", "{} teams", stage.bracket.seeds)),
        ),
        (
            "play_in_seed",
            Field::PlayInSeed,
            stage
                .filter(|_| playing_in)
                .map(|stage| crate::tr!("본선 {}번", "Main {}", stage.main_seed)),
        ),
        (
            "play_in_seed2",
            Field::PlayInSeed2,
            stage
                .filter(|_| playing_in)
                .and_then(|stage| stage.second_seed)
                .map(|seed| crate::tr!("본선 {}번", "Main {}", seed)),
        ),
    ] {
        visible(client, id, value.is_some());
        visible(client, &format!("{id}_label"), value.is_some());
        if let Some(value) = value {
            fields.push((id.into(), field, value));
        }
    }
    if playing_in {
        let label = if stage.is_some_and(|stage| stage.second_seed.is_some()) {
            crate::lang::l("1번 진출팀이 들어갈 본선 자리", "Main-stage Slot for Qualifier 1")
        } else {
            crate::lang::l("우승팀이 들어갈 본선 자리", "Main-stage Slot for the Winner")
        };
        text(client, "play_in_seed_label", label);
    }
    visible(client, "opening", grouped);
    visible(client, "qualifiers", cup);
    visible(client, "play_in", cup);
    let opening = if matches!(draft.format, Format::Groups { .. }) {
        crate::lang::l("조 편성", "Groups")
    } else {
        crate::lang::l("스위스 1라운드", "Swiss Round 1")
    };
    for (view, id, name, x) in [
        (
            View::Opening,
            "opening",
            opening,
            if cup { 564 } else { 24 },
        ),
        (
            View::Bracket,
            "bracket",
            crate::lang::l("플레이오프 대진", "Playoff Bracket"),
            24 + 270 * (2 * i32::from(cup) + i32::from(grouped)),
        ),
        (View::Qualifiers, "qualifiers", crate::lang::l("참가팀", "Entrants"), 24),
        (View::PlayIn, "play_in", crate::lang::l("플레이인", "Play-in"), 294),
    ] {
        client.ui_set_properties(&path(id), &format!("x:{x}px;"));
        if view == state.view {
            caption(client, id, &format!("● {name}"));
        } else {
            caption(client, id, name);
        }
    }
    let (help, headings) = match state.view {
        View::Opening if matches!(draft.format, Format::Groups { .. }) => (
            crate::lang::l("같은 조에 넣을 팀을 고르세요. 이미 배정된 팀을 고르면 두 팀이 자리를 바꿉니다.", "Pick the teams for each group. Picking a team that is already placed swaps the two."),
            [crate::lang::l("소속 조", "Group"), crate::lang::l("참가팀", "Entrants"), "", ""],
        ),
        View::Opening => (
            crate::lang::l("첫 상대를 고르세요. 이미 배정된 팀을 고르면 자리가 바뀌고, 이후에는 같은 전적끼리 만납니다.", "Pick the first-round pairs. Picking a placed team swaps them; later rounds pair equal records."),
            [crate::lang::l("경기", "Match"), crate::lang::l("참가팀 1", "Team 1"), crate::lang::l("참가팀 2", "Team 2"), ""],
        ),
        View::Bracket => (
            crate::lang::l("팀이나 이전 경기의 승자·패자를 고르세요. 이미 쓰인 자리를 고르면 서로 바뀝니다.", "Pick a team or the winner / loser of an earlier match. Picking a used slot swaps them."),
            [crate::lang::l("경기", "Match"), crate::lang::l("참가팀 1", "Team 1"), crate::lang::l("참가팀 2", "Team 2"), crate::lang::l("경기 길이", "Length")],
        ),
        View::Qualifiers => (
            if draft.game_berths().is_some() { crate::lang::l("게임이 정한 진출 자리 안에서 자리만 바꿉니다. 이미 배정된 자리를 고르면 서로 바뀝니다.", "Only the game's berths can be used; you can reorder them. Picking a used berth swaps the two.") }
            else if stage.is_some() { crate::lang::l("본선 직행팀과 플레이인 참가팀을 고르세요. 본선 빈자리는 플레이인 진출팀이 채웁니다.", "Pick the direct main-stage teams and the play-in teams. The play-in qualifiers fill the open main slots.") }
            else { crate::lang::l("리그와 순위를 지정하면 해당 팀을 먼저 배정하고, 나머지는 게임이 뽑은 팀으로 채웁니다.", "Teams you set by league and rank are placed first; the rest are filled with the game's qualifiers.") },
            [crate::lang::l("참가 자리", "Slot"), crate::lang::l("리그 · 선발 기준", "League · Source"), crate::lang::l("순위 · 시드", "Rank · Seed"), ""],
        ),
        View::PlayIn if stage.is_some() => (
            crate::lang::l("플레이인 대진과 경기 길이를 고르세요. 참가팀은 참가팀 탭에서 리그·순위로 지정합니다.", "Set the play-in bracket and match lengths. Play-in teams are picked on the Entrants tab."),
            [crate::lang::l("경기", "Match"), crate::lang::l("참가팀 1", "Team 1"), crate::lang::l("참가팀 2", "Team 2"), crate::lang::l("경기 길이", "Length")],
        ),
        View::PlayIn => (
            crate::lang::l("진행 방식을 고르면 플레이인이 추가됩니다. 우승팀 한 팀 또는 결승 진출 두 팀(결승은 치르지 않음)이 본선에 진출합니다.", "Pick a format to add a play-in. Either its winner or both finalists (the final is not played) join the main stage."),
            ["", "", "", ""],
        ),
    };
    text(client, "list_title", help);
    for (id, heading) in ["row_heading", "a_heading", "b_heading", "bo_heading"]
        .into_iter()
        .zip(headings)
    {
        text(client, id, heading);
    }
    let rows = rows(state, draft);
    let pages = rows.len().div_ceil(PAGE).max(1);
    state.page = state.page.min(pages - 1);
    for index in 0..PAGE {
        let id = format!("row{index}");
        let row = rows.get(state.page * PAGE + index);
        visible(client, &id, row.is_some());
        if let Some(row) = row {
            text(client, &format!("{id}.caption"), &row.name);
            for (column, key) in ["a", "b", "bo"].into_iter().enumerate() {
                let node = format!("{id}.{key}");
                visible(client, &node, row.values[column].is_some());
                if let Some((field, value)) = &row.values[column] {
                    fields.push((node, *field, value.clone()));
                }
            }
        }
    }
    let show_pages = pages > 1;
    visible(client, "prev", show_pages && state.page > 0);
    visible(client, "next", show_pages && state.page + 1 < pages);
    visible(client, "page", show_pages);
    let list_name = match state.view {
        View::Qualifiers => crate::lang::l("참가팀", "Entrants"),
        View::Opening if matches!(draft.format, Format::Groups { .. }) => crate::lang::l("조 편성", "Groups"),
        _ => crate::lang::l("대진표", "Bracket"),
    };
    text(
        client,
        "page",
        &crate::tr!("{list_name} {} / {pages} 페이지", "{list_name} page {} / {pages}", state.page + 1),
    );
    let saved = state
        .entry(draft.target)
        .and_then(|entry| entry.saved.as_ref());
    let issue = draft.validate().err();
    let status = if !state.status.is_empty() {
        &state.status
    } else if let Some(issue) = &issue {
        issue
    } else if state.dirty() {
        crate::lang::l("편집 중 · 아직 적용하지 않았습니다.", "Editing · not applied yet.")
    } else if let Some(saved) = saved {
        if saved.queued {
            crate::lang::l("이 세이브에서 다음 대회에 예약된 규칙입니다.", "These rules are queued for the next event in this save.")
        } else {
            crate::lang::l("이 세이브에 적용된 규칙입니다.", "These rules are applied in this save.")
        }
    } else {
        crate::lang::l("추천 구성입니다. 적용 전까지는 게임 기본 규칙을 사용합니다.", "Suggested setup. The game's own rules are used until you apply.")
    };
    let timing = timing(state, draft.target);
    let (action, hint) = match timing {
        Timing::Current => (
            if cup {
                crate::lang::l("이번 대회에 적용", "Apply to This Event")
            } else {
                crate::lang::l("이번 시즌에 적용", "Apply to This Season")
            },
            crate::lang::l("적용한 뒤 게임을 저장하면 유지됩니다.", "Save the game after applying to keep it."),
        ),
        Timing::Future => (
            crate::lang::l("대진 생성 시 적용 예약", "Apply When Drawn"),
            crate::lang::l("이 대회의 새 대진이 생성될 때 반영됩니다. 예약한 뒤 게임을 저장하세요.", "Applies when this event's next bracket is drawn. Save the game after queuing."),
        ),
        Timing::Started => (
            crate::lang::l("현재 시즌 적용 마감", "Closed for This Season"),
            crate::lang::l("플레이오프 첫 경기일부터는 이번 시즌 규칙을 변경할 수 없습니다.", "This season's rules cannot change once the first playoff match day arrives."),
        ),
        Timing::Unscheduled => (
            crate::lang::l("플레이오프 일정 대기 중", "Waiting for Playoff Schedule"),
            crate::lang::l("플레이오프 일정이 생기면 첫 경기일 전에 적용할 수 있습니다.", "Once the playoffs are scheduled, you can apply before the first match day."),
        ),
        Timing::Unknown => (
            crate::lang::l("이 대회에 적용", "Apply to This Competition"),
            crate::lang::l("적용할 때 변경 가능한 시점을 확인합니다. 적용한 뒤 게임을 저장하세요.", "Timing is checked when you apply. Save the game after applying."),
        ),
    };
    text(client, "status", status);
    text(client, "apply_hint", if state.note.is_empty() { hint } else { &state.note });
    visible(client, "undo", state.undo.is_some() && state.wait.is_none());
    // ★v0.2.12 모든 리그에 적용 — 국내 리그 편집 중이고 규칙에 문제가 없을 때(지금 리그에 이미 적용된 규칙이어도 누를 수 있다)
    let leagues = league_count(state);
    visible(
        client,
        "all_leagues",
        !cup && issue.is_none() && state.wait.is_none() && leagues > 1,
    );
    caption(
        client,
        "all_leagues",
        &if state.confirm == Some(Confirm::AllLeagues) {
            crate::tr!("한 번 더 눌러 {leagues}개 리그에 적용", "Click again: apply to {leagues}")
        } else {
            crate::tr!("모든 리그에 적용 ({leagues}개)", "Apply to All Leagues ({leagues})")
        },
    );
    let can_apply = issue.is_none() && can_submit(state, draft);
    visible(client, "apply", can_apply);
    caption(client, "apply", action);
    visible(
        client,
        "locked",
        matches!(timing, Timing::Started | Timing::Unscheduled),
    );
    text(client, "locked", action);
    state.fields = fields;
    state.refresh_dropdowns = true;
    render_presets(client, state);
}

fn league_count(state: &State) -> usize {
    state
        .catalog
        .iter()
        .filter(|entry| matches!(entry.target, Target::League(_)))
        .count()
}

fn short_title(format: &Format) -> &'static str {
    match format {
        Format::Groups { .. } => crate::lang::l("조별 리그", "Groups"),
        Format::Swiss { .. } => crate::lang::l("스위스", "Swiss"),
        Format::Knockout { bracket } => {
            let title = bracket.title();
            if title == crate::lang::l("싱글 엘리미네이션", "Single elimination") {
                crate::lang::l("싱글", "Single")
            } else if title == crate::lang::l("더블 엘리미네이션", "Double elimination") {
                crate::lang::l("더블", "Double")
            } else {
                crate::lang::l("세미 더블", "Semi-double")
            }
        }
    }
}

/// 프리셋 창 한 줄 설명: 「플레이인 → 조별 리그 → 싱글 엘리미네이션 · 8팀」
fn format_line(format: &Format, play_in: Option<&PlayIn>) -> String {
    let kind = match format {
        Format::Knockout { .. } => format.title().to_string(),
        stage => format!("{} → {}", stage.title(), stage.bracket().title()),
    };
    let lead = if play_in.is_some() { crate::lang::l("플레이인 → ", "Play-in → ") } else { "" };
    crate::tr!("{lead}{kind} · {}팀", "{lead}{kind} · {} teams", format.entrants())
}

/// 경기 길이 요약 — 순위 화면 대진표엔 경기 길이가 안 나오니 여기서 보여 준다(결승 7전 4선승 같은 차이).
fn length_line(format: &Format) -> String {
    let matches = &format.bracket().matches;
    let Some(last) = matches.last() else {
        return String::new();
    };
    let rest: std::collections::BTreeSet<u8> =
        matches[..matches.len() - 1].iter().map(|fixture| fixture.best_of).collect();
    if rest.iter().all(|&n| n == last.best_of) {
        crate::tr!(
            "플레이오프 {}경기 · 모두 {}", "{} playoff matches · all {}",
            matches.len(),
            series_caption(last.best_of)
        )
    } else {
        let others: Vec<String> = rest.iter().map(|&n| series_caption(n)).collect();
        crate::tr!(
            "플레이오프 {}경기 · 결승 {} · 나머지 {}", "{} playoff matches · final {} · others {}",
            matches.len(),
            series_caption(last.best_of),
            others.join("/")
        )
    }
}

fn preset_kind_caption(kind: PresetKind) -> &'static str {
    match kind {
        PresetKind::Builtin(_) => crate::lang::l("기본 프리셋", "Built-in"),
        PresetKind::Custom(_) => crate::lang::l("내 프리셋", "My preset"),
    }
}

fn render_presets(client: &mut StableClient<'_>, state: &mut State) {
    visible(client, "presets", state.presets_open);
    if !state.presets_open {
        return;
    }
    let items = state.library.items();
    let pages = items.len().div_ceil(PRESET_ROWS).max(1);
    state.preset_page = state.preset_page.min(pages - 1);
    if state.preset_pick.is_some_and(|index| index >= items.len()) {
        state.preset_pick = None;
    }
    for row in 0..PRESET_ROWS {
        let id = format!("presets.p{row}");
        let index = state.preset_page * PRESET_ROWS + row;
        let item = items.get(index);
        visible(client, &id, item.is_some());
        if let Some(item) = item {
            let mark = if state.preset_pick == Some(index) { "● " } else { "" };
            text(client, &format!("{id}.name"), &format!("{mark}{}", item.name));
            text(
                client,
                &format!("{id}.detail"),
                &crate::tr!(
                    "{} · {}팀 · {}", "{} · {} teams · {}",
                    short_title(&item.format),
                    item.format.entrants(),
                    preset_kind_caption(item.kind)
                ),
            );
        }
    }
    visible(client, "presets.prev", pages > 1 && state.preset_page > 0);
    visible(client, "presets.next", pages > 1 && state.preset_page + 1 < pages);
    text(
        client,
        "presets.page",
        &crate::tr!(
            "{}개 · {} / {pages} 페이지", "{} presets · page {} / {pages}",
            items.len(),
            state.preset_page + 1
        ),
    );
    let picked = state.preset_pick.and_then(|index| items.get(index));
    for id in ["sel_kind", "sel_line1", "sel_line2", "load", "remove"] {
        visible(client, &format!("presets.{id}"), picked.is_some());
    }
    match picked {
        Some(item) => {
            text(client, "presets.sel_name", &item.name);
            text(client, "presets.sel_kind", preset_kind_caption(item.kind));
            text(client, "presets.sel_line1", &format_line(&item.format, item.play_in.as_ref()));
            text(client, "presets.sel_line2", &length_line(&item.format));
            caption(
                client,
                "presets.remove",
                if state.confirm == Some(Confirm::Remove(item.kind)) {
                    crate::lang::l("한 번 더 눌러 제거", "Click again to remove")
                } else {
                    crate::lang::l("이 프리셋 제거", "Remove This Preset")
                },
            );
        }
        None => text(client, "presets.sel_name", crate::lang::l("목록에서 고르세요", "Pick one from the list")),
    }
    if let Some(draft) = &state.draft {
        let cup = matches!(draft.target, Target::Cup(_));
        text(
            client,
            "presets.cur_line1",
            &format_line(&draft.format, draft.play_in.as_ref().filter(|_| cup)),
        );
        text(client, "presets.cur_line2", &length_line(&draft.format));
    }
    caption(
        client,
        "presets.add",
        if matches!(state.confirm, Some(Confirm::Overwrite(_))) {
            crate::lang::l("한 번 더 눌러 덮어쓰기", "Click again to overwrite")
        } else {
            crate::lang::l("지금 설정을 새 프리셋으로 추가", "Add Current Settings as a Preset")
        },
    );
    let hidden = state.library.hidden.len();
    visible(client, "presets.restore", hidden > 0);
    caption(
        client,
        "presets.restore",
        &crate::tr!("기본 프리셋 되살리기 ({hidden}개)", "Restore Built-in Presets ({hidden})"),
    );
    let status = if !state.preset_status.is_empty() {
        state.preset_status.clone()
    } else {
        state.library_error.clone().unwrap_or_default()
    };
    text(client, "presets.status", &status);
}

fn update_dropdowns(client: &mut StableClient<'_>, state: &mut State) {
    if !state.refresh_dropdowns {
        let selection = state.dropdowns.iter().find_map(|dropdown| {
            let index = usize::try_from(client.ui_dropdown_selected_item(&dropdown.path)?).ok()?;
            (index != dropdown.selected)
                .then(|| {
                    dropdown
                        .choices
                        .get(index)
                        .map(|(_, choice)| (dropdown.field, choice.clone()))
                })
                .flatten()
        });
        let Some((field, choice)) = selection else {
            return;
        };
        choose(state, field, choice);
        render(client, state);
    }
    let Some(native) = Dropdowns::open(client) else {
        text(
            client,
            "status",
            crate::lang::l("이 실행 파일에서 게임 드롭다운을 초기화할 수 없습니다.", "Cannot set up the game's dropdowns in this game build."),
        );
        visible(client, "apply", false);
        state.refresh_dropdowns = false;
        return;
    };
    let mut next = Vec::with_capacity(state.fields.len());
    for (id, field, current) in &state.fields {
        let mut choices = options_for(state, *field);
        let selected = choices.iter().position(|(_, choice)| {
            state
                .draft
                .as_ref()
                .is_some_and(|draft| selected(draft, *field, choice))
        });
        let selected = selected.unwrap_or_else(|| {
            choices.insert(0, (current.clone(), Choice::Current));
            0
        });
        let path = path(id);
        let labels: Vec<_> = choices.iter().map(|(name, _)| name.clone()).collect();
        let same = state.dropdowns.iter().any(|old| {
            old.path == path
                && old.field == *field
                && old.selected == selected
                && old.choices.iter().map(|(name, _)| name).eq(&labels)
        }) && client.ui_dropdown_selected_item(&path) == Some(selected as i64);
        if same || native.set(client, &path, &labels, selected) {
            next.push(Dropdown {
                path,
                field: *field,
                choices,
                selected,
            });
        }
    }
    if next.len() != state.fields.len() {
        text(client, "status", crate::lang::l("일부 드롭다운을 초기화할 수 없습니다.", "Some dropdowns could not be set up."));
        visible(client, "apply", false);
    }
    state.dropdowns = next;
    state.refresh_dropdowns = false;
}

fn resize(format: &Format, teams: Seed) -> Option<Format> {
    let mut next = match format {
        Format::Knockout { .. } => Format::Knockout {
            bracket: format::seeded_bracket(
                teams,
                5,
                format.title() != crate::lang::l("싱글 엘리미네이션", "Single elimination") && teams >= 3,
            ),
        },
        Format::Groups {
            groups,
            advance_per_group,
            cycles,
            best_of,
            ..
        } => {
            let count = (groups.len() as u8).clamp(1, teams / 2);
            let advance = (*advance_per_group)
                .min(teams / count)
                .max(2_u8.div_ceil(count));
            format::grouped(teams, count, advance, *cycles, *best_of)
        }
        Format::Swiss {
            advance_wins,
            eliminate_losses,
            ..
        } => {
            if teams % 2 != 0 {
                return None;
            }
            format::swiss(teams, *advance_wins, *eliminate_losses)
                .or_else(|| format::swiss(teams, 2, 2))
                .or_else(|| format::swiss(teams, 1, 1))?
        }
    };
    if !matches!(format, Format::Knockout { .. }) && format.bracket().title() == crate::lang::l("더블 엘리미네이션", "Double elimination")
    {
        let bracket = next.bracket_mut();
        if bracket.seeds >= 3 {
            *bracket = format::seeded_bracket(bracket.seeds, 5, true);
        }
    }
    next.validate().ok().map(|_| next)
}

fn options_for(state: &State, field: Field) -> Vec<(String, Choice)> {
    let Some(draft) = &state.draft else {
        return vec![];
    };
    let capacity = state.entry(draft.target).map_or(0, |entry| entry.capacity);
    match field {
        Field::Target => state
            .catalog
            .iter()
            .filter(|entry| {
                matches!(draft.target, Target::Cup(_)) == matches!(entry.target, Target::Cup(_))
            })
            .map(|entry| {
                // ★v0.2.12 이 세이브에 규칙이 들어 있는 대회를 목록에서 바로 알아보게
                let name = match &entry.saved {
                    Some(saved) if saved.queued => crate::tr!("{} · 예약", "{} · queued", entry.name),
                    Some(_) => crate::tr!("{} · 적용됨", "{} · applied", entry.name),
                    None => entry.name.clone(),
                };
                (name, Choice::Target(entry.target))
            })
            .collect(),
        Field::Preset => {
            let teams = draft.format.entrants().min(capacity);
            let mut values = vec![];
            for (name, double, min) in [
                (crate::lang::l("싱글 엘리미네이션", "Single elimination"), false, 2),
                (crate::lang::l("더블 엘리미네이션", "Double elimination"), true, 3),
            ] {
                if teams >= min {
                    values.push((
                        name.into(),
                        Choice::Format(Format::Knockout {
                            bracket: format::seeded_bracket(teams, 5, double),
                        }),
                    ));
                }
            }
            if teams >= 4 {
                let even = teams - teams % 2;
                if let Some(swiss) = format::swiss(even, 2, 2).or_else(|| format::swiss(even, 1, 1))
                {
                    values.push((crate::lang::l("스위스", "Swiss").into(), Choice::Format(swiss)));
                }
            }
            if teams >= 2 {
                values.push((
                    crate::lang::l("조별 리그", "Group stage").into(),
                    Choice::Format(format::grouped(
                        teams,
                        if teams >= 4 { 2 } else { 1 },
                        2,
                        1,
                        3,
                    )),
                ));
            }
            // ★v0.2.12 기본 프리셋(제거한 것 빼고) + 내 프리셋
            let cup = matches!(draft.target, Target::Cup(_));
            values.extend(
                state
                    .library
                    .items()
                    .into_iter()
                    .filter(|item| item.format.entrants() <= capacity)
                    .map(|item| {
                        (
                            crate::tr!("프리셋 · {}", "Preset · {}", item.name),
                            Choice::Preset(item.format, item.play_in.filter(|_| cup)),
                        )
                    }),
            );
            values
        }
        Field::Entrants => (2..=capacity)
            .filter(|&n| resize(&draft.format, n).is_some())
            .map(|n| (crate::tr!("{n}팀", "{n} teams"), Choice::Entrants(n)))
            .collect(),
        Field::Group(..) | Field::Swiss(..) => (1..=draft.format.entrants())
            .map(|seed| (seed_caption(state, draft, seed), Choice::Seed(seed)))
            .collect(),
        Field::Slot(play_in, index, _) => {
            let bracket = draft.bracket(play_in);
            (1..=bracket.seeds)
                .map(Slot::Seed)
                .chain(
                    bracket
                        .matches
                        .iter()
                        .take(index)
                        .enumerate()
                        .filter(|(_, prior)| prior.round < bracket.matches[index].round)
                        .flat_map(|(prior, _)| [Slot::Winner(prior + 1), Slot::Loser(prior + 1)]),
                )
                .map(|slot| {
                    (
                        slot_caption(state, draft, slot, play_in),
                        Choice::Slot(slot),
                    )
                })
                .collect()
        }
        Field::BestOf(..) => BEST_OF
            .into_iter()
            .map(|n| (series_caption(n), Choice::BestOf(n)))
            .collect(),
        Field::Knockout => {
            let mut choices = vec![(crate::lang::l("싱글 엘리미네이션", "Single elimination").into(), Choice::Knockout(false))];
            if draft.format.bracket().seeds >= 3 {
                choices.push((crate::lang::l("더블 엘리미네이션", "Double elimination").into(), Choice::Knockout(true)));
            }
            choices
        }
        Field::Setting(field) => setting_options(&draft.format, field),
        Field::Region(_) if !draft.free => match draft.game_berths() {
            Some(berths) => {
                let mut leagues: Vec<usize> = vec![];
                for &(id, _) in berths {
                    if !leagues.contains(&id) {
                        leagues.push(id);
                    }
                }
                leagues
                    .into_iter()
                    .map(|id| (league_name(state, id), Choice::Region(Some(id))))
                    .collect()
            }
            None => vec![(crate::lang::l("게임 기본 선발", "Game default").into(), Choice::Region(None))],
        },
        Field::Rank(index) if draft.game_berths().is_some() => {
            let berths = draft.game_berths().unwrap_or_default();
            match draft.qualifiers[index] {
                CupSeed::League { id, .. } => berths
                    .iter()
                    .filter(|&&(league, _)| league == id)
                    .map(|&(_, rank)| (crate::tr!("{rank}위 팀", "Rank {rank} team"), Choice::Rank(rank)))
                    .collect(),
                CupSeed::Default(_) => vec![],
            }
        }
        Field::SeedMode => [false, true]
            .into_iter()
            .map(|free| (seed_mode_caption(free).into(), Choice::SeedMode(free)))
            .collect(),
        Field::Region(_) => std::iter::once((crate::lang::l("게임 기본 선발", "Game default").into(), Choice::Region(None)))
            .chain(state.catalog.iter().filter_map(|entry| {
                if let Target::League(id) = entry.target {
                    Some((entry.name.clone(), Choice::Region(Some(id))))
                } else {
                    None
                }
            }))
            .collect(),
        Field::Rank(index) => {
            let selection = draft.qualifiers[index];
            let capacity = match selection {
                CupSeed::Default(_) => MAX_CUP_ENTRANTS,
                CupSeed::League { id, .. } => state
                    .entry(Target::League(id))
                    .map_or(0, |entry| entry.capacity),
            };
            (1..=capacity)
                .map(|rank| {
                    (
                        if matches!(selection, CupSeed::Default(_)) {
                            crate::tr!("{rank}번 시드", "Seed {rank}")
                        } else {
                            crate::tr!("{rank}위 팀", "Rank {rank} team")
                        },
                        Choice::Rank(rank),
                    )
                })
                .collect()
        }
        Field::PlayInMode => std::iter::once((crate::lang::l("사용 안 함", "Off").to_string(), None))
            .chain([(false, false), (false, true), (true, false), (true, true)]
                .map(|(double, two)| (play_in_mode_caption(double, two), Some((double, two)))))
            .map(|(name, mode)| (name, Choice::PlayInMode(mode)))
            .collect(),
        Field::PlayInTeams => {
            let double = draft.bracket(true).title() == crate::lang::l("더블 엘리미네이션", "Double elimination");
            let two = draft.play_in.as_ref().is_some_and(|stage| stage.second_seed.is_some());
            let minimum = play_in_minimum(double, two);
            (minimum..=MAX_PLAY_IN_TEAMS)
                .map(|size| (crate::tr!("{size}팀", "{size} teams"), Choice::PlayInTeams(size)))
                .collect()
        }
        Field::PlayInSeed => (1..=draft.format.entrants())
            .map(|seed| (crate::tr!("본선 {seed}번", "Main {seed}"), Choice::PlayInSeed(seed)))
            .collect(),
        Field::PlayInSeed2 => (1..=draft.format.entrants())
            .map(|seed| (crate::tr!("본선 {seed}번", "Main {seed}"), Choice::PlayInSeed2(seed)))
            .collect(),
    }
}

fn setting_options(format: &Format, field: usize) -> Vec<(String, Choice)> {
    let range: Vec<u8> = match format {
        Format::Groups { groups, .. } => match field {
            0 => (1..=format.entrants() / 2).collect(),
            1 => (2_u8.div_ceil(groups.len() as u8)
                ..=groups.iter().map(Vec::len).min().unwrap_or(0) as u8)
                .collect(),
            2 => vec![1, 2],
            _ => BEST_OF.into(),
        },
        Format::Swiss {
            teams,
            advance_wins,
            eliminate_losses,
            ..
        } => match field {
            0 => (1..=4)
                .filter(|&n| format::swiss(*teams, n, *eliminate_losses).is_some())
                .collect(),
            1 => (1..=4)
                .filter(|&n| format::swiss(*teams, *advance_wins, n).is_some())
                .collect(),
            _ => BEST_OF.into(),
        },
        _ => vec![],
    };
    range
        .into_iter()
        .map(|n| {
            let label = match (format, field) {
                (Format::Groups { .. }, 0) => crate::tr!("{n}개 조", "{n} groups"),
                (Format::Groups { .. }, 1) => crate::tr!("상위 {n}팀", "Top {n}"),
                (Format::Groups { .. }, 2) => crate::tr!("{n}회", "{n}x"),
                (Format::Swiss { .. }, 0) => crate::tr!("{n}승", "{n} wins"),
                (Format::Swiss { .. }, 1) => crate::tr!("{n}패", "{n} losses"),
                _ => series_caption(n),
            };
            (label, Choice::Setting(field, n))
        })
        .collect()
}

fn change_setting(format: &mut Format, field: usize, value: u8) {
    let count = format.entrants();
    let double = format.bracket().title() == crate::lang::l("더블 엘리미네이션", "Double elimination");
    match format {
        Format::Groups {
            groups,
            cycles,
            advance_per_group,
            best_of,
            bracket,
        } => match field {
            0 => {
                let advance = (*advance_per_group)
                    .min(count / value)
                    .max(2_u8.div_ceil(value));
                *format = format::grouped(count, value, advance, *cycles, *best_of);
                if double && value * advance >= 3 {
                    *format.bracket_mut() = format::seeded_bracket(value * advance, 5, true);
                }
            }
            1 => {
                *advance_per_group = value;
                let qualifiers = groups.len() as u8 * value;
                *bracket = format::seeded_bracket(qualifiers, 5, double && qualifiers >= 3);
            }
            2 => *cycles = value,
            _ => *best_of = value,
        },
        Format::Swiss {
            teams,
            advance_wins,
            eliminate_losses,
            best_of,
            decisive_best_of,
            bracket,
            ..
        } => match field {
            0 | 1 => {
                let wins = if field == 0 { value } else { *advance_wins };
                let losses = if field == 1 { value } else { *eliminate_losses };
                if let Some(new) = format::swiss(*teams, wins, losses) {
                    *advance_wins = wins;
                    *eliminate_losses = losses;
                    if new.bracket().seeds != bracket.seeds {
                        let qualifiers = new.bracket().seeds;
                        *bracket = format::seeded_bracket(qualifiers, 5, double && qualifiers >= 3);
                    }
                }
            }
            2 => *best_of = value,
            _ => *decisive_best_of = value,
        },
        _ => {}
    }
}

fn selected(draft: &Draft, field: Field, choice: &Choice) -> bool {
    match choice {
        Choice::Current => true,
        Choice::Target(target) => draft.target == *target,
        Choice::Format(format) => draft.format.title() == format.title(),
        Choice::Preset(format, play_in) => {
            draft.format == *format
                && play_in
                    .as_ref()
                    .is_none_or(|stage| draft.play_in.as_ref() == Some(stage))
        }
        Choice::Entrants(teams) => draft.format.entrants() == *teams,
        Choice::Knockout(double) => {
            draft.format.bracket().title()
                == if *double {
                    crate::lang::l("더블 엘리미네이션", "Double elimination")
                } else {
                    crate::lang::l("싱글 엘리미네이션", "Single elimination")
                }
        }
        Choice::Setting(index, value) => {
            let current = match &draft.format {
                Format::Groups {
                    groups,
                    advance_per_group,
                    cycles,
                    best_of,
                    ..
                } => [groups.len() as u8, *advance_per_group, *cycles, *best_of],
                Format::Swiss {
                    advance_wins,
                    eliminate_losses,
                    best_of,
                    decisive_best_of,
                    ..
                } => [
                    *advance_wins,
                    *eliminate_losses,
                    *best_of,
                    *decisive_best_of,
                ],
                Format::Knockout { .. } => return false,
            };
            current[*index] == *value
        }
        Choice::Seed(seed) => match (&draft.format, field) {
            (Format::Groups { groups, .. }, Field::Group(group, slot)) => {
                groups[group][slot] == *seed
            }
            (Format::Swiss { first_round, .. }, Field::Swiss(row, side)) => {
                first_round[row][side] == *seed
            }
            _ => false,
        },
        Choice::Slot(slot) => {
            matches!(field, Field::Slot(play_in, index, side) if draft.bracket(play_in).matches[index].slots[side] == *slot)
        }
        Choice::BestOf(n) => {
            matches!(field, Field::BestOf(play_in, index) if draft.bracket(play_in).matches[index].best_of == *n)
        }
        Choice::Region(region) => {
            matches!(field, Field::Region(index) if match draft.qualifiers[index] {
                CupSeed::Default(_) => region.is_none(),
                CupSeed::League { id, .. } => *region == Some(id),
            })
        }
        Choice::Rank(rank) => matches!(field, Field::Rank(index) if match draft.qualifiers[index] {
            CupSeed::Default(n) | CupSeed::League { rank: n, .. } => n == *rank,
        }),
        Choice::PlayInMode(mode) => {
            draft
                .play_in
                .as_ref()
                .map(|stage| (stage.bracket.title() == crate::lang::l("더블 엘리미네이션", "Double elimination"), stage.second_seed.is_some()))
                == *mode
        }
        Choice::PlayInTeams(count) => draft.bracket(true).seeds == *count,
        Choice::PlayInSeed(seed) => draft
            .play_in
            .as_ref()
            .is_some_and(|stage| stage.main_seed == *seed),
        Choice::PlayInSeed2(seed) => draft
            .play_in
            .as_ref()
            .is_some_and(|stage| stage.second_seed == Some(*seed)),
        Choice::SeedMode(free) => draft.free == *free,
    }
}

/// 프리셋을 편집 중인 설정에 넣는다(국제대회면 저장된 플레이인도).
fn load_preset(draft: &mut Draft, format: Format, play_in: Option<PlayIn>) {
    if let Some(stage) = play_in {
        if matches!(draft.target, Target::Cup(_)) {
            draft.play_in = Some(stage);
        }
    }
    draft.with_format(format);
}

fn choose(state: &mut State, field: Field, choice: Choice) {
    state.confirm = None;
    if let Choice::Target(target) = choice {
        state.select(target);
        return;
    }
    let Some(draft) = &mut state.draft else {
        return;
    };
    if selected(draft, field, &choice) {
        return;
    }
    let previous = draft.clone();
    match choice {
        Choice::Knockout(double) => {
            let bracket = draft.format.bracket_mut();
            *bracket = format::seeded_bracket(bracket.seeds, 5, double);
            state.view = View::Bracket;
            state.page = 0;
        }
        Choice::Format(format) => {
            draft.with_format(format);
            if !matches!(state.view, View::Qualifiers | View::PlayIn) {
                state.view = View::Opening;
            }
            state.page = 0;
        }
        Choice::Preset(format, play_in) => {
            load_preset(draft, format, play_in);
            if !matches!(state.view, View::Qualifiers | View::PlayIn) {
                state.view = View::Opening;
            }
            state.page = 0;
        }
        Choice::Entrants(teams) => {
            if let Some(format) = resize(&draft.format, teams) {
                draft.with_format(format);
                state.page = 0;
            }
        }
        Choice::Setting(field, n) => change_setting(&mut draft.format, field, n),
        Choice::Seed(next) => {
            let previous = match (&draft.format, field) {
                (Format::Groups { groups, .. }, Field::Group(group, index)) => groups[group][index],
                (Format::Swiss { first_round, .. }, Field::Swiss(row, column)) => {
                    first_round[row][column]
                }
                _ => return,
            };
            draft.format.swap_entrants(previous, next);
        }
        Choice::Slot(next) => {
            if let Field::Slot(play_in, index, side) = field {
                let bracket = draft.bracket_mut(play_in);
                let previous = bracket.matches[index].slots[side];
                for slot in bracket
                    .matches
                    .iter_mut()
                    .flat_map(|fixture| &mut fixture.slots)
                {
                    if *slot == next {
                        *slot = previous;
                    }
                }
                bracket.matches[index].slots[side] = next;
            }
        }
        Choice::BestOf(n) => {
            if let Field::BestOf(play_in, index) = field {
                draft.bracket_mut(play_in).matches[index].best_of = n;
            }
        }
        Choice::Region(id) => {
            if let Field::Region(index) = field {
                let berth = |used: bool| {
                    draft.game_berths().and_then(|berths| {
                        berths
                            .iter()
                            .map(|&(league, rank)| CupSeed::League { id: league, rank })
                            .find(|seed| {
                                matches!(seed, CupSeed::League { id: league, .. } if Some(*league) == id)
                                    && (used || !draft.qualifiers.contains(seed))
                            })
                    })
                };
                let pick = berth(false).or_else(|| berth(true)).unwrap_or_else(|| {
                    id.map_or(CupSeed::Default(index as u8 + 1), |id| CupSeed::League { id, rank: 1 })
                });
                draft.change_qualifier(index, pick);
            }
        }
        Choice::SeedMode(free) => {
            draft.free = free;
            draft.fit_to_berths();
            draft.resize_qualifiers();
            state.page = 0;
        }
        Choice::Rank(rank) => {
            if let Field::Rank(index) = field {
                let pick = match draft.qualifiers[index] {
                    CupSeed::Default(_) => CupSeed::Default(rank),
                    CupSeed::League { id, .. } => CupSeed::League { id, rank },
                };
                draft.change_qualifier(index, pick);
            }
        }
        Choice::PlayInMode(mode) => {
            let main = draft.format.entrants();
            draft.play_in = mode.map(|(double, two)| {
                let mut teams = draft
                    .play_in
                    .as_ref()
                    .map_or(2, |stage| stage.bracket.seeds);
                if teams < play_in_minimum(double, two) {
                    teams = 4;
                }
                let main_seed = draft.play_in.as_ref().map_or(main, |stage| stage.main_seed);
                // 2번 진출 자리 기본값 = 1번 자리 바로 위(없으면 아래) 자리
                let second_seed = two.then(|| {
                    draft.play_in.as_ref().and_then(|stage| stage.second_seed)
                        .filter(|&seed| seed != main_seed && seed <= main)
                        .unwrap_or(if main_seed > 1 { main_seed - 1 } else { 2 })
                });
                PlayIn { bracket: format::seeded_bracket(teams, 5, double), main_seed, second_seed }
            });
            draft.resize_qualifiers();
            state.page = 0;
        }
        Choice::PlayInTeams(teams) => {
            let bracket = draft.bracket_mut(true);
            *bracket = format::seeded_bracket(teams, 5, bracket.title() == crate::lang::l("더블 엘리미네이션", "Double elimination"));
            draft.resize_qualifiers();
            state.page = 0;
        }
        Choice::PlayInSeed(seed) => {
            if let Some(stage) = &mut draft.play_in {
                // 2번 진출 자리와 겹치면 서로 바꾼다
                if stage.second_seed == Some(seed) {
                    stage.second_seed = Some(stage.main_seed);
                }
                stage.main_seed = seed;
            }
        }
        Choice::PlayInSeed2(seed) => {
            if let Some(stage) = &mut draft.play_in {
                if stage.main_seed == seed {
                    stage.main_seed = stage.second_seed.unwrap_or(seed);
                }
                stage.second_seed = Some(seed);
            }
        }
        Choice::Target(_) | Choice::Current => unreachable!(),
    }
    state.remember_change(previous);
}

pub(crate) fn mod_dir() -> Option<PathBuf> {
    mod_directory()
}

fn mod_directory() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleExW(flags: u32, address: *const u16, handle: *mut usize) -> i32;
        fn GetModuleFileNameW(handle: usize, buffer: *mut u16, length: u32) -> u32;
    }
    let mut handle = 0;
    if unsafe { GetModuleHandleExW(0x6, mod_directory as *const () as *const u16, &mut handle) }
        == 0
    {
        return None;
    }
    let mut buf = [0u16; 2048];
    let len = unsafe { GetModuleFileNameW(handle, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len == 0 || len >= buf.len() {
        return None;
    }
    PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]))
        .parent()
        .map(PathBuf::from)
}

fn import() -> Result<Format, String> {
    let path = mod_directory()
        .ok_or(crate::lang::l("모드 폴더를 찾을 수 없습니다.", "Cannot find the mod folder."))?
        .join("playoffs.json");
    let data =
        std::fs::read_to_string(path).map_err(|_| crate::lang::l("모드 폴더에 playoffs.json을 넣으세요.", "Put playoffs.json in the mod folder."))?;
    let format: Format = serde_json::from_str(data.trim_start_matches('\u{feff}'))
        .map_err(|error| crate::tr!("JSON 규칙을 확인하세요. {error}", "Check the JSON rules. {error}"))?;
    format.validate()?;
    Ok(format)
}

/// 12-04(seaway 요청 「export button」): 지금 편집 중인 방식·대진을 가져오기와 같은 모양으로 모드 폴더에 쓴다.
/// 가져오기 파일(`playoffs.json`)을 덮지 않도록 이름을 따로 둔다. BOM 없는 UTF-8.
const EXPORT_FILE: &str = "playoffs_export.json";

fn export(format: &Format) -> Result<String, String> {
    let path = mod_directory()
        .ok_or(crate::lang::l("모드 폴더를 찾을 수 없습니다.", "Cannot find the mod folder."))?
        .join(EXPORT_FILE);
    let json = serde_json::to_string_pretty(format)
        .map_err(|error| crate::tr!("규칙을 JSON으로 바꾸지 못했습니다. {error}", "Could not write the rules as JSON. {error}"))?;
    std::fs::write(&path, json + "\n")
        .map_err(|error| crate::tr!("{EXPORT_FILE}을 쓰지 못했습니다. {error}", "Could not write {EXPORT_FILE}. {error}"))?;
    Ok(crate::tr!(
        "모드 폴더에 {EXPORT_FILE}로 저장했습니다. playoffs.json으로 이름을 바꾸면 가져올 수 있습니다.",
        "Saved {EXPORT_FILE} in the mod folder. Rename it to playoffs.json to import it."
    ))
}

fn submit(state: &mut State, bridge: &Mutex<Bridge>, all_leagues: bool) {
    let Some(draft) = &state.draft else {
        return;
    };
    if let Err(error) = draft.validate() {
        state.status = error;
        return;
    }
    let allowed = if all_leagues {
        state.wait.is_none() && matches!(draft.target, Target::League(_))
    } else {
        can_submit(state, draft)
    };
    if !allowed {
        return;
    }
    let mut bridge = bridge.lock().unwrap_or_else(|error| error.into_inner());
    bridge.serial = bridge.serial.wrapping_add(1);
    let nonce = bridge.serial;
    bridge.pending = Some(Request {
        nonce,
        target: draft.target,
        format: draft.format.clone(),
        qualifiers: draft.qualifiers.clone(),
        play_in: draft.play_in.clone(),
        free: draft.free,
        all_leagues,
    });
    bridge.reply = None;
    bridge.batch = None;
    state.queued = Some(nonce);
    state.wait = Some(Instant::now());
    state.status = crate::lang::l("대회 일정에 규칙을 적용하고 있습니다.", "Applying the rules to the schedule.").into();
    state.note.clear();
}

/// 이름 여러 개를 한 줄에 — 넘치면 「외 N개」
fn names_line(names: &[String], limit: usize) -> String {
    if names.len() <= limit {
        return names.join(" · ");
    }
    crate::tr!(
        "{} 외 {}개", "{} and {} more",
        names[..limit].join(" · "),
        names.len() - limit
    )
}

/// 일괄 적용 결과를 두 줄로(성공 / 못 한 리그와 이유 — 같은 이유끼리 묶음)
fn batch_message(state: &State, batch: &[(usize, Result<String, String>)], schedule: &str) -> (String, String) {
    let applied: Vec<String> = batch
        .iter()
        .filter(|(_, result)| result.is_ok())
        .map(|(id, _)| league_name(state, *id))
        .collect();
    let mut failed: Vec<(String, Vec<String>)> = vec![];
    for (id, result) in batch {
        if let Err(error) = result {
            let reason = error.trim_end_matches('.').to_string();
            let name = league_name(state, *id);
            match failed.iter_mut().find(|(known, _)| *known == reason) {
                Some((_, names)) => names.push(name),
                None => failed.push((reason, vec![name])),
            }
        }
    }
    let first = if applied.is_empty() {
        crate::lang::l("규칙을 적용한 리그가 없습니다.", "No league took the rules.").to_string()
    } else {
        crate::tr!(
            "{}개 리그에 적용했습니다: {}", "Applied to {} leagues: {}",
            applied.len(),
            names_line(&applied, 4)
        )
    };
    let second = match failed.first() {
        // ★v0.2.16(12-09) 일정 안내 = bracket::refresh_schedule 결과(네이티브로 다 덮었으면 「바로 갱신」, 아니면 「껐다 켜기」)
        None => schedule.to_string(),
        Some((reason, names)) => {
            let count: usize = failed.iter().map(|(_, names)| names.len()).sum();
            let more = if failed.len() > 1 {
                crate::tr!(" (다른 이유 {}개)", " (+{} other reasons)", failed.len() - 1)
            } else {
                String::new()
            };
            crate::tr!(
                "못 한 리그 {count}개 — {}: {reason}{more}", "Skipped {count} — {}: {reason}{more}",
                names_line(names, 3)
            )
        }
    };
    (first, second)
}

fn finish_batch(state: &mut State, batch: Vec<(usize, Result<String, String>)>, schedule: &str) {
    let (first, second) = batch_message(state, &batch, schedule);
    let applied: Vec<Target> = batch
        .iter()
        .filter(|(_, result)| result.is_ok())
        .map(|(id, _)| Target::League(*id))
        .collect();
    // 적용된 리그의 「적용 안 한 초안」은 버린다(다시 고르면 저장된 규칙이 보이게)
    state.drafts.retain(|(draft, _)| !applied.contains(&draft.target));
    if state
        .draft
        .as_ref()
        .is_some_and(|draft| applied.contains(&draft.target))
    {
        state.baseline = state.draft.clone();
        state.undo = None;
    }
    state.status = first;
    state.note = second;
}

fn load_library(state: &mut State) {
    let loaded = mod_directory()
        .ok_or_else(|| crate::lang::l("모드 폴더를 찾을 수 없습니다.", "Cannot find the mod folder.").to_string())
        .and_then(|dir| Library::load(&dir));
    match loaded {
        Ok(library) => {
            state.library = library;
            state.library_error = None;
        }
        Err(error) => {
            state.library = Library::default();
            state.library_error = Some(error);
        }
    }
}

fn save_library(state: &State) -> Result<(), String> {
    if let Some(error) = &state.library_error {
        return Err(crate::tr!(
            "{} 파일을 지키려고 바꾸지 않았습니다.", "{} The file was left unchanged.",
            error
        ));
    }
    let dir = mod_directory().ok_or(crate::lang::l("모드 폴더를 찾을 수 없습니다.", "Cannot find the mod folder."))?;
    state.library.save(&dir)
}

fn preset_event(client: &mut StableClient<'_>, state: &mut State, action: Event, confirm: Option<Confirm>) {
    state.preset_status.clear();
    let items = state.library.items();
    let picked = state.preset_pick.and_then(|index| items.get(index)).cloned();
    match action {
        Event::PresetRow(row) => {
            let index = state.preset_page * PRESET_ROWS + row;
            if index < items.len() {
                state.preset_pick = Some(index);
            }
        }
        Event::PresetPage(delta) => {
            state.preset_page = state.preset_page.saturating_add_signed(delta as isize);
        }
        Event::PresetLoad => {
            let (Some(item), Some(draft)) = (picked, state.draft.as_ref()) else {
                return;
            };
            let capacity = state.entry(draft.target).map_or(0, |entry| entry.capacity);
            if item.format.entrants() > capacity {
                state.preset_status = crate::tr!(
                    "이 대회는 {capacity}팀이라 {}팀 프리셋을 쓸 수 없습니다.", "This competition has {capacity} teams; the preset needs {}.",
                    item.format.entrants()
                );
                return;
            }
            let previous = draft.clone();
            if let Some(draft) = &mut state.draft {
                load_preset(draft, item.format, item.play_in);
            }
            state.remember_change(previous);
            if !matches!(state.view, View::Qualifiers | View::PlayIn) {
                state.view = View::Opening;
            }
            state.page = 0;
            state.presets_open = false;
            state.status = crate::tr!(
                "「{}」 프리셋을 불러왔습니다. 「규칙 적용」을 눌러야 이 세이브에 들어갑니다.", "Loaded “{}”. Press Apply to put it in this save.",
                item.name
            );
        }
        Event::PresetRemove => {
            let Some(item) = picked else {
                return;
            };
            if confirm != Some(Confirm::Remove(item.kind)) {
                state.confirm = Some(Confirm::Remove(item.kind));
                state.preset_status = crate::tr!(
                    "「{}」 프리셋을 지우려면 한 번 더 누르세요.", "Click again to remove “{}”.",
                    item.name
                );
                return;
            }
            let before = state.library.clone();
            state.library.remove(item.kind);
            match save_library(state) {
                Ok(()) => {
                    state.preset_pick = None;
                    state.preset_status = match item.kind {
                        PresetKind::Builtin(_) => crate::tr!(
                            "「{}」를 목록에서 뺐습니다. 「기본 프리셋 되살리기」로 되돌릴 수 있습니다.", "Removed “{}”. Restore Built-in Presets brings it back.",
                            item.name
                        ),
                        PresetKind::Custom(_) => crate::tr!("「{}」 프리셋을 지웠습니다.", "Removed “{}”.", item.name),
                    };
                }
                Err(error) => {
                    state.library = before;
                    state.preset_status = error;
                }
            }
        }
        Event::PresetAdd => {
            let Some(draft) = state.draft.as_ref() else {
                return;
            };
            if let Err(error) = draft.format.validate() {
                state.preset_status = error;
                return;
            }
            let typed = client.ui_text_edit_text(&path("presets.name")).unwrap_or_default();
            let name = state.library.name_for(&typed);
            if state.library.has_custom(&name) && confirm != Some(Confirm::Overwrite(name.clone())) {
                state.preset_status = crate::tr!(
                    "「{name}」 프리셋이 이미 있습니다. 한 번 더 누르면 지금 설정으로 덮어씁니다.", "“{name}” already exists. Click again to overwrite it."
                );
                state.confirm = Some(Confirm::Overwrite(name));
                return;
            }
            let cup = matches!(draft.target, Target::Cup(_));
            let format = draft.format.clone();
            let play_in = draft.play_in.clone().filter(|_| cup);
            let before = state.library.clone();
            state.library.add(name.clone(), format, play_in);
            match save_library(state) {
                Ok(()) => {
                    let items = state.library.items();
                    state.preset_pick = items.iter().position(|item| {
                        matches!(item.kind, PresetKind::Custom(_)) && item.name == name
                    });
                    if let Some(index) = state.preset_pick {
                        state.preset_page = index / PRESET_ROWS;
                    }
                    client.ui_set_text_edit_text(&path("presets.name"), "");
                    state.preset_status = crate::tr!("「{name}」 프리셋을 저장했습니다.", "Saved “{name}”.");
                }
                Err(error) => {
                    state.library = before;
                    state.preset_status = error;
                }
            }
        }
        Event::PresetRestore => {
            let before = state.library.clone();
            let count = state.library.restore_builtin();
            match save_library(state) {
                Ok(()) => {
                    state.preset_pick = None;
                    state.preset_status = crate::tr!("기본 프리셋 {count}개를 되살렸습니다.", "Restored {count} built-in presets.");
                }
                Err(error) => {
                    state.library = before;
                    state.preset_status = error;
                }
            }
        }
        _ => {}
    }
}

fn base_label(client: &StableClient<'_>, row: usize) -> &'static str {
    let source = format!(
        "{CONTENTS}.{}.bg.{}",
        ROWS[row],
        if row == 2 { "swiss" } else { "double" }
    );
    match (row, client.ui_selectable_selected(&source) == Some(true)) {
        (2, true) => crate::lang::l("스위스", "Swiss"),
        (2, false) => crate::lang::l("조별 리그", "Group stage"),
        (_, true) => crate::lang::l("더블 엘리미네이션", "Double elimination"),
        (_, false) => crate::lang::l("토너먼트", "Tournament"),
    }
}

fn rule_line(entry: &Competition, rule: &SavedFormat) -> String {
    let format = match &rule.format {
        Format::Knockout { .. } => rule.format.title().to_string(),
        stage => format!("{} → {}", stage.title(), stage.bracket().title()),
    };
    crate::tr!(
        "{} · {}{} · {}팀{}", "{} · {}{} · {} teams{}",
        entry.name,
        if rule.play_in.is_some() {
            crate::lang::l("플레이인 → ", "Play-in → ")
        } else {
            ""
        },
        format,
        rule.format.entrants(),
        if rule.queued { crate::lang::l(" · 예약", " · queued") } else { "" }
    )
}

/// ★v0.2.12(12-08 · 디스코드 seaway 제보) 리그 규칙 요약 = 규칙이 들어간 리그 **전부**.
/// 전에는 선택된 대회 하나(다시 불러오면 플레이어 리그)만 보여, 다른 리그 규칙이 사라진 것처럼 보였다(1호기 재현 · 저장은 유지).
fn league_summary(state: &State) -> Option<String> {
    let applied: Vec<(&Competition, &SavedFormat)> = state
        .catalog
        .iter()
        .filter(|entry| matches!(entry.target, Target::League(_)))
        .filter_map(|entry| entry.saved.as_ref().map(|rule| (entry, rule)))
        .collect();
    match applied.as_slice() {
        [] => None,
        [(entry, rule)] => Some(rule_line(entry, rule)),
        many => {
            let parts: Vec<String> = many
                .iter()
                .map(|(entry, rule)| {
                    crate::tr!(
                        "{} {} {}팀", "{} {} {}",
                        entry.name,
                        short_title(&rule.format),
                        rule.format.entrants()
                    )
                })
                .collect();
            // 행 버튼 글자 칸 712px · 16pt — 1호기 실측 「한국 1부 · 싱글 엘리미네이션 · 6팀」 22자 ≈ 228px → 한국어 섞인 줄 약 60자
            let budget = if crate::lang::ko() { 60 } else { 90 };
            let mut line = crate::tr!("{}개 리그 · ", "{} leagues · ", many.len());
            for (shown, part) in parts.iter().enumerate() {
                let rest = parts.len() - shown;
                let next = if shown == 0 { part.clone() } else { format!(" / {part}") };
                if shown > 0 && line.chars().count() + next.chars().count() > budget {
                    line += &crate::tr!(" 외 {rest}", " +{rest}");
                    break;
                }
                line += &next;
            }
            Some(line)
        }
    }
}

fn summaries(client: &mut StableClient<'_>, state: &State) {
    let saved = |cup| {
        state
            .target(cup)
            .and_then(|target| state.entry(target))
            .and_then(|entry| entry.saved.as_ref().map(|rule| (entry, rule)))
    };
    for (index, key) in ROWS.into_iter().enumerate() {
        let parent = format!("{CONTENTS}.{key}");
        let button = format!("{parent}.playoff_setup");
        if !client.ui_exists(&button) {
            continue;
        }
        let summary = if index == 2 {
            let stage = |cup| {
                saved(cup).map(|(entry, rule)| {
                    format!(
                        "{} · {}",
                        entry.name,
                        match rule.format {
                            Format::Groups { .. } => crate::lang::l("조별 리그", "Group stage"),
                            Format::Swiss { .. } => crate::lang::l("스위스", "Swiss"),
                            _ => crate::lang::l("바로 녹아웃", "Knockout only"),
                        }
                    )
                })
            };
            match (stage(false), stage(true)) {
                (Some(league), Some(cup)) => format!("{league}   /   {cup}"),
                (Some(stage), None) | (None, Some(stage)) => stage,
                (None, None) => crate::tr!("게임 기본 · {}", "Game default · {}", base_label(client, index)),
            }
        } else if let Some(summary) = (index == 0).then(|| league_summary(state)).flatten() {
            summary
        } else if let Some((entry, rule)) = saved(true).filter(|_| index == 1) {
            rule_line(entry, rule)
        } else {
            crate::tr!("게임 기본 · {}", "Game default · {}", base_label(client, index))
        };
        let stock = format!("{parent}.bg");
        if client.ui_visible(&stock) != Some(false) {
            client.ui_set_visible(&stock, false);
        }
        node_text(client, &format!("{button}.caption"), &summary);
    }
}

#[derive(Clone, Copy)]
enum Event {
    Open(usize),
    Close,
    Target(bool),
    Tab(View),
    Page(i32),
    Apply,
    Undo,
    Load,
    Export,
    /// ★v0.2.12
    AllLeagues,
    Presets(bool),
    PresetRow(usize),
    PresetPage(i32),
    PresetLoad,
    PresetRemove,
    PresetAdd,
    PresetRestore,
}

fn event(client: &mut StableClient<'_>, state: &mut State, bridge: &Mutex<Bridge>, action: Event) {
    if state.wait.is_some() && !matches!(action, Event::Close) {
        return;
    }
    // 두 번 눌러 확정: 같은 동작을 다시 누를 때만 이어진다
    let confirm = state.confirm.take();
    if confirm.is_some() {
        state.status.clear();
        state.note.clear();
    }
    if matches!(
        action,
        Event::PresetRow(_) | Event::PresetPage(_) | Event::PresetLoad | Event::PresetRemove | Event::PresetAdd | Event::PresetRestore
    ) {
        preset_event(client, state, action, confirm);
        render(client, state);
        return;
    }
    match action {
        Event::Open(row) => {
            let cup = row == 1;
            let Some(target) = state.target(cup) else {
                state.open_after_list = Some(row);
                return;
            };
            state.select(target);
            state.view = if cup { View::Qualifiers } else { View::Opening };
            state.page = 0;
            state.visible = true;
            state.presets_open = false;
            load_library(state);
            client.ui_set_visible(ROOT, true);
        }
        Event::Close => {
            state.visible = false;
            state.presets_open = false;
            client.ui_set_visible(ROOT, false);
        }
        Event::Target(cup) => {
            if let Some(target) = state.target(cup) {
                state.select(target);
            }
        }
        Event::Tab(view) => {
            state.view = view;
            state.page = 0;
        }
        Event::Page(delta) => state.page = state.page.saturating_add_signed(delta as isize),
        Event::Apply => submit(state, bridge, false),
        Event::AllLeagues => {
            if confirm == Some(Confirm::AllLeagues) {
                submit(state, bridge, true);
            } else {
                state.confirm = Some(Confirm::AllLeagues);
                state.status = crate::tr!(
                    "한 번 더 누르면 국내 리그 {}개 모두에 지금 편집 중인 규칙을 적용합니다.", "Click again to apply the rules in the editor to all {} leagues.",
                    league_count(state)
                );
                state.note = crate::lang::l(
                    "플레이오프가 이미 시작됐거나 팀 수가 모자란 리그는 건너뜁니다.", "Leagues whose playoffs started or that have too few teams are skipped.",
                )
                .into();
            }
        }
        Event::Presets(open) => {
            state.presets_open = open;
            state.preset_status.clear();
            if open {
                load_library(state);
                state.preset_page = 0;
                state.preset_pick = None;
            }
        }
        Event::PresetRow(_) | Event::PresetPage(_) | Event::PresetLoad | Event::PresetRemove | Event::PresetAdd | Event::PresetRestore => {}
        Event::Undo => {
            if let Some(previous) = state.undo.take() {
                state.status.clear();
                state.draft = Some(previous);
            }
        }
        Event::Load => match import() {
            Ok(format) => {
                if let Some(draft) = &mut state.draft {
                    let previous = draft.clone();
                    draft.with_format(format);
                    if !matches!(state.view, View::Qualifiers | View::PlayIn) {
                        state.view = View::Opening;
                    }
                    state.page = 0;
                    state.remember_change(previous);
                }
            }
            Err(error) => state.status = error,
        },
        Event::Export => {
            state.status = match &state.draft {
                Some(draft) => export(&draft.format).unwrap_or_else(|error| error),
                None => crate::lang::l("내보낼 규칙이 없습니다.", "No rules to export.").into(),
            };
        }
    }
    render(client, state);
}

/// ★v0.2.18 한 번 클릭에 한 번만 처리한다.
/// stable 호스트는 클릭 처리기를 노드 경로로 프로세스 끝까지 들고 있어서, 창이 다시 만들어지거나
/// 언어가 바뀐 뒤 같은 경로에 또 등록하면 한 번 클릭에 처리기가 여러 개 돈다(「다음」이 1→3 으로 뛴 원인).
/// 사람이 같은 버튼을 한 프레임에 두 번 누를 수는 없으니, 같은 프레임에 같은 노드가 다시 오면 버린다.
fn first_click(node: &str) -> bool {
    static FIRED: Mutex<(u64, Vec<String>)> = Mutex::new((u64::MAX, Vec::new()));
    let frame = FRAME.load(Relaxed);
    let mut fired = FIRED.lock().unwrap_or_else(|error| error.into_inner());
    if fired.0 != frame {
        fired.0 = frame;
        fired.1.clear();
    }
    if fired.1.iter().any(|seen| seen == node) {
        return false;
    }
    fired.1.push(node.to_owned());
    true
}

impl Editor {
    fn register(
        &self,
        client: &mut StableClient<'_>,
        node: String,
        action: Event,
        handlers: &mut Vec<String>,
    ) {
        if handlers.contains(&node) || !client.ui_exists(&node) {
            return;
        }
        let state = self.state.clone();
        let bridge = self.bridge.clone();
        let key = node.clone();
        if client.ui_register_click(&node, "", move |client| {
            if !first_click(&key) {
                return;
            }
            event(
                client,
                &mut state.lock().unwrap_or_else(|error| error.into_inner()),
                &bridge,
                action,
            );
        }) {
            handlers.push(node);
        }
    }
}

impl StableExtension for Editor {
    fn post_update(&self, client: &mut StableClient<'_>, _dt_micros: u64) {
        let frame = FRAME.fetch_add(1, Relaxed) + 1;
        crate::lang::poll(client, frame);
        let main = client.client_scene_kind() == Some(ClientSceneKindV1::Main);
        if main {
            let views = self.bridge.lock().unwrap_or_else(|error| error.into_inner()).brackets.clone();
            let mut overlay = self.overlay.lock().unwrap_or_else(|error| error.into_inner());
            crate::bracket::frame(client, &views, &mut overlay, crate::lang::gen());
            crate::bracket::schedule_probe(client, frame);
        }
        let options = main
            && client.ui_visible("pause_ui.option") == Some(true)
            && client.ui_visible(OPTIONS) == Some(true);
        if !options {
            let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
            if state.options_open {
                state.visible = false;
                state.options_open = false;
                client.ui_set_visible(ROOT, false);
            }
            if !client.ui_exists(ROOT) {
                state.dropdowns.clear();
                self.handlers
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .clear();
                if !main {
                    *state = State::default();
                }
            }
            return;
        }
        // 게임 언어가 바뀌면 고정 문구가 박힌 노드(편집 창·대회 탭 행 버튼)를 지우고 새 언어로 다시 만든다.
        let lang_gen = crate::lang::gen();
        let relang = LANG_GEN.swap(lang_gen, Relaxed) != lang_gen;
        if relang {
            if client.ui_exists(ROOT) {
                client.ui_remove_node(ROOT);
            }
            for key in ROWS {
                let node = format!("{CONTENTS}.{key}.playoff_setup");
                if client.ui_exists(&node) {
                    client.ui_remove_node(&node);
                }
            }
            self.handlers
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .clear();
            let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
            state.dropdowns.clear();
            state.refresh_dropdowns = true;
        }
        if !client.ui_exists(ROOT) {
            client.ui_spawn_source(OPTIONS, &popup_source());
            let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
            if state.visible {
                client.ui_set_visible(ROOT, true);
                state.dropdowns.clear();
                render(client, &mut state);
            }
        }
        let mut handlers = self
            .handlers
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        for (index, key) in ROWS.into_iter().enumerate() {
            let parent = format!("{CONTENTS}.{key}");
            let full = format!("{parent}.playoff_setup");
            if client.ui_exists(&parent) && !client.ui_exists(&full) {
                let caption = label(
                    "caption",
                    12,
                    0,
                    if index == 2 { 826 } else { 712 },
                    40,
                    16,
                    "",
                );
                let source = if index == 2 {
                    format!(
                        "playoff_setup:empty {{ x:255px; width:852px; height:40px; {caption} }}"
                    )
                } else {
                    let action = label("action", 747, 0, 96, 40, 16, crate::lang::l("편집  ›", "Edit  ›"));
                    format!("playoff_setup:color_icon_button {{ x:255px; width:852px; height:40px;
                        btn:{{ color:#4a4c56ff; stroke:1; back_color:#1d1f2cff; rounding:Uniform {{ rounding:8; }} }}
                        hover:{{ btn:{{ color:#a5a5abff; }} }} {caption} {action} }}")
                };
                client.ui_spawn_source(&parent, &source);
            }
            if index < 2 {
                self.register(client, full, Event::Open(index), &mut handlers);
            }
        }
        for (id, action) in [
            ("close", Event::Close),
            ("domestic", Event::Target(false)),
            ("international", Event::Target(true)),
            ("opening", Event::Tab(View::Opening)),
            ("bracket", Event::Tab(View::Bracket)),
            ("qualifiers", Event::Tab(View::Qualifiers)),
            ("play_in", Event::Tab(View::PlayIn)),
            ("prev", Event::Page(-1)),
            ("next", Event::Page(1)),
            ("apply", Event::Apply),
            ("undo", Event::Undo),
            ("load", Event::Load),
            ("export", Event::Export),
            ("all_leagues", Event::AllLeagues),
            ("presets_open", Event::Presets(true)),
            ("presets.back", Event::Presets(false)),
            ("presets.prev", Event::PresetPage(-1)),
            ("presets.next", Event::PresetPage(1)),
            ("presets.load", Event::PresetLoad),
            ("presets.remove", Event::PresetRemove),
            ("presets.add", Event::PresetAdd),
            ("presets.restore", Event::PresetRestore),
        ] {
            self.register(client, path(id), action, &mut handlers);
        }
        for row in 0..PRESET_ROWS {
            self.register(client, path(&format!("presets.p{row}")), Event::PresetRow(row), &mut handlers);
        }
        self.register(client, format!("{ROOT}.shade"), Event::Close, &mut handlers);
        drop(handlers);
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if !state.options_open {
            state.options_open = true;
            client.send_command(LIST_COMMAND, b"list");
        }
        if let Some(nonce) = state.queued.take() {
            if !client.send_command(COMMAND, nonce.to_string().as_bytes()) {
                self.bridge
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .pending = None;
                state.wait = None;
                state.status = crate::lang::l("게임 서버에 연결할 수 없습니다.", "Cannot reach the game server.").into();
                render(client, &mut state);
            }
        }
        let (catalog, reply, error) = {
            let mut bridge = self
                .bridge
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            (
                bridge.catalog.take(),
                bridge.reply.take().map(|reply| (reply, bridge.batch.take())),
                bridge.progression_error.clone(),
            )
        };
        if let Some(mut catalog) = catalog {
            for entry in &mut catalog {
                if let Some(name) = client.i18n(&entry.name).or_else(|| {
                    entry
                        .name
                        .strip_prefix('#')
                        .and_then(|key| client.i18n(key))
                }) {
                    entry.name = name;
                }
            }
            state.catalog = catalog;
            if let Some(row) = state.open_after_list.take() {
                event(client, &mut state, &self.bridge, Event::Open(row));
            }
            render(client, &mut state);
        }
        if let Some(((target, reply), batch)) = reply {
            state.wait = None;
            // ★v0.2.16(12-09) 적용 결과를 받은 이 프레임(클라 스레드)에서 일정 달력이 그리는 클라 경기 사본을 서버 값으로 덮는다
            let applied = batch.as_ref().map_or(reply.is_ok(), |batch| batch.iter().any(|(_, result)| result.is_ok()));
            let schedule = if applied { crate::bracket::refresh_schedule(client) } else { String::new() };
            if let Some(batch) = batch {
                finish_batch(&mut state, batch, &schedule);
            } else {
                state.status = match reply {
                    Ok(message) => {
                        if state
                            .draft
                            .as_ref()
                            .is_some_and(|draft| draft.target == target)
                        {
                            state.baseline = state.draft.clone();
                            state.undo = None;
                        }
                        if schedule.is_empty() { message } else { format!("{message} {schedule}") }
                    }
                    Err(error) => error,
                };
            }
            render(client, &mut state);
        } else if state
            .wait
            .is_some_and(|time| time.elapsed() > Duration::from_secs(15))
        {
            self.bridge
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pending = None;
            state.wait = None;
            state.status = crate::lang::l("로컬 게임 서버 응답을 받지 못했습니다.", "No response from the local game server.").into();
            render(client, &mut state);
        } else if error.is_some() && error != state.last_error {
            state.last_error = error.clone();
            if let Some(error) = error {
                state.status = error;
                render(client, &mut state);
            }
        }
        if state.visible && state.wait.is_none() {
            update_dropdowns(client, &mut state);
        }
        summaries(client, &state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_json_imports_back_to_the_same_format() {
        for format in [
            format::grouped(8, 2, 2, 1, 3),
            serde_json::from_str::<Format>(include_str!("../playoffs.example.json")).unwrap(),
        ] {
            let json = serde_json::to_string_pretty(&format).unwrap();
            let back: Format = serde_json::from_str(&json).unwrap();
            assert_eq!(back, format);
            assert!(back.validate().is_ok());
        }
    }

    #[test]
    fn selecting_another_groups_rank_swaps_the_two_positions() {
        crate::lang::set_ko(true);
        let mut state = State::default();
        state.draft = Some(Draft {
            target: Target::League(0),
            format: format::grouped(8, 2, 2, 1, 3),
            qualifiers: vec![],
            play_in: None,
            free: true,
            berths: None,
        });
        choose(&mut state, Field::Group(0, 0), Choice::Seed(2));
        let format = state.draft.unwrap().format;
        assert!(format.validate().is_ok());
        let Format::Groups { groups, .. } = format else {
            panic!("expected groups")
        };
        assert_eq!((groups[0][0], groups[1][0]), (2, 1));
    }

    #[test]
    fn cup_qualifier_drop_down_keeps_each_selection_unique() {
        crate::lang::set_ko(true);
        let mut draft = Draft {
            target: Target::Cup(2),
            format: Preset::Group8.format(),
            qualifiers: vec![],
            play_in: None,
            free: true,
            berths: None,
        };
        draft.with_format(Preset::Group8.format());
        let explicit = CupSeed::League { id: 0, rank: 2 };
        draft.change_qualifier(0, explicit);
        draft.change_qualifier(1, explicit);
        assert_eq!(draft.qualifiers[..2], [CupSeed::Default(2), explicit]);
    }

    #[test]
    fn play_in_has_its_own_bracket_and_one_reserved_main_slot() {
        crate::lang::set_ko(true);
        let mut state = State {
            draft: Some(Draft {
                target: Target::Cup(2),
                format: Preset::WorldsSwiss.format(),
                qualifiers: (1..=16).map(CupSeed::Default).collect(),
                play_in: None,
                free: true,
                berths: None,
            }),
            ..State::default()
        };
        choose(
            &mut state,
            Field::PlayInMode,
            Choice::PlayInMode(Some((true, false))),
        );
        choose(&mut state, Field::PlayInSeed, Choice::PlayInSeed(2));
        choose(&mut state, Field::BestOf(true, 0), Choice::BestOf(3));
        let draft = state.draft.as_ref().unwrap();
        let play_in = draft.play_in.as_ref().unwrap();
        assert_eq!(draft.qualifiers.len(), 19);
        assert_eq!(play_in.bracket.seeds, 4);
        assert_eq!(play_in.bracket.matches[0].best_of, 3);
        assert_eq!(play_in.direct_index(1), Some(0));
        assert_eq!(play_in.direct_index(2), None);
        assert_eq!(play_in.direct_index(3), Some(1));
        assert_eq!(seed_caption(&state, draft, 2), "플레이인 우승팀");
        assert!(draft.validate().is_ok());
        choose(&mut state, Field::PlayInMode, Choice::PlayInMode(None));
        assert_eq!(state.draft.as_ref().unwrap().qualifiers.len(), 16);
    }

    /// ★v0.2.15 플레이인 2팀 진출: 결승을 안 치르고 두 자리가 본선으로 · 참가 자리가 하나 줄어든다
    #[test]
    fn play_in_with_two_qualifiers_reserves_two_main_slots() {
        crate::lang::set_ko(true);
        let mut state = State {
            draft: Some(Draft {
                target: Target::Cup(2),
                format: Preset::Msi.format(),
                qualifiers: (1..=8).map(CupSeed::Default).collect(),
                play_in: None,
                free: true,
                berths: None,
            }),
            view: View::PlayIn,
            ..State::default()
        };
        // 싱글 · 2팀 진출: 팀 수가 최소 4로 올라가고 2번 자리 기본값 = 1번 자리 바로 위
        choose(&mut state, Field::PlayInMode, Choice::PlayInMode(Some((false, true))));
        let draft = state.draft.as_ref().unwrap();
        let stage = draft.play_in.as_ref().unwrap();
        assert_eq!((stage.bracket.seeds, stage.main_seed, stage.second_seed), (4, 8, Some(7)));
        assert_eq!(draft.qualifiers.len(), 8 + 4 - 2);
        assert!(draft.validate().is_ok());
        assert_eq!(seed_caption(&state, draft, 8), "플레이인 1번 진출팀");
        assert_eq!(seed_caption(&state, draft, 7), "플레이인 2번 진출팀");
        assert!(options_for(&state, Field::PlayInTeams).iter().all(|(_, c)| matches!(c, Choice::PlayInTeams(n) if *n >= 4)));
        // 참가팀 줄 이름: 본선 1~6번 → 플레이인 1~4번
        state.view = View::Qualifiers;
        let names: Vec<_> = rows(&state, state.draft.as_ref().unwrap()).into_iter().map(|row| row.name).collect();
        assert_eq!(names, ["본선 1번", "본선 2번", "본선 3번", "본선 4번", "본선 5번", "본선 6번",
            "플레이인 1번", "플레이인 2번", "플레이인 3번", "플레이인 4번"]);
        // 플레이인 대진 목록: 마지막 줄(결승) = 경기 없음 · 시드 칸은 플레이인 참가 자리
        state.view = View::PlayIn;
        let rows_now = rows(&state, state.draft.as_ref().unwrap());
        assert_eq!(rows_now.last().unwrap().name, "본선 진출 (경기 없음)");
        assert_eq!(rows_now[0].values[0].as_ref().unwrap().1, "기본 시드 7번");
        // 자리 고르기: 1번 자리를 2번 자리 값으로 고르면 서로 바뀐다
        choose(&mut state, Field::PlayInSeed, Choice::PlayInSeed(7));
        let stage = state.draft.as_ref().unwrap().play_in.as_ref().unwrap();
        assert_eq!((stage.main_seed, stage.second_seed), (7, Some(8)));
        choose(&mut state, Field::PlayInSeed2, Choice::PlayInSeed2(1));
        let draft = state.draft.as_ref().unwrap();
        assert_eq!(draft.play_in.as_ref().unwrap().second_seed, Some(1));
        assert!(draft.validate().is_ok());
        // 1팀 진출로 되돌리면 참가 자리 11 · 2번 자리 없음
        choose(&mut state, Field::PlayInMode, Choice::PlayInMode(Some((false, false))));
        let draft = state.draft.as_ref().unwrap();
        assert_eq!(draft.play_in.as_ref().unwrap().second_seed, None);
        assert_eq!(draft.qualifiers.len(), 11);
        assert!(draft.validate().is_ok());
    }

    fn cup_with_berths() -> State {
        // 게임 배정 예: 리그 10 1~4위, 리그 20 1~4위, 리그 30 1~3위, 리그 40 1~3위, 리그 50·60 1위
        let mut slots = vec![];
        for rank in 1..=4u8 {
            for (league, top) in [(10, 4), (20, 4), (30, 3), (40, 3), (50, 1), (60, 1)] {
                if rank <= top {
                    slots.push((league, rank));
                }
            }
        }
        assert_eq!(slots.len(), 16);
        State {
            catalog: vec![Competition {
                target: Target::Cup(2),
                name: "Cup".into(),
                capacity: 16,
                saved: None,
                timing: Timing::Future,
                berths: Some(crate::tournament::Berths {
                    slots,
                    source: crate::tournament::BerthSource::Season { year: 2026, season: 0 },
                }),
            }],
            ..State::default()
        }
    }

    #[test]
    fn game_mode_offers_only_the_games_berths_and_swaps_inside_them() {
        crate::lang::set_ko(true);
        let mut state = cup_with_berths();
        state.select(Target::Cup(2));
        choose(&mut state, Field::Preset, Choice::Preset(Preset::WorldsSwiss.format(), None));
        let draft = state.draft.as_ref().unwrap();
        assert!(!draft.free);
        assert_eq!(draft.qualifiers.len(), 16);
        assert!(draft.validate().is_ok());
        assert!(draft.qualifiers.iter().all(|seed| matches!(seed, CupSeed::League { .. })));
        // 리그 목록 = 게임이 자리를 준 리그 6개뿐, 순위 = 그 리그가 받은 순위뿐
        let regions = options_for(&state, Field::Region(0));
        assert_eq!(regions.len(), 6);
        let first = draft.qualifiers[0];
        let CupSeed::League { id, .. } = first else { panic!() };
        let ranks = options_for(&state, Field::Rank(0));
        let expected = draft.berths.as_ref().unwrap().iter().filter(|b| b.0 == id).count();
        assert_eq!(ranks.len(), expected);
        // 다른 리그를 고르면 그 리그의 자리와 서로 바뀐다(중복 없음 · 여전히 게임 자리 안)
        choose(&mut state, Field::Region(0), Choice::Region(Some(60)));
        let draft = state.draft.as_ref().unwrap();
        assert_eq!(draft.qualifiers[0], CupSeed::League { id: 60, rank: 1 });
        assert!(draft.qualifiers.contains(&first));
        assert!(draft.validate().is_ok());
        // 플레이인으로 자리가 19개가 되면 게임 기준으로는 못 채운다 → 자유 지정이면 된다
        choose(&mut state, Field::PlayInMode, Choice::PlayInMode(Some((true, false))));
        assert!(state.draft.as_ref().unwrap().validate().is_err());
        choose(&mut state, Field::SeedMode, Choice::SeedMode(true));
        assert!(state.draft.as_ref().unwrap().validate().is_ok());
        assert_eq!(options_for(&state, Field::Region(0))[0].0, "게임 기본 선발");
    }

    #[test]
    fn switching_back_to_game_mode_replaces_outside_picks() {
        crate::lang::set_ko(true);
        let mut state = cup_with_berths();
        state.select(Target::Cup(2));
        choose(&mut state, Field::Preset, Choice::Preset(Preset::WorldsSwiss.format(), None));
        choose(&mut state, Field::SeedMode, Choice::SeedMode(true));
        // 자유 지정에서 게임 배정에 없는 리그 10 의 9위를 넣고
        let draft = state.draft.as_mut().unwrap();
        draft.change_qualifier(3, CupSeed::League { id: 10, rank: 9 });
        choose(&mut state, Field::SeedMode, Choice::SeedMode(false));
        let draft = state.draft.as_ref().unwrap();
        assert!(draft.validate().is_ok());
        assert!(!draft.qualifiers.contains(&CupSeed::League { id: 10, rank: 9 }));
        let unique: std::collections::BTreeSet<_> = draft.qualifiers.iter().collect();
        assert_eq!(unique.len(), 16);
    }

    #[test]
    fn english_game_shows_english_captions() {
        crate::lang::set_ko(false);
        assert_eq!(series_caption(1), "BO1");
        assert_eq!(series_caption(5), "BO5");
        assert_eq!(format::seeded_bracket(4, 5, true).title(), "Double elimination");
        assert_eq!(seed_mode_caption(false), "Game berths");
        crate::lang::set_ko(true);
        assert_eq!(series_caption(5), "5전 3선승");
    }

    #[test]
    fn rules_saved_before_seed_modes_read_as_free() {
        crate::lang::set_ko(true);
        let rule = crate::tournament::Rule {
            format: Preset::Group8.format(),
            entrants: (1..=8).map(CupSeed::Default).collect(),
            play_in: None,
            applied: None,
            skip: None,
            free: false,
        };
        let mut json: serde_json::Value = serde_json::to_value(&rule).unwrap();
        json.as_object_mut().unwrap().remove("free");
        let old: crate::tournament::Rule = serde_json::from_value(json).unwrap();
        assert!(old.free);
    }

    #[test]
    fn revisiting_a_draft_keeps_edits_and_undo_without_rebuilding_same_format() {
        crate::lang::set_ko(true);
        let league = Target::League(0);
        let cup = Target::Cup(2);
        let mut state = State {
            catalog: vec![
                Competition {
                    target: league,
                    name: "League".into(),
                    capacity: 8,
                    saved: None,
                    timing: Timing::Current,
                    berths: None,
                },
                Competition {
                    target: cup,
                    name: "Cup".into(),
                    capacity: 16,
                    saved: None,
                    timing: Timing::Future,
                    berths: None,
                },
            ],
            ..State::default()
        };
        state.select(league);
        let initial = state.draft.clone().unwrap();
        choose(
            &mut state,
            Field::Preset,
            Choice::Preset(Preset::Group8.format(), None),
        );
        choose(&mut state, Field::Group(0, 0), Choice::Seed(2));
        let edited = state.draft.clone().unwrap();
        let undo = state.undo.clone();
        choose(
            &mut state,
            Field::Preset,
            Choice::Format(Preset::Group8.format()),
        );
        choose(&mut state, Field::Entrants, Choice::Entrants(8));
        assert!(state.draft.as_ref() == Some(&edited));
        state.select(cup);
        assert!(state.view == View::Qualifiers);
        assert!(!state.dirty());
        state.select(league);
        assert!(state.dirty());
        assert!(state.baseline.as_ref() == Some(&initial));
        assert!(state.draft.as_ref() == Some(&edited));
        assert!(state.undo == undo);
    }

    fn league(id: usize, name: &str, saved: Option<Format>) -> Competition {
        Competition {
            target: Target::League(id),
            name: name.into(),
            capacity: 10,
            saved: saved.map(|format| SavedFormat {
                format,
                qualifiers: vec![],
                play_in: None,
                queued: false,
                free: true,
            }),
            timing: Timing::Current,
            berths: None,
        }
    }

    #[test]
    fn league_summary_lists_every_league_with_rules_not_only_the_selected_one() {
        crate::lang::set_ko(true);
        let mut state = State {
            catalog: vec![
                league(1, "한국 1부", Some(Preset::Knockout6.format())),
                league(2, "중국 1부", Some(Preset::Lck2025.format())),
                league(3, "유럽 1부", Some(Preset::Knockout6.format())),
                league(4, "미국 1부", None),
            ],
            ..State::default()
        };
        state.active[0] = Some(Target::League(1));
        let line = league_summary(&state).unwrap();
        assert_eq!(line, "3개 리그 · 한국 1부 싱글 6팀 / 중국 1부 더블 6팀 / 유럽 1부 싱글 6팀");
        state.catalog.truncate(1);
        assert_eq!(league_summary(&state).unwrap(), "한국 1부 · 싱글 엘리미네이션 · 6팀");
        state.catalog = (1..=9).map(|id| league(id, &format!("리그 {id}"), Some(Preset::Knockout6.format()))).collect();
        let line = league_summary(&state).unwrap();
        assert!(line.starts_with("9개 리그 · 리그 1 싱글 6팀"), "{line}");
        assert!(line.contains(" 외 "), "{line}");
        state.catalog = vec![league(4, "미국 1부", None)];
        assert!(league_summary(&state).is_none());
    }

    #[test]
    fn batch_result_names_applied_leagues_and_groups_skipped_ones_by_reason() {
        crate::lang::set_ko(true);
        let mut state = State {
            catalog: vec![
                league(1, "한국 1부", None),
                league(2, "중국 1부", None),
                league(3, "유럽 1부", None),
                league(4, "미국 1부", None),
            ],
            ..State::default()
        };
        let started = "이 시즌의 플레이오프 일정이 시작되어 새 형식을 적용할 수 없습니다.".to_string();
        let batch = vec![
            (1, Ok("ok".to_string())),
            (2, Err(started.clone())),
            (3, Ok("ok".to_string())),
            (4, Err(started)),
        ];
        let (first, second) = batch_message(&state, &batch, "");
        assert_eq!(first, "2개 리그에 적용했습니다: 한국 1부 · 유럽 1부");
        assert_eq!(second, "못 한 리그 2개 — 중국 1부 · 미국 1부: 이 시즌의 플레이오프 일정이 시작되어 새 형식을 적용할 수 없습니다");
        // 적용된 리그의 남은 초안은 버리고, 지금 보고 있는 리그가 적용됐으면 「편집 중」이 아니게
        state.select(Target::League(2));
        let draft = state.draft.clone().unwrap();
        let mut edited = draft.clone();
        edited.format = Preset::Lck2025.format();
        state.draft = Some(edited);
        state.select(Target::League(3));
        state.draft.as_mut().unwrap().format = Preset::Lck2025.format();
        assert_eq!(state.drafts.len(), 1);
        finish_batch(&mut state, batch, "");
        assert_eq!(state.drafts.len(), 1, "중국 1부(못 한 리그)의 초안은 남는다");
        assert!(!state.dirty());
        assert!(state.note.starts_with("못 한 리그 2개"));
    }
}
