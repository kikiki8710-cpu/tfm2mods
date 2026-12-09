//! 모드 목록 읽기(mod.mod_info 직접 스캔) · 폴더 트리 저장(folders.json) · 켜기/끄기(mods.json 직접 쓰기) · mods.json 감시.
//! 켜기/끄기 근거 = S1(0.8.0 · 12-10): 게임은 세션 중·정상 종료 때 mods.json 을 다시 쓰지 않는다 → 직접 쓰고 재시작 때 적용.
//! 코드 모드는 `enabled_mods` 와 `accepted_code_mod_warnings` 둘 다 있어야 켜진다(DONE 「코드모드 켜기=두 목록」).
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use crate::{log, mod_dir};

static GAME_VER: OnceLock<(u32, u32, u32)> = OnceLock::new();
/// 게임 기동 직후(INIT) mods.json 의 enabled_mods = 이번 세션에 실제로 켜진 모드(추정 — 게임이 기동 때 정리한 뒤의 값).
static LOADED: OnceLock<Vec<String>> = OnceLock::new();
static BACKED_UP: AtomicBool = AtomicBool::new(false);
const TREE_FILE: &str = "folders.json";
const TREE_MAX: usize = 1 << 20;

pub fn init_snapshot(ver: (u32, u32, u32)) {
    let _ = GAME_VER.set(ver);
    let enabled = enabled_list(&mods_json_path().and_then(|p| read_json(&p)));
    log(&format!("세션 시작 시 켜진 모드 {}개", enabled.len()));
    let _ = LOADED.set(enabled);
}

/// `<게임>` = mods 폴더의 부모. 모드 폴더 = `<게임>\mods\<MOD_ID>`.
/// 게임 폴더 = 게임 exe 가 있는 폴더. ★릴리스 전(12-10) 정정: 예전엔 「모드 폴더의 두 단계 위」로 구했는데
/// 창작마당 설치본(`<steamapps>\workshop\content\3009300\<id>`)이면 엉뚱한 곳이 나와 mods.json 을 못 찾는다.
pub fn game_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// 유저 데이터 폴더 = `<게임>\ModData\tfm2_mod_manager`(폴더 트리·배율·mods.json 백업).
/// 모드 폴더에 두면 창작마당 갱신 때 지워질 수 있다. 처음 한 번 옛 위치(모드 폴더)의 파일을 옮겨 온다(복사).
pub fn user_dir() -> Option<PathBuf> {
    let d = game_dir()?.join("ModData").join("tfm2_mod_manager");
    if std::fs::create_dir_all(&d).is_err() {
        return None;
    }
    static MIGRATED: AtomicBool = AtomicBool::new(false);
    if !MIGRATED.swap(true, Ordering::Relaxed) {
        if let Some(old) = mod_dir() {
            for name in [TREE_FILE, "view_zoom.txt"] {
                let (src, dst) = (old.join(name), d.join(name));
                if src.is_file() && !dst.exists() {
                    let r = std::fs::copy(&src, &dst);
                    log(&format!("[data] 옛 위치에서 {name} 가져옴: {:?}", r.map(|_| ())));
                }
            }
        }
    }
    Some(d)
}

pub fn mods_json_path() -> Option<PathBuf> {
    Some(game_dir()?.join("config").join("game").join("mods.json"))
}

/// `<steamapps>\workshop\content\3009300` (게임 = `<steamapps>\common\<게임>`).
fn workshop_dir() -> Option<PathBuf> {
    Some(game_dir()?.parent()?.parent()?.join("workshop").join("content").join("3009300"))
}

fn read_json(path: &Path) -> Option<Value> {
    let raw = std::fs::read(path).ok()?;
    let raw = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw);
    serde_json::from_slice(raw).ok()
}

fn str_list(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn enabled_list(mods_json: &Option<Value>) -> Vec<String> {
    mods_json.as_ref().map(|v| str_list(&v["enabled_mods"])).unwrap_or_default()
}

/// 임시 파일에 쓴 뒤 바꿔 끼운다(쓰다 끊겨도 원본이 반쯤 남지 않게). BOM 없는 UTF-8.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("modmgr_tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("임시 파일 쓰기: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("교체: {e}"))
}

