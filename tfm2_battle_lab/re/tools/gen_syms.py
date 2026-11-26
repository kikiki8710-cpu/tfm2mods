"""battle_lab 심볼 원장 생성 — 0.7.3 exe 에서 확인한 이름을 근거와 함께 JSON 으로.

사용: python gen_syms.py <exe> <abi_v1.txt> <out.json>
- 모드 API 호스트 함수표(4개)는 ABI 계약 필드명으로 슬롯 대상 함수에 이름을 붙인다(근거 = 표 위치 + 슬롯 오프셋).
- 표 위치는 vtscan.py 결과(크기 필드 + 전 슬롯 .text 포인터, 유일 히트)로 확정한 것만 넣는다.
- serde 계열은 디스어셈으로 확인한 것만 손으로 적는다(아래 MANUAL).
이름 규칙: 함수 = stable_<표>_<슬롯> / 구조체 serde = <타입>__<역할> / 데이터 = <표>_host
"""
import sys, re, json, struct, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE

EXE, ABI, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
p = PE(EXE)

# (레이아웃, 표 RVA, 접두어, 확신도, 근거)
TABLES = [
    ('SimVtableV1', 0x438ca60, 'stable_sim', 'high', 'vtscan: size=720 + 89/89 슬롯 .text · 유일 히트 · 슬롯 본문 = AbstractGame dyn 메서드 위임(tick=vt+0x28·seed=vt+0x20)'),
    ('EntityViewVtableV1', 0x438c9f8, 'stable_eview', 'high', 'vtscan: size=104 + 12/12 슬롯 · 유일 히트 · SimVtable 바로 앞'),
    ('ServerVtableV1', 0x4393060, 'stable_server', 'high', 'vtscan: size=184 후보 2개 중 이쪽 · record_set_json 슬롯 = 종류별 점프표(17칸)·save_version 슬롯 본문이 세이브 접근'),
    ('DataVtableV1', 0x437a4e8, 'stable_data', 'high', 'vtscan: size=160 + 19/19 · 유일 히트 · 슬롯 본문이 [ctx+0x68] 클라 DB(tag 6) 검사'),
]

