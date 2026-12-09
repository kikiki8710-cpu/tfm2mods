//! 주문 목록(id·이름(한국어/영어 — lang.rs)·아이콘). 선택은 picks.rs.

/// (id, 한국어 이름, 영어 이름) — 순서 = 풀다운 순서. id 는 계산기 설정(spells_config.jsonc)·아이콘 파일 이름과 같다.
pub const ALL: [(&str, &str, &str); 8] = [
    ("flash", "점멸", "Flash"), ("ghost", "유체화", "Ghost"), ("heal", "회복", "Heal"), ("barrier", "방어막", "Barrier"),
    ("ignite", "점화", "Ignite"), ("exhaust", "탈진", "Exhaust"), ("cleanse", "정화", "Cleanse"),
    ("teleport", "텔레포트", "Teleport"), // 12-09: 계산기 텔레포트(합류·오브젝트·끝내기·기지 방어) 이식
];
// 포지션 기본값 = 설정 파일 loadout(picks::default_for) · 선택 = picks.rs((포지션, 챔피언) 표)

pub fn name(i: u8) -> &'static str { ALL.get(i as usize).map(|x| crate::lang::t(x.1, x.2)).unwrap_or("?") }
pub fn id(i: u8) -> &'static str { ALL.get(i as usize).map(|x| x.0).unwrap_or("flash") }
pub fn icon(i: u8) -> String { format!("asset/{}/icons/{}", crate::MOD_ID, id(i)) }
pub fn index_of(id: &str) -> Option<u8> { ALL.iter().position(|x| x.0 == id).map(|i| i as u8) }

