//! Non-ultimate combat effects from the League of Legend Champion Package.
use mod_api_stable::*;

use crate::{buffs, POWER};

pub(crate) const ABDUCT: &str = "sylas_allow_abduct";
const KINGSLAYER: &str = "sylas_kingslayer_cd";
const CHAIN_SLOW: &str = "sylas_skill_slow";
const KINGSLAYER_TICKS: usize = 360;
const CHAIN_SLOW_TICKS: usize = 60;
const ABDUCT_COOLDOWN: usize = 540;

pub(crate) fn register(module: &mut StableMod) {
    for (name, effect) in [
        ("sylas:basic_attack", KitEffect::BasicAttack),
        ("sylas:kingslayer", KitEffect::Kingslayer),
        ("sylas:petricite_burst", KitEffect::PetriciteBurst),
        ("sylas:chain_lash", KitEffect::ChainLash),
        ("sylas:abduct_hit", KitEffect::AbductHit),
        ("sylas:allow_abduct", KitEffect::AllowAbduct),
    ] {
        module.add_native_effect(name, effect);
    }
}

enum KitEffect {
    BasicAttack,
    Kingslayer,
    PetriciteBurst,
    ChainLash,
    AbductHit,
    AllowAbduct,
}

impl StableEffectType for KitEffect {
    fn apply(&self, sim: &mut StableSim<'_>, _seed: u64, caster: usize, input: InputTargetV1) {
        let target = if input.kind == InputTargetKindV1::Target.code()
            && sim.get_entity(input.target_id).is_some()
        {
            input.target_id
        } else {
            caster
        };
        let Some(entity) = sim.get_entity(caster) else {
            return;
        };
        let mut stat = entity.stat();
        let level = entity.level().saturating_sub(1);
        let caster_buffs = buffs(sim, caster);
        // Delayed chain hits can arrive after Motion has restored the borrowed stats.
        if let Some(power) = caster_buffs.iter().find(|buff| buff.name() == POWER) {
            stat.attack = stat.attack.saturating_add_signed(-(power.attack as isize));
            stat.magic_power = stat
                .magic_power
                .saturating_add_signed(-(power.magic_power as isize));
        }
        let aggregation = SpawnAggregation::for_caster(sim, caster, &caster_buffs);
        let multiplier = aggregation.multiplier_for(sim, target);
        let hit = |sim: &mut StableSim<'_>, amount, kind, attack_type| {
            deal_hit(
                sim,
                caster,
                target,
                scale_hit(amount, multiplier),
                kind,
                attack_type,
            );
        };
        match self {
            Self::BasicAttack => {
                hit(sim, stat.attack, DamageTypeV1::Ad, AttackTypeV1::BaseAttack);
                start_kingslayer_cooldown(sim, caster);
            }
            Self::Kingslayer => {
                hit(
                    sim,
                    kingslayer_damage(&stat, level),
                    DamageTypeV1::Ap,
                    AttackTypeV1::BaseAttack,
                );
                let (hp, max_hp) = sim.get_entity(caster).map_or((0, 0), |entity| entity.hp());
                let missing_bonus = 1.0 + (1.0 - hp as f32 / max_hp.max(1) as f32) * 0.60;
                let heal = (kingslayer_heal(&stat, level) as f32 * missing_bonus) as usize;
                sim.heal(
                    caster,
                    caster,
                    scale_hit(heal, aggregation.multiplier_for(sim, target)),
                );
                start_kingslayer_cooldown(sim, caster);
            }
            Self::PetriciteBurst => petricite_burst(sim, caster, target, &stat, &aggregation),
            Self::ChainLash => {
                hit(
                    sim,
                    chain_lash_damage(&stat, level),
                    DamageTypeV1::Ad,
                    AttackTypeV1::Skill,
                );
                let mut slow = BuffV1::timed(CHAIN_SLOW, CHAIN_SLOW_TICKS);
                slow.move_speed_mult = -(15 + ((level as f32 / 11.0) * 20.0) as i32);
                replace_buff(sim, target, &slow);
            }
            Self::AbductHit => hit(
                sim,
                abduct_damage(&stat, level),
                DamageTypeV1::Ap,
                AttackTypeV1::Skill,
            ),
            Self::AllowAbduct => {
                replace_buff(sim, caster, &BuffV1::named(ABDUCT));
                sim.entity_reduce_cooldown(caster, SkillSlotV1::Skill2, ABDUCT_COOLDOWN);
            }
        }
    }

    fn expected_damage(&self, stat: &StatV1) -> (usize, usize) {
        match self {
            Self::BasicAttack => (stat.attack.max(1), 1),
            Self::Kingslayer => (1, kingslayer_damage(stat, 1)),
            Self::ChainLash => (chain_lash_damage(stat, 1), 1),
            Self::AbductHit => (1, abduct_damage(stat, 1)),
            _ => (0, 0),
        }
    }

    fn expected_heal(&self, stat: &StatV1) -> usize {
        match self {
            Self::Kingslayer => kingslayer_heal(stat, 1),
            _ => 0,
        }
    }

    fn expected_buff(&self, _stat: &StatV1) -> Option<BuffV1> {
        match self {
            Self::BasicAttack | Self::Kingslayer => {
                Some(BuffV1::timed(KINGSLAYER, KINGSLAYER_TICKS))
            }
            Self::ChainLash => Some(BuffV1::timed(CHAIN_SLOW, CHAIN_SLOW_TICKS)),
            Self::AllowAbduct => Some(BuffV1::named(ABDUCT)),
            _ => None,
        }
    }

    fn on_caster(&self) -> bool {
        true
    }
}

