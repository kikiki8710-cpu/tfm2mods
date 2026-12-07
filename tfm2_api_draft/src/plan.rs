use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub draft: Vec<DraftRule>,
    pub tactics: Vec<TacticsRule>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DraftRule {
    pub phase: Phase,
    pub candidate: String,
    pub bonus: Bonus,
    pub when: Vec<Condition>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TacticsRule {
    pub when: Vec<Condition>,
    pub options: Tactics,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Ban,
    Pick,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bonus {
    Low,
    Medium,
    High,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub kind: ConditionKind,
    pub champion: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConditionKind {
    EarlyBan,
    AllyPicked,
    EnemyPicked,
    NamedBanned,
    Available,
    Unavailable,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tactics {
    pub focused: Option<String>,
    pub early_jungle: Option<String>,
    pub early_serpen: Option<String>,
    pub early_serpen_top: Option<String>,
    pub object_battle: Option<String>,
    pub minion_wave: Option<String>,
    pub game_finish: Option<String>,
}

const OPTIONS: [(&str, &[&str]); 7] = [
    ("focused", &["Top", "Bottom", "All"]),
    (
        "early_jungle",
        &["GrowthAndCover", "Ganking", "CounterJungle"],
    ),
    ("early_serpen", &["Must", "Flexible", "Giveup"]),
    ("early_serpen_top", &["Must", "Flexible", "Giveup"]),
    ("object_battle", &["Initiating", "Poking"]),
    ("minion_wave", &["WavePriority", "JoinPriority"]),
    ("game_finish", &["Stable", "Flexible", "Aggressive"]),
];

impl Tactics {
    pub fn changes(&self) -> [(&str, Option<&str>); 7] {
        [
            ("focused", self.focused.as_deref()),
            ("early_jungle", self.early_jungle.as_deref()),
            ("early_serpen", self.early_serpen.as_deref()),
            ("early_serpen_top", self.early_serpen_top.as_deref()),
            ("object_battle", self.object_battle.as_deref()),
            ("minion_wave", self.minion_wave.as_deref()),
            ("game_finish", self.game_finish.as_deref()),
        ]
    }

    pub fn apply_to(&self, strategy: &mut Value) -> bool {
        let Some(fields) = strategy.as_object_mut() else {
            return false;
        };
        let mut changed = false;
        for (key, value) in self.changes() {
            if let (Some(current), Some(value)) = (fields.get_mut(key), value) {
                if current.is_string() && current.as_str() != Some(value) {
                    *current = json!(value);
                    changed = true;
                }
            }
        }
        changed
    }
}

impl Plan {
    pub fn validate(&self, catalog: &BTreeSet<String>) -> bool {
        self.draft.len() <= 36
            && self.tactics.len() <= 10
            && self.draft.iter().all(|rule| valid_draft(rule, catalog))
            && self.tactics.iter().all(|rule| valid_tactics(rule, catalog))
    }

    pub fn retain_supported(&mut self, catalog: &BTreeSet<String>) {
        self.draft.retain(|rule| valid_draft(rule, catalog));
        self.tactics.retain(|rule| valid_tactics(rule, catalog));
        self.draft.truncate(36);
        self.tactics.truncate(10);
    }

    pub fn draft_bonus(&self, phase: Phase, candidate: &str, board: &Board<'_>) -> f32 {
        self.draft
            .iter()
            .filter(|rule| {
                rule.phase == phase && rule.candidate == candidate && board.matches(&rule.when)
            })
            .map(|rule| match rule.bonus {
                Bonus::Low => 0.005,
                Bonus::Medium => 0.012,
                Bonus::High => 0.020,
            })
            .fold(0.0, f32::max)
    }

    pub fn tactics(&self, board: &Board<'_>) -> Option<&Tactics> {
        self.tactics
            .iter()
            .find(|rule| board.matches(&rule.when))
            .map(|rule| &rule.options)
    }
}

fn valid_draft(rule: &DraftRule, catalog: &BTreeSet<String>) -> bool {
    catalog.contains(&rule.candidate) && valid_conditions(&rule.when, catalog, Some(rule.phase))
}

fn valid_tactics(rule: &TacticsRule, catalog: &BTreeSet<String>) -> bool {
    valid_conditions(&rule.when, catalog, None)
        && rule
            .options
            .changes()
            .iter()
            .zip(OPTIONS)
            .all(|((_, value), (_, allowed))| value.is_none_or(|value| allowed.contains(&value)))
}

fn valid_conditions(
    conditions: &[Condition],
    catalog: &BTreeSet<String>,
    phase: Option<Phase>,
) -> bool {
    conditions.len() <= 5
        && conditions.iter().all(|condition| match condition.kind {
            ConditionKind::EarlyBan => phase == Some(Phase::Ban) && condition.champion.is_none(),
            ConditionKind::NamedBanned | ConditionKind::Available | ConditionKind::Unavailable
                if phase.is_none() =>
            {
                false
            }
            _ => condition
                .champion
                .as_ref()
                .is_some_and(|name| catalog.contains(name)),
        })
}

pub struct Board<'a> {
    pub ally: &'a [String],
    pub enemy: &'a [String],
    pub bans: &'a [String],
    pub available: Option<&'a [String]>,
    pub early_ban: bool,
}

impl Board<'_> {
    fn matches(&self, conditions: &[Condition]) -> bool {
        conditions.iter().all(|condition| {
            let champion = condition.champion.as_deref().unwrap_or("");
            let contains = |names: &[String]| names.iter().any(|name| name == champion);
            match condition.kind {
                ConditionKind::EarlyBan => self.early_ban,
                ConditionKind::AllyPicked => contains(self.ally),
                ConditionKind::EnemyPicked => contains(self.enemy),
                ConditionKind::NamedBanned => contains(self.bans),
                ConditionKind::Available => self.available.is_some_and(contains),
                ConditionKind::Unavailable => {
                    contains(self.ally)
                        || contains(self.enemy)
                        || contains(self.bans)
                        || self.available.is_some_and(|pool| !contains(pool))
                }
            }
        })
    }
}

pub fn schema(catalog: &BTreeSet<String>) -> Value {
    let named_condition = |kinds: &[&str]| {
        json!({
            "type": "object", "additionalProperties": false, "required": ["kind", "champion"],
            "properties": {
                "kind": {"type": "string", "enum": kinds},
                "champion": {"$ref":"#/$defs/champion"}
            }
        })
    };
    let tactics_condition = named_condition(&["ally_picked", "enemy_picked"]);
    let draft_condition = json!({"anyOf":[
        named_condition(&["ally_picked", "enemy_picked", "named_banned", "available", "unavailable"]),
        {"type":"object","additionalProperties":false,"required":["kind","champion"],"properties":{
            "kind":{"type":"string","enum":["early_ban"]},
            "champion":{"type":"null"}
        }}
    ]});
    let mut properties = serde_json::Map::new();
    for (key, allowed) in OPTIONS {
        properties.insert(
            key.into(),
            json!({"anyOf": [{"type":"string", "enum":allowed}, {"type":"null"}]}),
        );
    }
    let tactics_keys: Vec<_> = properties.keys().cloned().collect();
    json!({
        "type": "object", "additionalProperties": false, "required": ["draft", "tactics"],
        "$defs":{"champion":{"type":"string","enum":catalog}},
        "properties": {
            "draft": {"type": "array", "items": {"type": "object", "additionalProperties":false,
                "required":["phase","candidate","bonus","when"], "properties":{
                    "phase":{"type":"string","enum":["ban","pick"]},
                    "candidate":{"$ref":"#/$defs/champion"},
                    "bonus":{"type":"string","enum":["low","medium","high"]},
                    "when":{"type":"array","items":draft_condition}
                }
            }},
            "tactics": {"type":"array", "items":{"type":"object","additionalProperties":false,
                "required":["when","options"], "properties":{
                    "when":{"type":"array","items":tactics_condition},
                    "options":{"type":"object","additionalProperties":false,
                        "required":tactics_keys,"properties":properties}
                }
            }}
        }
    })
}
