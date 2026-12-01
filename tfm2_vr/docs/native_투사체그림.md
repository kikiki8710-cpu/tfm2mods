# 투사체 그림 구분 · 0.7.3

일반 공격 그림이 없을 때 `skill_projectile → skill2_projectile → ult_projectile`을 고르던 대체를 제거했다. 전체72챔피언 중 소총수·무녀·닌자·듀얼 블레이더·도깨비·요리사·그림자술사·몽마8종이 이 대체에 걸렸다. 전체 태그·종전 선택·원본 근거와 미확정 범위는 [챔피언별 표](투사체_챔피언별그림표.md)에 있다. 이름은 원본 `asset/base/text/champion` i18n의 `ko.description.<id>.name`을 사용했다.

원본 exe를 읽기 전용으로 디스어셈블했다. 게임 실행이나 IDA DB 열기는 하지 않았다. 함수 RVA0x22a64e0의 등록 코드에서 다음 연결을 확인했다.

| 등록키 | 원본 그림 | 근거 RVA |
|---|---|---|
| archer_attack | asset/base/sprite/arrow | 0x22b56f3~0x22b57c3 |
| soldier_attack | asset/base/sprite/bullet | 0x22b58d7~0x22b598c |
| gunner_attack | asset/base/sprite/gunner_bullet | 0x22b5a97~0x22b5b82 |

소총수 키의 접두사 `soldier_`는0x22ae328에서 r15에 만들고0x22afecf에서 r12로 보존,0x22b0b1c에서 복원한다.0x22b56f3의 접미사 `r_attack`을 +6에 겹쳐 써 `soldier_attack`을 만든다. 그림 문자열과 함께 같은 객체·등록 항목에 들어가며 vtable RVA0x429a0b8은 크기32/정렬8이다. 총잡이는 크기56/정렬8의 vtable0x429f978을 사용한다. vtable의 clone·직렬화 함수는 읽기만 했고 호출하지 않았다. 이 연결 확인은 재생 행의 원본 투사체 타입을 직접 얻었다는 의미가 아니다.

`sprite/arrow`, `sprite/bullet`, `sprite/gunner_bullet`, `sprite/ice_mage_projectile`을 원본 번들에서 `_cache/effects/sprite`로 추출했다. 기존 스킬 그림과 합쳐67파일/36스프라이트다. 원본 키·번들 오프셋·SHA256은 `_cache/effects/extracted.json`에 남긴다.

공식 API `player_cooldowns`의 attack/skill/skill2/ult 잔여 틱을 형식3에 기록한다. 원래 players2열은 유지한다. 발사로 추정되는 최초 출현·핸들 재사용·큰 위치 단절에서 해당 시전자의 쿨다운 상승을 찾는다. 원본 정보시트의 `start_timing + duration + 2` 이내(최소2, 최대120틱)에 단 하나의 슬롯만 상승했다면 그 종류로 **추정**한다. 둘 이상의 슬롯이 겹치거나 근거가 없으면 알 수 없음이다. 공격 속도·버프 추가탄·소환물 때문에 정확한 원본 타입 판별은 보장하지 않는다.

소총수 attack/skill의 원본 등록 이름은 둘 다 `soldier_attack`이므로 해당 추정 종류에 `sprite/bullet`을 사용한다. 궁극기 종류로 추정된 행은 소총수 시트의 `ult_projectile`을 쓴다. 다른 챔피언도 추정된 종류에 해당하는 태그만 고르고 다른 종류로 대체하지 않는다. 시트 태그에 근거한 사용 연결은 추정으로 표시한다. 알 수 없는 행은 팀색 빛이며, 쿨다운이 없는 미니언·타워의 행도 이 제한을 그대로 따른다.

40,988개 틱의 기존 엔티티9열·players·점수·투사체6열·1194개 메타·결과가 추가 추출 전과 완전히 일치했다. 이 전체 상태+투사체 정규화 SHA256은 `a77333992009f6bbfb0a6a73c2703c4350123807de1b5dd8bd53ff472112863a`다. 승패·종료40987틱·26:7도 같다.103975개 투사체 행 중 일반13106, skill1178, skill2 3419, 궁4373, 미확정81899행이었다. 미확정의 상당수는 쿨다운이 없는 미니언·타워다. 중복 슬롯 근거가 있던 발사 추정은215건이다. 근거 지연 분포와 사례는 `_tmp/logs/projectile_cooldown_classification.json`에 남겼다.

검사 모드 `--bullet-art-compare`는 저장 경기의 소총수 일반/궁·총잡이 일반·궁수 일반·소총수 미확정 사례를 직접 찾아 그림 키/태그와 화면 기여를 검사한다. `_tmp/shots/native_bullet_soldier_attack_only.png`와 `native_bullet_soldier_ult_only.png`에 작은 일반 탄환과 큰 궁극기 탄환을 구분해 저장했다. 원본 프레임 선택·높이0.035m·발사 후 시간은 여전히 추정이다. 실제 VR 확인은 미검증이다. 조작은 바꾸지 않았다.

재현: `tools/export_bullet_cooldowns.ps1`은 별도 host 빌드 디렉터리와90초 제한을 사용하고 직접 시작한 PID만 관리한다. `tools/classify_projectile_cooldowns.py`가 기존 상태 불변 검사와 별도 `classified.ndjson` 생성을 수행한다. `node tools/pack_replay.cjs _cache/replay_v3 classified.ndjson`으로 묶는다. 원본 추출·v1·v2는 보존한다.

후속 [UI 배치 수정](native_UI배치수정.md)에서 사용자 지시에 따라 미니언/타워에 한해 종류·팀별 원본 투사체 태그가 하나일 때 그림을 복원했다. category=0 자체는 유지하고 표시만 대응한다. 이 근거는 공식 타입 직접 확인과 다르며, 미확정 챔피언은 팀색 빛을 유지한다.