MANUAL = [
    # rva, name, kind, confidence, evidence
    (0x352ab40, 'MatchReplayData__serialize_json', 'func', 'high',
     '필드 17개를 serialize_field(이름,&self+off) 로 순서대로 넘김 · 호출 0x355ae70 ← stable_data_record_get_json / stable_server_record_get_json'),
    (0x355ae70, 'record_get_json__MatchReplay_arm', 'func', 'medium',
     'MatchReplayData__serialize_json 의 유일 호출자 · 호출자 = 두 record_get_json 슬롯'),
    (0x6ea700, 'MatchReplayData__visit_seq_packet', 'func', 'high',
     '"struct MatchReplayData with 18 elements" 를 11곳에서 lea(invalid_length) · 유일 참조 · ~~세이브 로드~~ → 네트워크 패킷 enum 역직렬화 사슬(0xd478e0 ← 0x9fdc30 host-room / 0xc098b0 steam 수신) 정정 2026-11-23'),
    (0xd66740, 'MatchReplayData__deserialize_packet', 'func', 'high',
     '"MatchReplayData" 이름 조각 + FIELDS 표를 참조하는 유일 함수(serde deserialize_struct) · ~~세이브~~ → 패킷 경로 정정 2026-11-23'),
    (0xd478e0, 'net_packet_enum__deserialize', 'func', 'high', '패킷 enum 역직렬화 · 호출 0x9fdc30(host-room 복제 state.rs) / 0xc098b0(steam 수신 steam.rs)'),
    (0x6a2f80, 'Database__visit_seq_packet', 'func', 'high', '패킷 enum 안 Database 변형 serde visit_seq'),
    # ── 세이브 로더 (RE\2026-11-23_세이브로더-게임데이터로더-0.7.3.md) ──
    (0x137f3b0, 'save_container__decode', 'func', 'high', '(out 0x20, data, len, 라벨 ptr, 라벨 len) · "TFM2" 헤더·crc32·gzip → out[0]=0 Ok Vec<u8>'),
    (0x13841d0, 'Database__decode_from_bytes', 'func', 'high', '(out 0x180d0, ptr, len, &pos=0) · out[0]==-1 Err(String@+8) · 게임 자체 코덱 · v≤0x20 추정'),
    (0x13e65c0, 'Database__read_fields', 'func', 'high', '실제 필드 리더 0xc6c9B · pos0 u64 = Database 버전 → TLS'),
    (0x1ea770, 'codec__read_u64', 'func', 'high', '(out, ptr, len, &pos) · out[0]=-1 Ok · 값 out[1]'),
    (0x131d0e0, 'server__load_save_from_path', 'func', 'high', 'fs::read → decode("save file") → 실패 시 백업 "save backup" → Database__decode → 후처리'),
    (0x1382ab0, 'load_save_any_path', 'func', 'high', '임의 경로 로드 · out 0x180d8 · "TFM2DBE1" 커스텀 DB 분기 · 호출자 0xa8ade0(UI)'),
    (0x1380cc0, 'save_multi_TMM1__load', 'func', 'medium', '멀티 "TMM1" crc/gzip 후 Database__decode'),
    (0x13b3940, 'legacy_save_preview', 'func', 'medium', 'decode → Database__read_fields 직접'),
    (0x2358580, 'ClientData__default', 'func', 'medium', 'ClientData T 0xf470 기본 생성자(외부 인자 없음)'),
    (0x1a4800, 'asset_loader_thread', 'func', 'high', 'engine-core assets.rs · [u32 typelen][type][u32 pathlen][path][u32 datalen][data] 레코드'),
    (0xae6d00, 'asset_type_registry__register', 'func', 'medium', '타입 → 로더 vtable 레지스트리 +0x3c8'),
    (0x3cd260, 'GameSetting__from_json', 'func', 'high', 'serde_json parser(out, &SliceRead{ptr,len,0}) · Box 0x1538'),
    (0x3ce610, 'ChampionInfoSheet__from_json', 'func', 'high', 'serde_json · Box 0x7a98'),
    (0x3ce450, 'ItemSetting__from_json', 'func', 'medium', 'serde_json · Box 0x3040'),
    (0x6e7080, 'MapSetting__from_json', 'func', 'medium', 'deserialize_struct("MapSetting", 2필드) · Box 0x58'),
    (0x3cd050, 'PatchSetting__from_json', 'func', 'medium', 'serde_json · Box 0x90'),
    (0x3ceb90, 'DataChampion__from_json', 'func', 'medium', 'serde_json · Box 0x9f0'),
    (0x33c8e80, 'SoloRankMatch__visit_map_value', 'func', 'high',
     'serde_json::Value 맵(BTreeMap 노드: 값 0x20·키 0x18@+0x168) 소모 순회 · 필드 방문자 0x350b8c0 호출 · 사슬 → record_set_json(종류 11 SoloRankMatch)'),
    (0x3543050, 'SoloRankMatch__from_value', 'func', 'high',
     'Value 태그 검사: 4=Array→visit_seq 0x331bbb0 / 5=Object→visit_map 0x33c8e80 / 그 외 invalid_type · 주변에 SoloRankMatch 필드표 lea'),
    (0x350b8c0, 'SoloRankMatch__field_visit_str', 'func', 'medium',
     '즉치 비교 "red_team"·"is_brief" 등 필드명 매칭 leaf · 호출 0x334bda0'),
    (0x334bda0, 'serde_json_value_MapDeserializer__next_key_seed_SoloRankMatch', 'func', 'medium',
     'BTreeMap IntoIter dying_next(0x34f4550) 후 키를 필드 방문자로'),
    (0x355e690, 'record_set_json__SoloRankMatch_arm', 'func', 'medium',
     'SoloRankMatch__from_value 호출 · record_set_json(0x3554ee3 부근 분기)에서 호출'),
    (0x439337c, 'record_set_json__kind_jumptable', 'data', 'high',
     'i32 상대 오프셋 17칸 · 인덱스 = kind+1 · MatchReplay(15)·Match* 클라 전용 4종 → 거부(0x3554f35)'),
    # ── 리플레이 재생 경로 (RE\2026-11-23_리플레이재생경로-런처-ctrl-오라클-헤드리스-0.7.3.md) ──
    (0x2a041b0, 'replay_play_handler', 'func', 'high', '세르펜 LAUNCHER_RET_C 0x2a04b33 소유 함수 · clone→is_brief→버전자산→런처→로스터→전략 (0.5.4 0x1d13e60)'),
    (0x2a80400, 'MatchReplayData__clone', 'func', 'high', '핸들러 rcx=&dst rdx=&src 0x328 (0.5.4 0x1d504e0)'),
    (0x2968ad0, 'db_matches_lookup_version_idx', 'func', 'medium', 'CD+0xefd0 맵 · 결과+0x90 u32 = 버전 idx (0.5.4 0x1c8c8e0)'),
    (0x2272590, 'gamedata_setting_by_version', 'func', 'high', '(CD, ver_ptr, ver_len, ver_idx) → 버킷-0x9018 GameSetting 0x1538 · 미스=라이브 CD+0x9f98 (0.5.4 0x233f980)'),
    (0x22708e0, 'gamedata_champion_info_by_version', 'func', 'high', '같은 인자 → 버킷-0x7ae0 ChampionInfo 0x7a98 · 미스=라이브 CD+0x2500 (0.5.4 0x2339f50)'),
    (0x226fc20, 'version_string_build_from_idx', 'func', 'medium', '버전 미스 시 idx→문자열 조립 추정 (0.5.4 0x23394b0)'),
    (0x34d8a0, 'GameSetting__clone', 'func', 'medium', '0x1538 clone · Arc 포장 전'),
    (0x2a74c00, 'Blob58__clone', 'func', 'medium', 'CD+0xb4d0 0x58 clone (0.5.4 db+0xa948)'),
    (0x2a6cf70, 'Blob3040__clone', 'func', 'medium', 'CD+0xb528 0x3040 clone (0.5.4 db+0xa9a0)'),
    (0x21c9a10, 'ChampionInfo__clone', 'func', 'high', '0x7a98 clone · 구성테스트 매니페스트 CLONE_CHAMP_RVA'),
    (0x163c1e0, 'game_launcher__make_ctrl', 'func', 'high', '(out ctrl 0x1e10, dl=game_mode, r8=seed, r9b=flag, Arc setting/blob58/blob3040/champ) · 세르펜 LAUNCHER_RVA (0.5.4 0x13b53d0)'),
    (0x163ebc0, 'ctrl__inject_extensions', 'func', 'medium', '(ctrl, CD+0xe580 Vec<Box<dyn _>>) · 0x1278bb0 clone_box + 0x163f070'),
    (0x28f77a0, 'roster__sort_by_position', 'func', 'high', '비교자 0x9a8fb0 cmp [rdi+0x268]'),
    (0x23c24c0, 'participant__assemble', 'func', 'high', '(out 0x8b8, &MatchReplayAthlete 0x270, name ptr/len, team, Arc<dyn Champion>) · core 0x1654750 (0.5.4 0x13cf550)'),
    (0x19e20f0, 'ChampionInfo__lookup_by_name', 'func', 'high', '(rcx=&ChampionInfo, name ptr, len) → Arc<dyn Champion> (rax,rdx)'),
    (0x163ef60, 'ctrl__add_participant', 'func', 'high', '(ctrl, &participant) · AI 팩토리 OnceLock 0x571e738 검사·패닉 → 0x163f5d0 (0.5.4 0x13b3040)'),
    (0x163f5d0, 'ctrl__add_participant_with_ai', 'func', 'medium', '(ctrl, &p, ai, ai_vt)'),
    (0x163ebf0, 'ctrl__add_participant_with_ai_headless', 'func', 'medium', '헤드리스 경로의 추가 함수 (ctrl, &p, ai, vt)'),
    (0x1111a90, 'game_ai__agent_factory', 'func', 'high', 'AI 팩토리 · main 0xcb74d0 이 [0x571e738] 에 저장 · 0x10df2d0 으로 0x3ab0B AI 생성 · vt 0x413fcd8'),
    (0x571e738, 'AI_AGENT_FACTORY_fn', 'data', 'high', 'OnceLock 값 슬롯 (fn ptr)'),
    (0x571e740, 'AI_AGENT_FACTORY_state', 'data', 'high', 'OnceLock 상태 · 초기 3=미완료 · 0=완료'),
    (0xcb74d0, 'rust_main', 'func', 'high', 'C main 0xcbaa60 → lang_start · 0x3c7ef0 앱 init → AI 팩토리 등록 → 0x9231a0 앱 본체 jmp (호출 금지)'),
    (0x16349a0, 'oracle_run_one_tick', 'func', 'high', '(out Frame 0x128, ctrl, &ctx, r9b, byte) · out[0]==-1 = 경기 종료 · 구성테스트 ORACLE_RVA'),
    (0x224e4b0, 'headless_sync_sim__legacy', 'func', 'high', 'game_view::logic::system::legacy · 런처(r9b=1)→참가자→오라클 루프 ≤0x927bf 틱 · 독립 실행 원형'),
    (0x2210cc0, 'Frame__drop', 'func', 'medium', '오라클 out 0x128 drop (헤드리스 224f32f)'),
    (0x295fc90, 'ctrl__drop', 'func', 'medium', '핸들러 unwind 경로 2a05010'),
    (0x2a42c40, 'scene_cmd_push', 'func', 'medium', 'Vec<SceneCmd 0x1e90>::push (0.5.4 0x1d39160)'),
    (0x1e71cf0, 'World_moba__ctor', 'func', 'high', 'game_mode 0 · 내부 base 0x164b380 · 크기 0x14ac0'),
    (0x164b380, 'World__ctor_base', 'func', 'high', 'seed→World+0x142f8 · tick +0x14300=0'),
    (0x1652760, 'Engine__ctor', 'func', 'medium', 'Box<Engine 0x105b8> · vt 0x41a2700'),
    (0x1692660, 'Engine__step', 'func', 'medium', 'Engine vt 0x41a2700 +0x20'),
    (0x15fdc20, 'StdRng__seed_from_u64', 'func', 'high', 'PCG32 mul 0x5851f42d4c957f2d inc 0xa17654e46fbe17f3 · ctrl+0x1be0'),
    (0x1690170, 'World__seed', 'func', 'high', 'mov rax,[rcx+0x142f8] · World vt +0x20'),
    (0x1690180, 'World__tick', 'func', 'high', '[rcx+0x14300] · World vt +0x28'),
    (0x41982d8, 'World_moba_vtable', 'data', 'high', 'AbstractGame dyn vtable (MOBA) · size 0x14ac0 · SimVtableV1 state 팻포인터의 vtable'),
    (0x4197f80, 'World_mode1_vtable', 'data', 'medium', 'game_mode 1 · size 0x146c8'),
    (0x4197c28, 'World_deathmatch_vtable', 'data', 'medium', 'game_mode 2 · size 0x146c8'),
    (0x41a2700, 'Engine_vtable', 'data', 'medium', '+0x20 = Engine__step'),
    (0x571e008, 'oracle_ctx_sentinel', 'data', 'medium', '오라클 ctx+0x10 에 넣는 정적 센티넬'),
    (0x5809108, 'observer_registered_flag', 'data', 'medium', '0x1976540 이 1 로 · 1 이면 오라클이 매 틱 RNG u64 추가 소비(결정론 위험)'),
    # ── 아이템 추천 신경망 (network\sgd.rs · 2026-11-23 · 재시뮬 중 호출 0회 실측) ──
    (0x271a680, 'match_setup__decide_item_builds', 'func', 'medium', '0x1b2a680(sgd.rs) 호출 · 호출처 = 헤드리스 0x224e4b0 · 0x24a20e0 · 구성테스트 0x2cf1b80/0x2d02980 · 0x301b280 · 재생 핸들러 없음 (이름 추정)'),
    (0x1b2a680, 'sgd_network__build_search', 'func', 'medium', 'network\\sgd.rs Location 다수 · 0x271a680 단일 호출자 (beam/추론 추정)'),
    (0x1b847a0, 'sgd_network__fn_1b847a0', 'func', 'low', 'sgd.rs 참조 · 호출 0x24a20e0 / 0x24ce210'),
    (0x1b297e0, 'sgd_network__fn_1b297e0', 'func', 'low', 'sgd.rs 참조 · 0x1b2d530 ← 0x1b847a0'),
    (0x1b25890, 'sgd_network__fn_1b25890', 'func', 'low', 'sgd.rs 참조 · 0x1b2f690 / 0x1b398e0'),
    (0x24a20e0, 'server__match_setup_worker', 'func', 'low', '0x13ca6 대형 · 신경망 빌드 결정 호출 · worker.rs handle_worker_response 추정'),
]


