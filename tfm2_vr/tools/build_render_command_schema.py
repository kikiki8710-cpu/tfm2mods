from pathlib import Path
import json,hashlib
r=Path(__file__).resolve().parent.parent
reads=json.loads((r/'_tmp/logs/render_payload_reads.json').read_text('utf-8'))
names={0:'사각영역 상태',1:'불투명도 상태',2:'Svg',3:'Sprite',4:'NinePatch',5:'텍스처 정점목록',6:'SpriteInstance',7:'Text',8:'두 색 선',9:'점목록 선',10:'RoundingBox',11:'알파 마스크 그림',12:'Circle',13:'원형 고리 경로',14:'FilledPath',15:'정렬범위 시작 A',16:'정렬범위 시작 B',17:'정렬범위 끝',18:'캔버스 저장',19:'캔버스 복원'}
layers={2:136,3:128,4:136,5:168,6:128,7:184,8:60,9:48,10:104,11:68,12:108,13:48,14:100}
tags=[]
for tag in range(20):
 data=next((x for x in reads if int(x['tag'].removesuffix('uLL'),0)==tag),None)
 tags.append({'tag':tag,'name':names[tag],'nameEvidence':'0x1013e0 출력 문자열'if tag in [2,3,4,6,7,8,9,10,12,14]else'관측 동작 설명, Rust 원래 variant 이름 미확정','layerOffset':layers.get(tag),'staticReads':data})
sprite=[{'name':n,'offset':o,'type':t}for n,o,t in [('tag/niche',0,'u64'),('assetCapacity',8,'usize'),('assetPointer',16,'ptr'),('assetLength',24,'usize'),('shaderStyle',32,'opaque72'),('uv',104,'f32[4]'),('position',120,'f32[2]'),('layerBits',128,'u32'),('rotation',132,'f32'),('pivot',136,'f32[2]'),('flipX',144,'u8'),('flipY',145,'u8'),('sampling',146,'u8')]]
result={'검증':'0.7.3 정적 확인','gameVersion':'0.7.3','exeSHA256':'629609b59ba96a918fbad40ba7bc5694a31a28f8e9fccf3ec3e7156df4cfd846','commandStride':208,'tagEncoding':'first_u64 as i64 < 0 ? first_u64 ^ 0x8000000000000000 : 7','vec':{'capacity':0,'pointer':8,'length':16},'producer':'gunner0x2a50a20 returns Vec<command> through sret; copy208 bytes per element','consumer':'0xf5390; profiler wrapper0xf26d0; frame flush0xfc7e0','frameInput':'0xfc7e0 third R8 argument; command map at+0x68; ctrl pointer+0x78/mask+0x80/items+0x90; map entry48B=String24+Vec24; vector is entryEnd-24','sprite':sprite,'gradientLine':{'color0':8,'color1':24,'points':40,'width':56,'layerBits':60},'tags':tags,'evidence':['ref/ida_073/engine-backend-skia/src/renderer.rs.c','ref/ida_073/game-view/src/view/entity/gunner.rs.c','_tmp/logs/render_dispatcher_073.asm','_tmp/logs/render_command_type_strings.json'],'limitations':'원래 Rust variant 이름이 없는 항목은 동작 설명이며 shaderStyle 내부/벡터 요소의 중첩 타입은 opaque로 보존. 원본 객체 실행·GPU소비·ABI 동적 호출 미검증.'}
(r/'_tmp/logs/render_command_layout_073.json').write_text(json.dumps(result,ensure_ascii=False,indent=2),'utf-8')
print(json.dumps({k:result[k]for k in ['검증','commandStride','consumer','frameInput','limitations']},ensure_ascii=False))