/// `">=0.8.0, <0.8.1"` 같은 범위가 지금 게임 버전에 맞는가. 읽을 수 없으면 None.
fn range_ok(range: &str) -> Option<bool> {
    let cur = *GAME_VER.get()?;
    let mut any = false;
    for part in range.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (op, ver) = ["<=", ">=", "<", ">", "="]
            .iter()
            .find_map(|op| part.strip_prefix(op).map(|v| (*op, v.trim())))
            .unwrap_or(("=", part));
        let mut it = ver.split('.').map(|x| x.trim().parse::<u32>());
        let v = (it.next()?.ok()?, it.next().unwrap_or(Ok(0)).ok()?, it.next().unwrap_or(Ok(0)).ok()?);
        let ok = match op {
            "<=" => cur <= v,
            ">=" => cur >= v,
            "<" => cur < v,
            ">" => cur > v,
            _ => cur == v,
        };
        if !ok {
            return Some(false);
        }
        any = true;
    }
    any.then_some(true)
}

fn has_code(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten().any(|e| {
                e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("dll")) && e.path().is_file()
            })
        })
        .unwrap_or(false)
}

struct Ctx {
    enabled: HashSet<String>,
    accepted: HashSet<String>,
    loaded: HashSet<String>,
}

fn mod_entry(info_path: &Path, source: &str, item: Option<&str>, c: &Ctx) -> Option<Value> {
    let info = read_json(info_path)?;
    let dir = info_path.parent().unwrap_or(Path::new(""));
    // mod_id → id → 폴더 이름 순. 게임도 mod_id 없는 모드를 폴더 이름으로 enabled_mods 에 넣는다(12-10 tfm2_custom_playoffs 실측).
    let id = ["mod_id", "id"]
        .iter()
        .find_map(|k| info[*k].as_str().filter(|s| !s.is_empty()).map(str::to_string))
        .or_else(|| dir.file_name().map(|n| n.to_string_lossy().to_string()))?;
    if id.is_empty() || id == "base" {
        return None;
    }
    let mut base = String::new();
    let mut deps = Vec::new();
    for d in info["dependencies"].as_array().into_iter().flatten() {
        let did = d["mod_id"].as_str().unwrap_or("");
        let ver = d["version"].as_str().unwrap_or("");
        if did == "base" {
            base = ver.to_string();
        } else if !did.is_empty() {
            deps.push(json!({"id": did, "version": ver}));
        }
    }
    // contains_code 가 적혀 있으면 그걸, 없으면 폴더에 dll 이 있나로.
    let code = info["contains_code"].as_bool().unwrap_or_else(|| has_code(dir));
    Some(json!({
        "id": id,
        "name": info["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(&id),
        "author": info["author"].as_str().unwrap_or(""),
        "version": info["version"].as_str().unwrap_or(""),
        "description": info["description"].as_str().unwrap_or(""),
        "updated": info["last_updated"].as_str().unwrap_or(""),
        "deps": deps,
        "base": base,
        "compatible": range_ok(&base),
        "code": code,
        "source": source,
        "item": item,
        "enabled": c.enabled.contains(&id),
        "accepted": c.accepted.contains(&id),
        "loaded": c.loaded.contains(&id),
        "folder": dir.display().to_string(),
    }))
}

/// 모드 폴더를 탐색기로 연다(12-10 유저 요청 — 창작마당 모드는 번호 폴더라 찾기 어렵다).
/// 웹이 준 경로는 믿지 않는다: id 로 설치 목록을 다시 훑어 그 모드의 폴더를 찾고,
/// 그 폴더가 `<게임>\mods` 나 창작마당 content 폴더 안의 실제 폴더일 때만 연다.
pub fn open_folder(m: &Value) -> Option<Value> {
    let id = m["id"].as_str()?;
    let (_, c) = ctx_now();
    let dir = installed_mods(&c)
        .into_iter()
        .find(|x| x["id"].as_str() == Some(id))
        .and_then(|x| x["folder"].as_str().map(PathBuf::from));
    let err = |d: &str| Some(json!({"kind": "error", "code": "open", "detail": d}));
    let Some(dir) = dir else { return err(id) };
    let roots: Vec<PathBuf> = [game_dir().map(|g| g.join("mods")), workshop_dir()]
        .into_iter()
        .flatten()
        .filter_map(|r| r.canonicalize().ok())
        .collect();
    let Ok(real) = dir.canonicalize() else { return err(&dir.display().to_string()) };
    if !real.is_dir() || !roots.iter().any(|r| real.starts_with(r) && real != *r) {
        log(&format!("[open] 거부 {}", real.display()));
        return err(&dir.display().to_string());
    }
    // canonicalize 는 \\?\ 접두를 붙이는데 탐색기가 그 꼴을 못 여는 경우가 있어 원래 경로로 연다
    match std::process::Command::new("explorer.exe").arg(&dir).spawn() {
        Ok(_) => {
            log(&format!("[open] {}", dir.display()));
            None
        }
        Err(e) => err(&e.to_string()),
    }
}

fn installed_mods(c: &Ctx) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(dir) = game_dir().map(|g| g.join("mods")) {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let info = e.path().join("mod.mod_info");
            if info.is_file() {
                out.extend(mod_entry(&info, "local", None, c));
            }
        }
    }
    if let Some(dir) = workshop_dir() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let item = e.file_name().to_string_lossy().to_string();
            let root_info = e.path().join("mod.mod_info");
            let mut infos = Vec::new();
            if root_info.is_file() {
                infos.push(root_info);
            } else {
                for s in std::fs::read_dir(e.path()).into_iter().flatten().flatten() {
                    let p = s.path().join("mod.mod_info");
                    if p.is_file() {
                        infos.push(p);
                    }
                }
            }
            for info in infos {
                out.extend(mod_entry(&info, "workshop", Some(&item), c));
            }
        }
    }
    // 같은 id 가 로컬과 창작마당에 다 있으면 로컬을 남긴다(게임과 같은 우선순위인지는 추정).
    let mut seen = HashSet::new();
    out.retain(|m| seen.insert(m["id"].as_str().unwrap_or("").to_string()));
    out
}

