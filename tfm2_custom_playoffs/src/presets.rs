//! v0.2.12(12-08) 프리셋 관리 — 기본 프리셋 + 내가 이름 붙여 저장한 프리셋 목록.
//! 모드 폴더 `presets.json`(BOM 없는 UTF-8 · 모든 세이브 공용)에 쓴다. 기본 프리셋을 「제거」하면 `hidden` 에 들어가고
//! 「기본 프리셋 되살리기」로 돌아온다. 내 프리셋 제거는 파일에서 지운다.

use crate::format::{Format, Preset};
use crate::tournament::PlayIn;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FILE: &str = "presets.json";
pub const MAX_NAME: usize = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Custom {
    pub name: String,
    pub format: Format,
    /// 국제대회 편집 중에 저장했고 플레이인이 있었으면 그 플레이인(국내 리그에 불러오면 무시)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_in: Option<PlayIn>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub hidden: Vec<Preset>,
    #[serde(default)]
    pub custom: Vec<Custom>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Builtin(Preset),
    Custom(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub format: Format,
    pub play_in: Option<PlayIn>,
}

impl Library {
    /// 목록 순서 = 남아 있는 기본 프리셋 → 내 프리셋(추가한 순)
    pub fn items(&self) -> Vec<Item> {
        let builtin = Preset::ALL
            .into_iter()
            .filter(|preset| !self.hidden.contains(preset))
            .map(|preset| Item {
                kind: Kind::Builtin(preset),
                name: preset.label().into(),
                format: preset.format(),
                play_in: None,
            });
        let custom = self.custom.iter().enumerate().map(|(index, custom)| Item {
            kind: Kind::Custom(index),
            name: custom.name.clone(),
            format: custom.format.clone(),
            play_in: custom.play_in.clone(),
        });
        builtin.chain(custom).collect()
    }

    pub fn has_custom(&self, name: &str) -> bool {
        self.custom.iter().any(|custom| custom.name == name)
    }

    /// 같은 이름의 내 프리셋이 있으면 덮어쓴다(확인은 화면에서 받는다).
    pub fn add(&mut self, name: String, format: Format, play_in: Option<PlayIn>) {
        let custom = Custom { name, format, play_in };
        match self.custom.iter_mut().find(|old| old.name == custom.name) {
            Some(old) => *old = custom,
            None => self.custom.push(custom),
        }
    }

    pub fn remove(&mut self, kind: Kind) {
        match kind {
            Kind::Builtin(preset) => {
                if !self.hidden.contains(&preset) {
                    self.hidden.push(preset);
                }
            }
            Kind::Custom(index) => {
                if index < self.custom.len() {
                    self.custom.remove(index);
                }
            }
        }
    }

    pub fn restore_builtin(&mut self) -> usize {
        std::mem::take(&mut self.hidden).len()
    }

    /// 비우면 「내 프리셋 N」, 길면 자르고 앞뒤 공백·줄바꿈·따옴표는 뺀다.
    pub fn name_for(&self, typed: &str) -> String {
        let clean: String = typed
            .chars()
            .filter(|c| !c.is_control() && *c != '"' && *c != '\\')
            .collect();
        let clean: String = clean.trim().chars().take(MAX_NAME).collect();
        let clean = clean.trim().to_string();
        if !clean.is_empty() {
            return clean;
        }
        (1..)
            .map(|n| crate::tr!("내 프리셋 {n}", "My preset {n}"))
            .find(|name| !self.has_custom(name))
            .unwrap()
    }

    /// 읽기 — 파일이 없으면 빈 목록, 형식이 안 맞는 내 프리셋은 버린다. 파일 자체가 깨졌으면 Err(그때는 쓰지 않는다).
    pub fn parse(data: &str) -> Result<Self, String> {
        let mut library: Library = serde_json::from_str(data.trim_start_matches('\u{feff}'))
            .map_err(|error| crate::tr!("{FILE}을 읽지 못했습니다. {error}", "Could not read {FILE}. {error}"))?;
        library.custom.retain(|custom| {
            custom.format.validate().is_ok()
                && custom
                    .play_in
                    .as_ref()
                    .is_none_or(|stage| stage.validate(custom.format.entrants()).is_ok())
        });
        Ok(library)
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(dir.join(FILE)) {
            Ok(data) => Self::parse(&data),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(crate::tr!("{FILE}을 읽지 못했습니다. {error}", "Could not read {FILE}. {error}")),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| crate::tr!("프리셋을 JSON으로 바꾸지 못했습니다. {error}", "Could not write the presets as JSON. {error}"))?;
        std::fs::write(dir.join(FILE), json + "\n")
            .map_err(|error| crate::tr!("{FILE}을 쓰지 못했습니다. {error}", "Could not write {FILE}. {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format;

    #[test]
    fn builtins_can_be_hidden_and_restored() {
        let mut library = Library::default();
        assert_eq!(library.items().len(), Preset::ALL.len());
        library.remove(Kind::Builtin(Preset::Msi));
        assert!(library.items().iter().all(|item| item.kind != Kind::Builtin(Preset::Msi)));
        assert_eq!(library.restore_builtin(), 1);
        assert_eq!(library.items().len(), Preset::ALL.len());
    }

    #[test]
    fn custom_presets_round_trip_through_json_and_overwrite_by_name() {
        crate::lang::set_ko(true);
        let mut library = Library::default();
        let bo7 = {
            let mut format = Preset::Knockout6.format();
            format.bracket_mut().matches.last_mut().unwrap().best_of = 7;
            format
        };
        library.add(library.name_for("  결승 7전  "), bo7.clone(), None);
        library.add(library.name_for(""), format::grouped(8, 2, 2, 1, 3), None);
        assert_eq!(library.custom[0].name, "결승 7전");
        assert_eq!(library.custom[1].name, "내 프리셋 1");
        library.add("결승 7전".into(), Preset::Lck2025.format(), None);
        assert_eq!(library.custom.len(), 2);
        assert_eq!(library.custom[0].format, Preset::Lck2025.format());
        library.remove(Kind::Builtin(Preset::LckCup));
        let json = serde_json::to_string_pretty(&library).unwrap();
        let back = Library::parse(&json).unwrap();
        assert_eq!(back, library);
        let items = back.items();
        assert_eq!(items.len(), Preset::ALL.len() - 1 + 2);
        assert_eq!(items.last().unwrap().kind, Kind::Custom(1));
        library.remove(Kind::Custom(0));
        assert_eq!(library.custom.len(), 1);
        assert_eq!(library.custom[0].name, "내 프리셋 1");
        assert_eq!(library.name_for(""), "내 프리셋 2");
    }

    #[test]
    fn broken_custom_entries_are_dropped_but_a_broken_file_is_an_error() {
        let mut format = Preset::Knockout6.format();
        format.bracket_mut().matches.clear();
        let library = Library {
            hidden: vec![],
            custom: vec![Custom { name: "bad".into(), format, play_in: None }],
        };
        let json = serde_json::to_string(&library).unwrap();
        assert!(Library::parse(&json).unwrap().custom.is_empty());
        assert!(Library::parse("{ not json").is_err());
        assert_eq!(Library::parse("{}").unwrap(), Library::default());
    }

    #[test]
    fn names_are_trimmed_and_capped() {
        let library = Library::default();
        let long = "가".repeat(40);
        assert_eq!(library.name_for(&long).chars().count(), MAX_NAME);
        assert_eq!(library.name_for("a\"b\\c\n"), "abc");
    }
}
