use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type Seed = u8;
pub const MAX_TEAMS: Seed = 16;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Seed(Seed),
    Winner(usize),
    Loser(usize),
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub round: u8,
    pub slots: [Slot; 2],
    pub best_of: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Bracket {
    pub seeds: Seed,
    pub matches: Vec<Fixture>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Format {
    Knockout {
        bracket: Bracket,
    },
    Groups {
        groups: Vec<Vec<Seed>>,
        cycles: u8,
        advance_per_group: Seed,
        best_of: u8,
        bracket: Bracket,
    },
    Swiss {
        teams: Seed,
        first_round: Vec<[Seed; 2]>,
        advance_wins: u8,
        eliminate_losses: u8,
        best_of: u8,
        decisive_best_of: u8,
        bracket: Bracket,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResultOfMatch {
    pub teams: [Seed; 2],
    pub games: [u8; 2],
}

impl ResultOfMatch {
    pub fn winner(self) -> Seed {
        self.teams[usize::from(self.games[1] > self.games[0])]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pair {
    pub teams: [Seed; 2],
    pub best_of: u8,
}

fn check_bo(best_of: u8) -> Result<(), String> {
    if matches!(best_of, 1 | 3 | 5 | 7) {
        Ok(())
    } else {
        Err(crate::lang::l("경기 길이는 1·3·5·7전제 중 하나여야 합니다.", "Match length must be best of 1, 3, 5 or 7.").into())
    }
}

fn check_seeds(seeds: impl IntoIterator<Item = Seed>, count: Seed) -> Result<(), String> {
    let values: Vec<_> = seeds.into_iter().collect();
    if !(2..=MAX_TEAMS).contains(&count)
        || values.len() != usize::from(count)
        || values.into_iter().collect::<BTreeSet<_>>() != (1..=count).collect()
    {
        Err(crate::tr!("1위부터 {count}위까지 각 순위를 한 번씩 배치하세요.", "Place each rank from 1 to {count} exactly once."))
    } else {
        Ok(())
    }
}

impl Bracket {
    pub fn title(&self) -> &'static str {
        let drops = self.matches.iter().flat_map(|fixture| &fixture.slots)
            .filter(|slot| matches!(slot, Slot::Loser(_))).count();
        if drops == 0 { crate::lang::l("싱글 엘리미네이션", "Single elimination") }
        else if drops == usize::from(self.seeds).saturating_sub(1) { crate::lang::l("더블 엘리미네이션", "Double elimination") }
        else { crate::lang::l("세미 더블 엘리미네이션", "Semi-double elimination") }
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut used = BTreeSet::new();
        let mut last_round = 0;
        if self.matches.is_empty() || self.matches.len() > 2 * usize::from(MAX_TEAMS) - 2 {
            return Err(crate::lang::l("대진표의 경기 수가 지원 범위를 벗어났습니다.", "The bracket has an unsupported number of matches.").into());
        }
        for (i, m) in self.matches.iter().enumerate() {
            check_bo(m.best_of)?;
            if m.round == 0 || m.round < last_round || m.round > last_round + 1 {
                return Err(crate::tr!("{}번 경기의 라운드 번호를 확인하세요.", "Check the round number of match {}.", i + 1));
            }
            last_round = m.round;
            for slot in m.slots {
                if !used.insert(slot) {
                    return Err(crate::tr!("{}번 경기에서 이미 배치된 시드를 사용했습니다.", "Match {} uses a seed that is already placed.", i + 1));
                }
                match slot {
                    Slot::Seed(_) => {}
                    Slot::Winner(from) | Slot::Loser(from)
                        if (1..=i).contains(&from) && self.matches[from - 1].round < m.round => {}
                    _ => return Err(crate::tr!("{}번 경기는 이전 라운드의 결과만 참조할 수 있습니다.", "Match {} can only use results from earlier rounds.", i + 1)),
                }
            }
        }
        check_seeds(
            used.iter().filter_map(|slot| match *slot {
                Slot::Seed(seed) => Some(seed),
                _ => None,
            }),
            self.seeds,
        )?;
        for i in 1..self.matches.len() {
            if !used.contains(&Slot::Winner(i)) {
                return Err(crate::tr!("{i}번 경기의 승자가 진출할 경기가 필요합니다.", "The winner of match {i} needs a match to advance to."));
            }
        }
        if self.matches.iter().rev().take_while(|m| m.round == last_round).count() != 1 {
            return Err(crate::lang::l("마지막 라운드에는 결승 한 경기만 배치하세요.", "The last round must contain only the final.").into());
        }
        Ok(())
    }

    pub fn rounds(&self) -> usize {
        usize::from(self.matches.last().map_or(0, |m| m.round))
    }
}

impl Format {
    pub fn bracket(&self) -> &Bracket {
        match self {
            Self::Knockout { bracket } | Self::Groups { bracket, .. } | Self::Swiss { bracket, .. } => bracket,
        }
    }

    pub fn bracket_mut(&mut self) -> &mut Bracket {
        match self {
            Self::Knockout { bracket } | Self::Groups { bracket, .. } | Self::Swiss { bracket, .. } => bracket,
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::Groups { .. } => crate::lang::l("조별 리그", "Group stage"),
            Self::Swiss { .. } => crate::lang::l("스위스", "Swiss"),
            Self::Knockout { bracket } => bracket.title(),
        }
    }

    pub fn swap_entrants(&mut self, first: Seed, second: Seed) {
        let swap = |seed: &mut Seed| {
            if *seed == first { *seed = second; }
            else if *seed == second { *seed = first; }
        };
        match self {
            Self::Knockout { bracket } => {
                for slot in bracket.matches.iter_mut().flat_map(|fixture| &mut fixture.slots) {
                    if let Slot::Seed(seed) = slot { swap(seed); }
                }
            }
            Self::Groups { groups, .. } => groups.iter_mut().flatten().for_each(swap),
            Self::Swiss { first_round, .. } => first_round.iter_mut().flatten().for_each(swap),
        }
    }

    pub fn entrants(&self) -> Seed {
        match self {
            Self::Knockout { bracket } => bracket.seeds,
            Self::Groups { groups, .. } => groups.iter().map(Vec::len).sum::<usize>() as Seed,
            Self::Swiss { teams, .. } => *teams,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.bracket().validate()?;
        match self {
            Self::Knockout { .. } => {}
            Self::Groups { groups, cycles, advance_per_group, best_of, bracket } => {
                check_bo(*best_of)?;
                let count: usize = groups.iter().map(Vec::len).sum();
                if !matches!(cycles, 1 | 2)
                    || !(1..=8).contains(&groups.len())
                    || count > usize::from(MAX_TEAMS)
                    || *advance_per_group == 0
                    || usize::from(*advance_per_group) * groups.len() != usize::from(bracket.seeds)
                    || groups.iter().any(|group| group.len() < 2 || group.len() < usize::from(*advance_per_group))
                {
                    return Err(crate::lang::l("조 편성, 맞대결 횟수와 조별 진출 팀 수를 확인하세요.", "Check the groups, round-robin count and teams advancing per group.").into());
                }
                check_seeds(groups.iter().flatten().copied(), count as Seed)?;
            }
            Self::Swiss {
                teams, first_round, advance_wins, eliminate_losses,
                best_of, decisive_best_of, bracket,
            } => {
                check_bo(*best_of)?;
                check_bo(*decisive_best_of)?;
                check_seeds(first_round.iter().flatten().copied(), *teams)?;
                if teams % 2 != 0 || !(1..=4).contains(advance_wins) || !(1..=4).contains(eliminate_losses)
                    || bracket.seeds > *teams
                {
                    return Err(crate::lang::l("스위스 참가 팀 수와 진출·탈락 기준을 확인하세요.", "Check the Swiss team count and the win / loss thresholds.").into());
                }
                // Even record buckets keep each elimination/qualification path deterministic.
                let counts = swiss_counts(*teams, *advance_wins, *eliminate_losses)
                    .ok_or(crate::lang::l("이 팀 수와 승패 기준에는 부전승 없이 스위스 대진을 편성할 수 없습니다.", "This team count and win / loss thresholds cannot be paired without byes."))?;
                if counts.1 != bracket.seeds {
                    return Err(crate::tr!("이 스위스 규칙에서는 {}팀이 진출합니다.", "{} teams advance with these Swiss rules.", counts.1));
                }
            }
        }
        Ok(())
    }

    pub fn lead_match_counts(&self) -> Vec<usize> {
        match self {
            Self::Knockout { .. } => vec![],
            Self::Groups { groups, cycles, best_of, .. } => {
                group_rounds(groups, *cycles, *best_of).iter().map(Vec::len).collect()
            }
            Self::Swiss { teams, advance_wins, eliminate_losses, .. } => {
                swiss_counts(*teams, *advance_wins, *eliminate_losses).unwrap().0
            }
        }
    }
}

pub fn grouped(teams: Seed, group_count: Seed, advance: Seed, cycles: u8, best_of: u8) -> Format {
    let mut groups = vec![vec![]; group_count as usize];
    for seed in 1..=teams {
        let index = (seed - 1) % group_count;
        let group = if (seed - 1) / group_count % 2 == 0 { index } else { group_count - 1 - index };
        groups[group as usize].push(seed);
    }
    Format::Groups { groups, cycles, advance_per_group: advance, best_of,
        bracket: seeded_bracket(group_count * advance, 5, false) }
}

pub fn swiss(teams: Seed, wins: u8, losses: u8) -> Option<Format> {
    let (_, qualifiers) = swiss_counts(teams, wins, losses)?;
    if !(2..=teams).contains(&qualifiers) { return None; }
    Some(Format::Swiss { teams, first_round: (1..=teams / 2).map(|seed| [seed, teams + 1 - seed]).collect(),
        advance_wins: wins, eliminate_losses: losses, best_of: 1, decisive_best_of: 3,
        bracket: seeded_bracket(qualifiers, 5, false) })
}

pub fn group_rounds(groups: &[Vec<Seed>], cycles: u8, best_of: u8) -> Vec<Vec<Pair>> {
    let rounds_per_cycle = groups.iter().map(|group| (group.len() + 1) / 2 * 2 - 1).max().unwrap_or(0);
    let mut rounds = vec![vec![]; rounds_per_cycle * usize::from(cycles)];
    for group in groups {
        let mut rotation = group.clone();
        if rotation.len() % 2 == 1 {
            rotation.push(0);
        }
        for step in 0..rotation.len() - 1 {
            for i in 0..rotation.len() / 2 {
                let mut teams = [rotation[i], rotation[rotation.len() - 1 - i]];
                if teams.contains(&0) {
                    continue;
                }
                if (step + i) % 2 == 1 {
                    teams.swap(0, 1);
                }
                rounds[step].push(Pair { teams, best_of });
                if cycles == 2 {
                    teams.swap(0, 1);
                    rounds[step + rounds_per_cycle].push(Pair { teams, best_of });
                }
            }
            rotation[1..].rotate_right(1);
        }
    }
    rounds
}

fn swiss_counts(teams: Seed, wins: u8, losses: u8) -> Option<(Vec<usize>, Seed)> {
    let mut counts = BTreeMap::from([((0, 0), teams)]);
    let mut qualified = 0;
    let mut rounds = vec![];
    while !counts.is_empty() {
        let mut round = 0;
        let mut next = BTreeMap::new();
        for ((w, l), count) in counts {
            if count % 2 == 1 {
                return None;
            }
            let half = count / 2;
            round += usize::from(half);
            if w + 1 == wins {
                qualified += half;
            } else {
                *next.entry((w + 1, l)).or_insert(0) += half;
            }
            if l + 1 < losses {
                *next.entry((w, l + 1)).or_insert(0) += half;
            }
        }
        rounds.push(round);
        counts = next;
    }
    Some((rounds, qualified))
}

#[derive(Clone, Copy, Debug, Default)]
struct Standing {
    wins: u8,
    losses: u8,
    diff: i16,
}

fn standings(results: &[ResultOfMatch]) -> [Standing; MAX_TEAMS as usize + 1] {
    let mut table = [Standing::default(); MAX_TEAMS as usize + 1];
    for result in results {
        for (i, seed) in result.teams.into_iter().enumerate() {
            let row = &mut table[usize::from(seed)];
            row.diff += i16::from(result.games[i]) - i16::from(result.games[1 - i]);
            if result.winner() == seed {
                row.wins += 1;
            } else {
                row.losses += 1;
            }
        }
    }
    table
}

pub fn group_qualifiers(
    groups: &[Vec<Seed>],
    advance: Seed,
    results: &[ResultOfMatch],
) -> Vec<Seed> {
    let overall = standings(results);
    let places: Vec<_> = groups
        .iter()
        .map(|group| {
            let mut group = group.clone();
            group.sort_by_key(|&seed| {
                let record = overall[usize::from(seed)];
                let head_to_head: Vec<_> = results
                    .iter()
                    .filter(|result| {
                        result.teams.contains(&seed)
                            && result.teams.iter().all(|&other| {
                                let opponent = overall[usize::from(other)];
                                opponent.wins == record.wins && opponent.diff == record.diff
                            })
                    })
                    .copied()
                    .collect();
                let tied = standings(&head_to_head)[usize::from(seed)];
                (std::cmp::Reverse((record.wins, record.diff, tied.wins, tied.diff)), seed)
            });
            group
        })
        .collect();
    (0..usize::from(advance))
        .flat_map(|i| places.iter().map(move |group| group[i]))
        .collect()
}

pub fn swiss_qualifiers(teams: Seed, wins: u8, results: &[ResultOfMatch]) -> Vec<Seed> {
    let table = standings(results);
    let mut qualified: Vec<_> = (1..=teams).filter(|&seed| table[usize::from(seed)].wins == wins).collect();
    qualified.sort_by_key(|&seed| {
        let row = table[usize::from(seed)];
        (row.losses, std::cmp::Reverse(row.diff), seed)
    });
    qualified
}

pub fn swiss_round(format: &Format, results: &[ResultOfMatch]) -> Vec<Pair> {
    let Format::Swiss { teams, first_round, advance_wins, eliminate_losses, best_of, decisive_best_of, .. } = format else {
        return vec![];
    };
    let series = |w, l| {
        if w + 1 == *advance_wins || l + 1 == *eliminate_losses {
            *decisive_best_of
        } else {
            *best_of
        }
    };
    if results.is_empty() {
        return first_round.iter().map(|&teams| Pair { teams, best_of: series(0, 0) }).collect();
    }
    let table = standings(results);
    let mut buckets: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut previous = [[0u8; MAX_TEAMS as usize + 1]; MAX_TEAMS as usize + 1];
    for result in results {
        let [a, b] = result.teams.map(usize::from);
        previous[a][b] += 1;
        previous[b][a] += 1;
    }
    for seed in 1..=*teams {
        let row = table[usize::from(seed)];
        if row.wins < *advance_wins && row.losses < *eliminate_losses {
            buckets.entry((std::cmp::Reverse(row.wins), row.losses)).or_default().push(seed);
        }
    }
    buckets
        .into_iter()
        .flat_map(|((std::cmp::Reverse(w), l), bucket)| {
            best_swiss_pairs(&bucket, &previous)
                .into_iter()
                .map(move |teams| Pair { teams, best_of: series(w, l) })
        })
        .collect()
}

fn best_swiss_pairs(
    seeds: &[Seed],
    previous: &[[u8; MAX_TEAMS as usize + 1]; MAX_TEAMS as usize + 1],
) -> Vec<[Seed; 2]> {
    fn solve(
        mask: usize,
        seeds: &[Seed],
        previous: &[[u8; MAX_TEAMS as usize + 1]; MAX_TEAMS as usize + 1],
        cache: &mut [Option<(u8, usize)>],
    ) -> u8 {
        if mask == 0 {
            return 0;
        }
        if let Some((cost, _)) = cache[mask] {
            return cost;
        }
        let first = mask.trailing_zeros() as usize;
        let remaining = mask ^ (1 << first);
        // Prefer high vs low seed when there is a tie in the repeat-opponent count.
        let mut best = (u8::MAX, 0);
        for second in (first + 1..seeds.len()).rev() {
            if remaining & (1 << second) == 0 {
                continue;
            }
            let repeats = previous[usize::from(seeds[first])][usize::from(seeds[second])];
            let cost = repeats + solve(remaining ^ (1 << second), seeds, previous, cache);
            if cost < best.0 {
                best = (cost, second);
            }
        }
        cache[mask] = Some(best);
        best.0
    }

    let mut mask = (1 << seeds.len()) - 1;
    let mut cache = vec![None; mask + 1];
    solve(mask, seeds, previous, &mut cache);
    let mut pairs = vec![];
    while let Some((_, second)) = cache[mask] {
        let first = mask.trailing_zeros() as usize;
        pairs.push([seeds[first], seeds[second]]);
        mask ^= (1 << first) | (1 << second);
    }
    pairs
}

fn seed_order(size: usize) -> Vec<Seed> {
    let mut order = vec![1, 2];
    while order.len() < size {
        let total = (2 * order.len() + 1) as Seed;
        order = order.into_iter().flat_map(|seed| [seed, total - seed]).collect();
    }
    order
}

struct BracketBuilder {
    matches: Vec<Fixture>,
    round: u8,
    best_of: u8,
}

impl BracketBuilder {
    fn wave(&mut self, pairs: Vec<[Option<Slot>; 2]>) -> Vec<[Option<Slot>; 2]> {
        let mut fixtures = false;
        let results = pairs
            .into_iter()
            .map(|[a, b]| match (a, b) {
                (Some(a), Some(b)) => {
                    fixtures = true;
                    self.matches.push(Fixture { round: self.round, slots: [a, b], best_of: self.best_of });
                    [Some(Slot::Winner(self.matches.len())), Some(Slot::Loser(self.matches.len()))]
                }
                _ => [a.or(b), None],
            })
            .collect();
        self.round += u8::from(fixtures);
        results
    }
}

pub fn seeded_bracket(seeds: Seed, best_of: u8, double: bool) -> Bracket {
    let size = usize::from(seeds).next_power_of_two();
    let mut builder = BracketBuilder { matches: vec![], round: 1, best_of };
    let mut upper: Vec<_> = seed_order(size).into_iter().map(|s| (s <= seeds).then_some(Slot::Seed(s))).collect();
    let mut lower = vec![];
    while upper.len() > 1 {
        let results = builder.wave(upper.chunks_exact(2).map(|p| [p[0], p[1]]).collect());
        upper = results.iter().map(|r| r[0]).collect();
        if !double {
            continue;
        }
        let drops: Vec<_> = results.into_iter().map(|r| r[1]).collect();
        if lower.is_empty() {
            lower = drops;
        } else {
            let pairs = lower.into_iter().zip(drops.iter().rev()).map(|(a, &b)| [a, b]).collect();
            lower = builder.wave(pairs).into_iter().map(|r| r[0]).collect();
        }
        if lower.len() > 1 {
            lower = builder.wave(lower.chunks_exact(2).map(|p| [p[0], p[1]]).collect())
                .into_iter().map(|r| r[0]).collect();
        }
    }
    if double && size >= 4 {
        builder.wave(vec![[upper[0], lower[0]]]);
    }
    Bracket { seeds, matches: builder.matches }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    Knockout6,
    LckCup,
    Lck2025,
    Msi,
    Swiss8,
    WorldsSwiss,
    Group8,
    WorldsGroups,
}

impl Preset {
    pub const ALL: [Self; 8] = [
        Self::Knockout6, Self::LckCup, Self::Lck2025, Self::Msi,
        Self::Swiss8, Self::WorldsSwiss, Self::Group8, Self::WorldsGroups,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Knockout6 => crate::lang::l("6팀 싱글 엘리미네이션", "6-team single elimination"),
            Self::LckCup => crate::lang::l("LCK 컵 6팀 세미 더블", "LCK Cup 6-team semi-double"),
            Self::Lck2025 => crate::lang::l("LCK 2025 6팀 더블", "LCK 2025 6-team double"),
            Self::Msi => crate::lang::l("MSI 8팀 더블", "MSI 8-team double"),
            Self::Swiss8 => crate::lang::l("8팀 스위스 · 2승 진출", "8-team Swiss · 2 wins advance"),
            Self::WorldsSwiss => crate::lang::l("월즈 16팀 스위스", "Worlds 16-team Swiss"),
            Self::Group8 => crate::lang::l("8팀 조별 리그", "8-team group stage"),
            Self::WorldsGroups => crate::lang::l("월즈 2022 16팀 조별 리그", "Worlds 2022 16-team groups"),
        }
    }

    pub fn format(self) -> Format {
        match self {
            Self::Knockout6 => Format::Knockout { bracket: seeded_bracket(6, 5, false) },
            Self::LckCup => {
                use Slot::{Loser as L, Seed as S, Winner as W};
                let rows = [
                    (1, S(3), S(6)), (1, S(4), S(5)),
                    (2, S(1), W(2)), (2, S(2), W(1)),
                    (3, W(3), W(4)), (3, L(3), L(4)),
                    (4, L(5), W(6)), (5, W(5), W(7)),
                ];
                Format::Knockout { bracket: Bracket {
                    seeds: 6,
                    matches: rows.into_iter().map(|(round, a, b)| Fixture {
                        round, slots: [a, b], best_of: 5,
                    }).collect(),
                } }
            }
            Self::Lck2025 => Format::Knockout { bracket: seeded_bracket(6, 5, true) },
            Self::Msi => Format::Knockout { bracket: seeded_bracket(8, 5, true) },
            Self::Swiss8 | Self::WorldsSwiss => {
                let (teams, threshold) = if matches!(self, Self::Swiss8) { (8, 2) } else { (16, 3) };
                Format::Swiss {
                    teams,
                    first_round: (1..=teams / 2).map(|seed| [seed, teams + 1 - seed]).collect(),
                    advance_wins: threshold,
                    eliminate_losses: threshold,
                    best_of: 1,
                    decisive_best_of: 3,
                    bracket: seeded_bracket(teams / 2, 5, false),
                }
            }
            Self::Group8 | Self::WorldsGroups => {
                let count: Seed = if matches!(self, Self::Group8) { 2 } else { 4 };
                let groups = (1..=count)
                    .map(|group| vec![group, 2 * count + 1 - group, 2 * count + group, 4 * count + 1 - group])
                    .collect();
                let mut bracket = seeded_bracket(2 * count, 5, false);
                if count == 4 {
                    for (fixture, [a, b]) in bracket.matches.iter_mut().zip([[1, 6], [3, 8], [2, 5], [4, 7]]) {
                        fixture.slots = [Slot::Seed(a), Slot::Seed(b)];
                    }
                }
                Format::Groups {
                    groups, cycles: 2, advance_per_group: 2, best_of: 1,
                    bracket,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brackets_account_for_byes_and_each_elimination() {
        for seeds in 2..=16 {
            let single = seeded_bracket(seeds, 3, false);
            single.validate().unwrap();
            assert_eq!(single.matches.len(), usize::from(seeds - 1));
            if seeds >= 3 {
                let double = seeded_bracket(seeds, 5, true);
                double.validate().unwrap();
                assert_eq!(double.matches.len(), usize::from(2 * seeds - 2), "{seeds}");
            }
        }
        for preset in Preset::ALL {
            preset.format().validate().unwrap();
        }
    }

    #[test]
    fn swiss_keeps_records_and_returns_expected_worlds_qualifiers() {
        let format = Preset::WorldsSwiss.format();
        let mut results = vec![];
        let mut faced = BTreeSet::new();
        for count in [8, 8, 8, 6, 3] {
            let pairs = swiss_round(&format, &results);
            assert_eq!(pairs.len(), count);
            let table = standings(&results);
            for pair in pairs {
                let [a, b] = pair.teams;
                let (ra, rb) = (table[usize::from(a)], table[usize::from(b)]);
                assert_eq!((ra.wins, ra.losses), (rb.wins, rb.losses));
                assert!(faced.insert((a.min(b), a.max(b))));
                assert_eq!(pair.best_of, if ra.wins == 2 || ra.losses == 2 { 3 } else { 1 });
                results.push(ResultOfMatch { teams: pair.teams, games: [pair.best_of / 2 + 1, 0] });
            }
        }
        let qualified = swiss_qualifiers(16, 3, &results);
        let table = standings(&results);
        assert_eq!(qualified.iter().map(|&s| table[usize::from(s)].losses).collect::<Vec<_>>(), [0, 0, 1, 1, 1, 2, 2, 2]);
        assert!(swiss_round(&format, &results).is_empty());
    }

    #[test]
    fn groups_play_each_opponent_twice_and_advance_by_place_then_group() {
        let Format::Groups { groups, cycles, advance_per_group, best_of, .. } = Preset::WorldsGroups.format() else {
            unreachable!();
        };
        let rounds = group_rounds(&groups, cycles, best_of);
        assert_eq!(rounds.iter().map(Vec::len).collect::<Vec<_>>(), [8; 6]);
        let mut seen = BTreeSet::new();
        let results: Vec<_> = rounds.into_iter().flatten().map(|p| {
            assert!(seen.insert(p.teams));
            ResultOfMatch { teams: p.teams, games: if p.teams[0] < p.teams[1] { [1, 0] } else { [0, 1] } }
        }).collect();
        assert_eq!(group_qualifiers(&groups, advance_per_group, &results), [1, 2, 3, 4, 8, 7, 6, 5]);
    }
}