fn ctx_now() -> (Option<Value>, Ctx) {
    let mj = mods_json_path().and_then(|p| read_json(&p));
    let c = Ctx {
        enabled: enabled_list(&mj).into_iter().collect(),
        accepted: mj.as_ref().map(|v| str_list(&v["accepted_code_mod_warnings"])).unwrap_or_default().into_iter().collect(),
        loaded: LOADED.get().cloned().unwrap_or_default().into_iter().collect(),
    };
    (mj, c)
}

/// tfm2_mod_order 가 쓰던 순서(처음 한 번 폴더 트리의 초기 순서로 쓴다).
fn legacy_order() -> Vec<String> {
    let Some(p) = game_dir().map(|g| g.join("mods").join("tfm2_mod_order").join("mod_order.txt")) else {
        return vec![];
    };
    std::fs::read_to_string(p)
        .map(|s| {
            s.trim_start_matches('\u{feff}')
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// 게임 언어 = `config/game/base.json` 의 `lang`(예 "ko"). 못 읽으면 "ko".
fn game_lang() -> String {
    game_dir()
        .and_then(|g| read_json(&g.join("config").join("game").join("base.json")))
        .and_then(|v| v["lang"].as_str().map(str::to_string))
        .unwrap_or_else(|| "ko".into())
}

pub fn scan_mods() -> Value {
    let (mj, c) = ctx_now();
    let mods = installed_mods(&c);
    let tree = user_dir().and_then(|d| read_json(&d.join(TREE_FILE)));
    let ver = GAME_VER.get().map(|v| format!("{}.{}.{}", v.0, v.1, v.2)).unwrap_or_default();
    json!({
        "kind": "list",
        "version": crate::VERSION,
        "game_version": ver,
        "lang": game_lang(),
        "mods": mods,
        "tree": tree.clone().unwrap_or(Value::Null),
        "legacy_order": if tree.is_none() { legacy_order() } else { vec![] },
        "mods_json_ok": mj.is_some(),
    })
}

/// 웹이 보낸 폴더 트리를 그대로 저장(내용 해석은 웹 쪽). 크기만 제한.
pub fn save_tree(m: &Value) -> Option<Value> {
    let r = (|| -> Result<(), String> {
        let tree = m.get("tree").ok_or("tree 없음")?;
        let text = serde_json::to_string(tree).map_err(|e| e.to_string())?;
        if text.len() > TREE_MAX {
            return Err("트리가 너무 큼".into());
        }
        write_atomic(&user_dir().ok_or("ModData 폴더를 만들지 못함")?.join(TREE_FILE), text.as_bytes())
    })();
    match r {
        Ok(()) => None,
        Err(e) => {
            log(&format!("[tree] 저장 실패: {e}"));
            Some(json!({"kind": "error", "code": "tree", "detail": e}))
        }
    }
}

/// 세션의 첫 쓰기 전에 mods.json 을 `_backup\` 에 떠 둔다(최근 10개 유지).
fn backup_once(path: &Path) {
    if BACKED_UP.swap(true, Ordering::Relaxed) {
        return;
    }
    let Some(dir) = user_dir().map(|d| d.join("_backup")) else { return };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::copy(path, dir.join(format!("mods.json.{}.bak", crate::stamp())));
    let mut olds: Vec<PathBuf> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("mods.json.")))
        .collect();
    olds.sort();
    while olds.len() > 10 {
        let _ = std::fs::remove_file(olds.remove(0));
    }
}

/// `{kind:"set_enabled", on:[id], off:[id]}` — 설치된 모드 id 만 받는다. 성공하면 새 목록을 돌려준다.
pub fn set_enabled(m: &Value) -> Value {
    let on = str_list(&m["on"]);
    let off = str_list(&m["off"]);
    let r = (|| -> Result<(), String> {
        let path = mods_json_path().ok_or("mods.json 경로를 못 찾음")?;
        let (_, c) = ctx_now();
        let installed = installed_mods(&c);
        let code: HashSet<String> = installed
            .iter()
            .filter(|x| x["code"].as_bool() == Some(true))
            .filter_map(|x| x["id"].as_str().map(str::to_string))
            .collect();
        let known: HashSet<String> = installed.iter().filter_map(|x| x["id"].as_str().map(str::to_string)).collect();
        if let Some(bad) = on.iter().chain(&off).find(|id| !known.contains(*id)) {
            return Err(format!("설치되지 않은 모드: {bad}"));
        }
        let raw = std::fs::read(&path).map_err(|e| format!("읽기 실패: {e}"))?;
        let body = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&raw);
        let mut v: Map<String, Value> = serde_json::from_slice(body).map_err(|e| format!("mods.json 파싱 실패: {e}"))?;
        backup_once(&path);
        let off_set: HashSet<&String> = off.iter().collect();
        let list = v.entry("enabled_mods").or_insert_with(|| Value::Array(vec![]));
        let arr = list.as_array_mut().ok_or("enabled_mods 가 배열이 아님")?;
        arr.retain(|x| x.as_str().map_or(true, |s| !off_set.contains(&s.to_string())));
        for id in &on {
            if !arr.iter().any(|x| x.as_str() == Some(id)) {
                arr.push(Value::String(id.clone()));
            }
        }
        let acc = v.entry("accepted_code_mod_warnings").or_insert_with(|| Value::Array(vec![]));
        let acc = acc.as_array_mut().ok_or("accepted_code_mod_warnings 가 배열이 아님")?;
        for id in on.iter().filter(|id| code.contains(*id)) {
            if !acc.iter().any(|x| x.as_str() == Some(id)) {
                acc.push(Value::String(id.clone()));
            }
        }
        let text = serde_json::to_string(&Value::Object(v)).map_err(|e| e.to_string())?;
        write_atomic(&path, text.as_bytes())
    })();
    match r {
        Ok(()) => {
            log(&format!("[mods.json] 켬 {:?} / 끔 {:?} — {}", on, off, mods_json_summary()));
            scan_mods()
        }
        Err(e) => {
            log(&format!("[mods.json] 쓰기 실패: {e}"));
            json!({"kind": "error", "code": "enable", "detail": e})
        }
    }
}

pub fn mods_json_summary() -> String {
    let Some(path) = mods_json_path() else { return "경로 없음".into() };
    let raw = std::fs::read(&path).unwrap_or_default();
    let v = read_json(&path);
    format!("size={} hash={:016x} enabled={}", raw.len(), fnv(&raw), enabled_list(&v).len())
}

fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100000001b3))
}

/// mods.json 이 바뀔 때마다(크기·수정시각) 한 줄 기록 — 게임이 언제 이 파일을 쓰는지 계속 지켜본다.
pub fn start_watcher() {
    let _ = std::thread::Builder::new().name("tfm2-modmgr-watch".into()).spawn(|| {
        let _ = std::panic::catch_unwind(|| {
            let Some(path) = mods_json_path() else {
                log("[watch] mods.json 경로를 못 찾음");
                return;
            };
            log(&format!("[watch] 시작 — {}", mods_json_summary()));
            let stamp = |p: &Path| std::fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok()));
            let mut last = stamp(&path);
            loop {
                std::thread::sleep(std::time::Duration::from_millis(1000));
                let now = stamp(&path);
                if now != last {
                    log(&format!("[watch] mods.json 바뀜 — {}", mods_json_summary()));
                    last = now;
                }
            }
        });
    });
}