fn level_scaling(base: usize, growth: f32, level: usize) -> usize {
    base + ((level as f32 / 11.0) * growth) as usize
}
fn scale_hit(amount: usize, ratio: f32) -> usize {
    (amount as f32 * ratio) as usize
}
fn kingslayer_damage(stat: &StatV1, level: usize) -> usize {
    level_scaling(105, 140.0, level) + scale_hit(stat.magic_power, 0.60)
}
fn kingslayer_heal(stat: &StatV1, level: usize) -> usize {
    level_scaling(20, 80.0, level) + scale_hit(stat.magic_power, 0.30) + scale_hit(stat.hp, 0.05)
}
fn chain_lash_damage(stat: &StatV1, level: usize) -> usize {
    level_scaling(80, 240.0, level) + scale_hit(stat.magic_power, 0.90)
}
fn abduct_damage(stat: &StatV1, level: usize) -> usize {
    level_scaling(80, 200.0, level) + scale_hit(stat.magic_power, 0.80)
}

fn deal_hit(
    sim: &mut StableSim<'_>,
    caster: usize,
    target: usize,
    amount: usize,
    kind: DamageTypeV1,
    attack_type: AttackTypeV1,
) {
    if amount != 0 {
        sim.deal_damage_typed(caster, target, amount, kind, attack_type);
    }
}

fn replace_buff(sim: &mut StableSim<'_>, entity: usize, buff: &BuffV1) {
    sim.entity_remove_buff(entity, buff.name());
    sim.add_buff(entity, buff);
}

fn start_kingslayer_cooldown(sim: &mut StableSim<'_>, caster: usize) {
    if !buffs(sim, caster)
        .iter()
        .any(|buff| buff.name() == KINGSLAYER)
    {
        sim.add_buff(caster, &BuffV1::timed(KINGSLAYER, KINGSLAYER_TICKS));
    }
}

fn petricite_burst(
    sim: &mut StableSim<'_>,
    caster: usize,
    target: usize,
    stat: &StatV1,
    aggregation: &SpawnAggregation,
) {
    let Some(source) = sim.get_entity(caster) else {
        return;
    };
    let team = source.team();
    let center = sim
        .get_entity(target)
        .map_or(source.pos(), |unit| unit.pos());
    let mut nearby = (0..sim.entity_count())
        .filter_map(|i| sim.entity_at(i))
        .filter(|unit| {
            unit.id() != caster
                && unit.team() != team
                && unit.is_alive()
                && unit.is_targetable()
                && !unit.is_tower()
        })
        .filter_map(|unit| {
            let (x, y) = unit.pos();
            let dx = x.abs_diff(center.0);
            let dy = y.abs_diff(center.1);
            if dx > 30_000 || dy > 30_000 {
                return None;
            }
            let distance = dx * dx + dy * dy;
            (distance <= 30_000 * 30_000).then_some((distance, unit.id()))
        })
        .collect::<Vec<_>>();
    nearby.sort_unstable();
    let targets: Vec<_> = nearby
        .into_iter()
        .map(|(_, id)| id)
        .filter(|&id| aggregation.accept_target(sim, id))
        .collect();

    let damage = scale_hit(stat.attack, 1.30) + scale_hit(stat.magic_power, 0.30);
    for id in targets.iter().copied() {
        let amount = scale_hit(damage, aggregation.multiplier_for(sim, id));
        deal_hit(
            sim,
            caster,
            id,
            amount,
            DamageTypeV1::Ad,
            AttackTypeV1::BaseAttack,
        );
    }
    if !targets.is_empty() {
        let damage = scale_hit(stat.attack, 0.40) + scale_hit(stat.magic_power, 0.20);
        let amount = scale_hit(damage, aggregation.multiplier_for(sim, target));
        deal_hit(
            sim,
            caster,
            target,
            amount,
            DamageTypeV1::Ad,
            AttackTypeV1::Skill,
        );
    }
}

/// The pack uses these buffs to coordinate hits when an effect runs through summons.
struct SpawnAggregation(Option<(String, bool, f32)>);

impl SpawnAggregation {
    fn for_caster(sim: &StableSim<'_>, caster: usize, live_buffs: &[BuffV1]) -> Self {
        let config = Self::config(caster, live_buffs).or_else(|| {
            let owner = live_buffs
                .iter()
                .find_map(|buff| buff.name().strip_prefix("__forge_owner_")?.parse().ok())?;
            Self::config(owner, &buffs(sim, owner))
        });
        Self(config)
    }

    fn config(owner: usize, live_buffs: &[BuffV1]) -> Option<(String, bool, f32)> {
        let prefix = format!("__fa_cfg_{owner:x}_");
        live_buffs.iter().find_map(|buff| {
            let (allow, bits) = buff.name().strip_prefix(&prefix)?.split_once('_')?;
            let multiplier = f32::from_bits(u32::from_str_radix(bits, 16).ok()?).max(0.0);
            Some((format!("__fa_hit_{owner:x}"), allow == "1", multiplier))
        })
    }

    fn accept_target(&self, sim: &mut StableSim<'_>, target: usize) -> bool {
        let Some((marker, allow_duplicates, _)) = &self.0 else {
            return true;
        };
        let first = !buffs(sim, target).iter().any(|buff| buff.name() == marker);
        sim.entity_stack_buff(target, &BuffV1::named(marker), 0, false);
        first || *allow_duplicates
    }

    fn multiplier_for(&self, sim: &StableSim<'_>, target: usize) -> f32 {
        let Some((marker, _, multiplier)) = &self.0 else {
            return 1.0;
        };
        let repeated = buffs(sim, target)
            .iter()
            .filter(|buff| buff.name() == marker)
            .nth(1)
            .is_some();
        if repeated {
            *multiplier
        } else {
            1.0
        }
    }
}
