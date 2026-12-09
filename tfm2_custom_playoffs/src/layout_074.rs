// 0.7.4 (exe sha256 C74955E1…) 주소 표 — native.rs LAYOUTS 에 include! 로 들어간다.
// ★MIG 매니페스트(현행 단일 버전)의 스캔에서 제외(manifest "exclude")된 동결 표다. 0.7.4 지원을 끊을 때 이 파일과 include! 한 줄만 지운다.
// ★0.8.0(12-09): Layout 필드가 바뀌어(season_bytes/season_body · rank_len_pre/rank_len_bytes/rank_body) 같은 값을 새 꼴로 옮겨 적었다 —
// 바이트는 v0.2.15 판이 코드 안 상수로 만들던 것과 같다(단위 테스트 `layout_074_bytes_unchanged`).
Layout {
        stamp: 0x6b065ac0, size: 0x5a31000,
        match_get: 0x354c100, match_set: 0x354ccc0, match_lookup: 0x86ae90, match_insert: 0x13d9a20,
        insert_mode: 0x3a,
        add_days: 0x54f20,
        match_table: 0x17af8, match_id: 0x17b28, game_date: 0x180c0, year_list: 0x17bf8,
        cup_draw_call: 0x131e571, cup_draw: 0x17befc0, stock_cup_call: [0xe8, 0x4a, 0x0a, 0x4a, 0x00],
        ui_find: 0x1e42f0, dropdown_set: 0x217080, ui_vtable: 0x43734b8, ui_state_get: 0x34a0490,
        seed_cache: 0x169a0,
        league_last: 0x275486c, // in 0x27546e0
        cup_last: 0x27566fc,    // in 0x2756570
        season_last: 0x177e831, // in 0x177e6a0
        season_bytes: [0x4c, 0x8b, 0x53, 0x20, 0x4b, 0x8b, 0x5c, 0xf2, 0xf8],
        season_body: &[0x4d, 0x8d, 0x7e, 0xff, 0x49, 0x83, 0xff, 0x07, 0x76, 0x06, 0x41, 0xbf, 0x07, 0, 0, 0, 0x4b, 0x8b, 0x1c, 0xfa],
        rank_core: 0x1cfbe80, rank_core_calls: &[0x17eb651],
        rank_view: 0x308a5d0, rank_view_calls: &[0x267d58a, 0x267d5c9], rank_view_closure: false,
        panel_league: 0x2e6da8a, // in 0x2e6d5e0 — mov r14,[rcx+rax*8-8]
        panel_league_bytes: [0x48, 0x8b, 0x8f, 0x48, 0xff, 0xff, 0xff, 0x4c, 0x8b, 0x74, 0xc1, 0xf8],
        panel_cup: 0x2e6e417, // mov rbx,[rcx+rax*8-8]
        panel_cup_bytes: [0x49, 0x8b, 0x8d, 0x68, 0xff, 0xff, 0xff, 0x48, 0x8b, 0x5c, 0xc1, 0xf8],
        rank_len: 0x2e57cb6, // in rank_ui create 0x2e54c90 — mov r12,[rsi-0xb0]
        rank_len_pre: [0x4c, 0x01, 0xce],
        rank_len_bytes: &[0x4c, 0x8b, 0xa6, 0x50, 0xff, 0xff, 0xff],
        // 원래 명령 + cmp r12,8 · jbe +6 · mov r12d,8
        rank_body: &[0x4c, 0x8b, 0xa6, 0x50, 0xff, 0xff, 0xff, 0x49, 0x83, 0xfc, 0x08, 0x76, 0x06, 0x41, 0xbc, 0x08, 0, 0, 0],
        // ★v0.2.9(12-04) 호출 지점 = 디스패처 안 유일한 call(0.7.4 exe 전체 E8 스캔) · 7번째 인자 [rsp+0x30]=lea [rbp+0xa10](16B 선택) ·
        // create 진입 [rbp+0xa90]=진입 rsp+0x38 · 점프테이블 0x431d7a8 태그1 → 0x2e578a3 `mov rbx,[rdx+8]`(LC id) → LC 표(+0xf0f0·0xe0) → rank_len 0x2e57cb3 (0.8.0b 와 같은 모양)
        rank_create: 0x2e54c90, rank_create_call: 0x974a3a,
        // 클라 경기 사본 갱신은 0.7.4 에서 안 찾았다 → 끔(껐다 켜기 안내)
        client_data_get: 0, client_match_find: 0, client_match_map: 0,
    }
