"""배치 캡처·원본 수치·NPC 자산·부분 업로드·동일 실행 파일 성능을 대조한다."""
from pathlib import Path
import json, gzip, hashlib, statistics, re
from PIL import Image

r = Path(__file__).resolve().parents[1]
def load(name):
    return json.loads((r / '_tmp/logs' / name).read_text('utf-8-sig'))

c = load('native_ui_layout_capture.json')
n = load('native_ui_layout_npc_art.json')
h = load('native_ui_layout_hud_validation.json')
resources = json.loads((r / '_cache/combat_ui/manifest.json').read_text('utf-8-sig'))
assert len(c['views']) == 9 and len(c['transformations']) == 8
audits = [v['audit'] for v in c['views'] + c['transformations']]
for a in audits:
    assert all(side >= .1799 and bottom >= .0299 for side, bottom in a['panelClearanceMeters'])
    assert a['minimapFrontClearanceMeters'] >= .0799
    assert min(a['nominalPanelFontDegrees']) >= 1
    assert a['metricFont40Degrees'] >= 1
    assert a['feedWidthLogicalPixels'] == a['content']['feed_width']
assert resources['cooldownMasks'] == [[7,7,6,7,7],[7,6,7,7,7]]
assert resources['cooldownLabels'] == ['기술 1', '기술 2', '궁극기']
chunks = {}
cards = 0
for v in c['views']:
    tick = v['tick']; chunk = tick // 600
    if chunk not in chunks:
        chunks[chunk] = json.loads(gzip.decompress((r / f'_cache/replay_v4/chunks/{chunk:04}.json.gz').read_bytes()))
    f = chunks[chunk][tick % 600]; ui = f['ui']; content = v['audit']['content']
    assert content['kill_diff'] == ui['scoreDiff'][0] == f['kills'][0] - f['kills'][1]
    gold = [sum(p[5] for p in ui['players'] if p[2] == team) for team in [0,1]]
    assert content['gold_diff'] == gold[0] - gold[1]
    for p in ui['players']:
        card = content['players'][p[2]][p[3]]
        assert [card[k] for k in ['level','alive','respawn','k','d','a']] == [p[4],bool(p[6]),(p[7]+59)//60,p[8],p[9],p[10]]
        assert card['cooldowns'] == [(x+59)//60 for x in p[13:16]]
        assert card['cooldown_mask'] == resources['cooldownMasks'][p[2]][p[3]]
        cards += 1
    assert Image.open(r / f'_tmp/shots/native_ui_layout_t{tick}_{v["view"]}.png').size == (1800,1200)
assert len(n['cases']) == 5
for case in n['cases']:
    flight = case['flight']; assert flight['category'] == 0 and case['visiblePixels'] > 0
    npc = case['kind'] in ['minion','tower']
    assert flight['npcSingleTagFallback'] == npc and flight['fallbackGlow'] != npc
    if npc:
        assert flight['tag'] == (['blue_projectile','red_projectile'][case['team']] if case['kind'] == 'minion' else 'attack_projectile')
assert h['전체캔버스비교'] and len(h['cases']) == 3 and all(x['changedBytes'] == 0 for x in h['cases'])
test_bytes = (r / '_tmp/logs/native_ui_layout_final_tests.txt').read_bytes()
tests = test_bytes.decode('utf-16' if test_bytes.startswith(b'\xff\xfe') else 'utf-8-sig')
passed = sum(map(int,re.findall(r'test result: ok\. (\d+) passed',tests)))
assert passed == 29
p = load('native_perf_combat_ui60.json')
assert p['elapsed'] >= 60 and p['frames']/p['elapsed'] >= 119
assert p['pair'] and p['projectiles'] and not p['syncHud'] and p['MSAA'] == 4 and p['renderSize'] == [2285,2464]
for profile in p['profile']:
    assert profile['sizes']['runtimeChunkDecodes'] == profile['sizes']['cpuMipBuildsSinceSceneStart'] == 0
    assert profile['atlasUploads'] == 1
    assert all(size <= cap for size,cap in profile['sizes']['combatInstancesAndCapacity'])
assert len({tuple(x[1] for x in q['sizes']['combatInstancesAndCapacity']) for q in p['profile']}) == 1
sha = hashlib.sha256((r / 'native/target_next/release/tfm2_vr_viewer.exe').read_bytes()).hexdigest()
assert sha == load('native_perf_combat_ui60_conditions.json')['SHA256']
samples = [s for s in p['samples'] if s['elapsed_seconds'] >= 5]
e = load('combat_ui_export_validation.json')
result = {'검증':'UI 배치·원본 수치90카드·NPC5사례·전체캔버스3사례·29검사·60초 검사 통과',
          'SHA256':sha, '검사수':passed, '카드대조수':cards, '기존상태해시':e['기존9열players점수SHA256'],
          '투사체포함해시':e['전체상태투사체SHA256'], '최소패널여백m':min(x[0] for a in audits for x in a['panelClearanceMeters']),
          '최소바닥여백m':min(x[1] for a in audits for x in a['panelClearanceMeters']),
          '최소패널글자각도':min(x for a in audits for x in a['nominalPanelFontDegrees']),
          '최소골드글자각도':min(a['metricFont40Degrees'] for a in audits),
          '성능':{'elapsed':p['elapsed'],'frames':p['frames'],'averageFPS':p['frames']/p['elapsed'],
                  'CPUmeanMs':statistics.mean(s['cpu_mean_ms'] for s in samples),
                  'CPUintervalP95MaxMs':max(s['cpu_p95_ms'] for s in samples),
                  'GPUdrawMeanMs':statistics.mean(s['gpu_mean_ms'] for s in samples if s['gpu_mean_ms'] is not None),
                  'CPUover8_33ms':p['cpuOver8_33ms'],'warmPrivateIncreaseBytes':p['warmPrivateIncreaseBytes']},
          '한계':'60초 오프스크린 두 눈 부하. GPU는 draw+resolve만. OpenXR 실기기 미검증.',
          '조작':'변경 없음','캡처카메라':'전체 배치 확인용 거리5.4m/FOV70. 실제 기본카메라와 조작은 유지.'}
(r / '_tmp/logs/native_ui_layout_final.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps(result,ensure_ascii=False))
promotion = (r / '_tmp/promote_native_bullet_art.ps1').read_text('utf-8-sig')
promotion = promotion.replace('native_bullet_art_final.json','native_ui_layout_final.json').replace('before_bullet_art','before_ui_layout').replace('native_bullet_art_promotion.json','native_ui_layout_promotion.json').replace('예상 지형 수정본','예상 전투 UI 수정본')
promotion,count = re.subn(r"if\(\$oldHash -ne '[a-f0-9]{64}'\)","if($oldHash -ne '994d2be83a6d28ef3cad4cdfa98d4f3ddcf4010035ed8c3bc5da18832c09febf')",promotion)
assert count == 1
(r / '_tmp/promote_native_ui_layout.ps1').write_text(promotion,'utf-8-sig')
