# micro.rs 유닛테스트 픽스처를 0.8.0b 에 맞춘다: 창 수 227→236 · Player 픽스처 크기(0x910 칸을 담도록) · 로밍 체력 창(test r14,r14 · 엔티티 HP/최대HP Δ+0x88).
import os
BS = chr(92)
P = os.path.join('F:' + BS, 'claude', 'tfm2mods', 'tfm2_detail_tactics', 'src', 'micro.rs')
s = open(P, encoding='utf-8', newline='').read()
R = [
    ('assert_eq!(sites::PATCHES.len(),227);', 'assert_eq!(sites::PATCHES.len(),236); // 0.8.0b: 227 - 1(합쳐진 창) + 10(인라인 사본)', 1),
    ('vec![0u64;0x900/8]', 'vec![0u64;0x980/8]', 6),   # 0.8.0b Player 칸 0x910 까지 담기
    ('// 0.7.0 범위 확장: 전술 로밍 경로(0.7.4 0xe4b92f',
     '// 0.7.0 범위 확장: 전술 로밍 경로(0.8.0b 0xfb3d45 `test r14,r14 ; je 0xfb2c9a` · 0.7.4 0xe4b92f', 1),
    ('p.win.starts_with(&[0x48,0x85,0xf6])).unwrap();', 'p.win.starts_with(&[0x4d,0x85,0xf6])).unwrap();', 1),
    ('assert_eq!(p.win,&[0x48,0x85,0xf6,0x0f,0x84,0x5a,0xf6,0xff,0xff]);', 'assert_eq!(p.win,&[0x4d,0x85,0xf6,0x0f,0x84,0x4c,0xef,0xff,0xff]);', 1),
    ('(3,Some(4),0xe4af92));', '(3,Some(4),0xfb2c9a));', 1),
    ("assert_eq!(&relocated(p,0x140000000,false).unwrap()[..3],&[0x48,0x85,0xf6]);", "assert_eq!(&relocated(p,0x140000000,false).unwrap()[..3],&[0x4d,0x85,0xf6]);", 1),
    ('let mut f:Frame=unsafe{std::mem::zeroed()};put_reg(&mut f,6,e);', 'let mut f:Frame=unsafe{std::mem::zeroed()};put_reg(&mut f,14,e);', 1),
    ('entity[0x668/8]=hp;entity[0x620/8]=max;', 'entity[0x6f0/8]=hp;entity[0x6a8/8]=max;', 1),
    ('put_reg(&mut f,6,0);assert_eq!(calc(&f,41),Some(0));', 'put_reg(&mut f,14,0);assert_eq!(calc(&f,41),Some(0));', 1),
    ('put_reg(&mut f,6,e);assert_eq!(calc(&f,128),None);', 'put_reg(&mut f,14,e);assert_eq!(calc(&f,128),None);', 1),
    ('put_reg(&mut f,6,8);assert_eq!(calc(&f,41),None);', 'put_reg(&mut f,14,8);assert_eq!(calc(&f,41),None);', 1),
]
for a, b, k in R:
    assert s.count(a) == k, (a, s.count(a))
    s = s.replace(a, b)
open(P, 'w', encoding='utf-8', newline='').write(s)
print('ok')
