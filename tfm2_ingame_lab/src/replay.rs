use crate::mem;

const REPLAY_SIZE: usize = 0x328;
const ATHLETE_STRIDE: usize = 0x270;
const SEED_OFFSET: usize = 0x310;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Athlete {
    pub champion: String,
    pub id: u64,
    pub position: u32,
    stats_present: bool,
}

pub(crate) struct Replay {
    pub id: u64,
    pub seed: u64,
    pub tick: u64,
    pub brief: u8,
    pub version: String,
    pub blue_team: u64,
    pub red_team: u64,
    pub blue: Vec<Athlete>,
    pub red: Vec<Athlete>,
    roster_ptrs: [u64; 2],
}

impl Replay {
    pub fn is_playable(&self) -> bool {
        self.brief == 0
            && !self.blue.is_empty()
            && !self.red.is_empty()
            && self.blue.iter().chain(&self.red).all(|athlete| athlete.stats_present)
    }

    pub fn same_input(&self, other: &Self) -> bool {
        self.id == other.id
            && self.seed == other.seed
            && self.tick == other.tick
            && self.brief == other.brief
            && self.version == other.version
            && self.blue_team == other.blue_team
            && self.red_team == other.red_team
            && self.blue == other.blue
            && self.red == other.red
    }

    pub fn owns_separate_rosters(&self, other: &Self) -> bool {
        (self.blue.is_empty() || self.roster_ptrs[0] != other.roster_ptrs[0])
            && (self.red.is_empty() || self.roster_ptrs[1] != other.roster_ptrs[1])
    }
}

fn word(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

fn read_string(owner: &[u8], offset: usize) -> Option<String> {
    let ptr = word(owner, offset) as usize;
    let len = word(owner, offset + 8) as usize;
    if len > 128 {
        return None;
    }
    let mut bytes = vec![0; len];
    if len != 0 && !mem::read(ptr, &mut bytes) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn read_roster(ptr: u64, len: u64) -> Option<Vec<Athlete>> {
    if len > 16 {
        return None;
    }
    let mut athletes = Vec::with_capacity(len as usize);
    for index in 0..len as usize {
        let mut bytes = [0; ATHLETE_STRIDE];
        if !mem::read((ptr as usize).wrapping_add(index * ATHLETE_STRIDE), &mut bytes) {
            return None;
        }
        athletes.push(Athlete {
            champion: read_string(&bytes, 0x08)?,
            id: word(&bytes, 0x238),
            position: u32::from_le_bytes(bytes[0x268..0x26c].try_into().unwrap()),
            stats_present: word(&bytes, 0x60) != u64::MAX,
        });
    }
    Some(athletes)
}

pub(crate) fn read(ptr: usize) -> Option<Replay> {
    let mut bytes = [0; REPLAY_SIZE];
    if !mem::read(ptr, &mut bytes) {
        return None;
    }
    let blue = word(&bytes, 0x38);
    let red = word(&bytes, 0x50);
    Some(Replay {
        id: word(&bytes, 0x2f8),
        seed: word(&bytes, SEED_OFFSET),
        tick: word(&bytes, 0x318),
        brief: bytes[0x321],
        version: read_string(&bytes, 0x68)?,
        blue_team: word(&bytes, 0x300),
        red_team: word(&bytes, 0x308),
        blue: read_roster(blue, word(&bytes, 0x40))?,
        red: read_roster(red, word(&bytes, 0x58))?,
        roster_ptrs: [blue, red],
    })
}

pub(crate) fn write_seed(replay: usize, seed: u64) -> bool {
    let address = replay.wrapping_add(SEED_OFFSET);
    let bytes = seed.to_le_bytes();
    let mut actual = [0; 8];
    mem::write(address, &bytes) && mem::read(address, &mut actual) && actual == bytes
}
