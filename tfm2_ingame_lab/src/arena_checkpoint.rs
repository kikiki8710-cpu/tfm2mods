use crate::arena::{Action, Aim, Cast, Scenario, Unit, WORLD_SIZE};
use std::fmt::Write as _;
use std::path::PathBuf;

fn path() -> Option<PathBuf> {
    Some(crate::module_dir()?.join("config").join("arena_resume.tsv"))
}

pub(crate) fn load() -> Option<(Scenario, Action, usize)> {
    let text = std::fs::read_to_string(path()?).ok()?;
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let mut meta = lines.next()?.split('\t');
    let end_tick = meta.next()?.parse::<usize>().ok()?.clamp(1, 100_000);
    let minions = meta.next()? == "1";
    let action = *Action::ALL.get(meta.next()?.parse::<usize>().ok()?)?;
    let dummy = meta.next()?.parse::<usize>().ok()?;
    let mut scenario = Scenario { units: Vec::new(), casts: Vec::new(), end_tick, minions,
        relocations: Vec::new(), free_after: None };
    for line in lines {
        let data: Vec<_> = line.split('\t').collect();
        let n = |index: usize| data.get(index)?.parse::<usize>().ok();
        match data.as_slice() {
            ["unit", name, ..] if scenario.units.len() < 10 && !name.is_empty() => {
                let team = n(2)?;
                let pos = (n(3)? as u64, n(4)? as u64);
                if team > 1 || pos.0 > WORLD_SIZE || pos.1 > WORLD_SIZE { return None; }
                scenario.units.push(Unit { name: name.to_string(), team, pos, level: n(5)?.min(18), hp: n(6)? });
            }
            ["cast", ..] if scenario.casts.len() < 128 => {
                scenario.casts.push(Cast { tick: n(1)?, action: *Action::ALL.get(n(2)?)?,
                    target: n(3)?, aim: *Aim::ALL.get(n(4)?)? });
            }
            _ => return None,
        }
    }
    if scenario.units.first()?.team != 0 || scenario.units.iter().filter(|unit| unit.team == 0).count() > 5
        || scenario.units.iter().filter(|unit| unit.team == 1).count() > 5
        || scenario.casts.iter().any(|cast| cast.target >= scenario.units.len() || cast.tick >= end_tick)
    { return None; }
    let dummy = dummy.min(scenario.units.len() - 1);
    Some((scenario, action, dummy))
}

pub(crate) fn save(scenario: &Scenario, action: Action, dummy: usize) {
    let Some(path) = path() else { return };
    let mut text = format!("{}\t{}\t{}\t{}\n", scenario.end_tick, u8::from(scenario.minions), action as u8, dummy);
    for unit in &scenario.units {
        let _ = writeln!(text, "unit\t{}\t{}\t{}\t{}\t{}\t{}", unit.name, unit.team, unit.pos.0,
            unit.pos.1, unit.level, unit.hp);
    }
    for cast in &scenario.casts {
        let _ = writeln!(text, "cast\t{}\t{}\t{}\t{}", cast.tick, cast.action as u8, cast.target, cast.aim as u8);
    }
    if let Err(error) = std::fs::write(path, text) { crate::log(format_args!("arena checkpoint error: {error}")); }
}