def fields_of(layout):
    out = []
    for line in open(ABI, encoding='utf-8', errors='replace'):
        m = re.match(r'field %s\.(\w+) offset=(\d+)' % layout, line)
        if m:
            out.append((m.group(1), int(m.group(2))))
    return out


syms = []
for layout, trva, pre, conf, ev in TABLES:
    syms.append({'rva': hex(trva), 'name': layout + '_host', 'kind': 'data', 'confidence': conf, 'evidence': ev})
    for fname, off in fields_of(layout):
        if off == 0:
            continue
        q = struct.unpack_from('<Q', p.d, p.off(trva + off))[0]
        if q == 0:
            continue
        syms.append({'rva': hex(q - p.base), 'name': '%s_%s' % (pre, fname), 'kind': 'func', 'confidence': conf,
                     'evidence': '%s_host+0x%x 슬롯 대상' % (layout, off)})
for rva, name, kind, conf, ev in MANUAL:
    syms.append({'rva': hex(rva), 'name': name, 'kind': kind, 'confidence': conf, 'evidence': ev})

# 같은 함수가 여러 슬롯에 걸리면(공유 구현) 이름을 합친다 — 덮어쓰기 금지
merged = {}
for s in syms:
    k = (s['rva'], s['kind'])
    if k in merged:
        merged[k]['name'] += '__or__' + s['name'].split('_', 2)[-1]
        merged[k]['evidence'] += ' | ' + s['evidence']
    else:
        merged[k] = dict(s)
doc = {
    'game_version': '0.7.3',
    'exe_sha256_prefix': '629609B59BA96A91',
    'image_base': hex(p.base),
    'note': 'rva = 이미지 기준 상대주소(abs = 0x140000000 + rva). 확신도 high = 디스어셈 근거, medium = 위치·호출관계 근거.',
    'symbols': sorted(merged.values(), key=lambda s: int(s['rva'], 16)),
}
json.dump(doc, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('symbols', len(doc['symbols']), 'shared', sum(1 for s in doc['symbols'] if '__or__' in s['name']))
