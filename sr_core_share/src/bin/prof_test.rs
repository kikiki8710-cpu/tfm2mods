//! prof_test — 내보내기 감시 썽크(prof.rs) 단독 시험 (2026-12-02)
//! 사용: prof_test <core.dll>
//! ① 정수 6개(스택 2칸 포함)+실수 2개를 받아 실수를 돌려주는 함수를 썽크로 감싸 결과가 같은지 ② 스택 인자 10개짜리 ③ 엔진 nav_context_size ④ 8스레드 동시 호출
#[path = "../loader.rs"]
mod loader;
#[path = "../prof.rs"]
mod prof;
use std::sync::atomic::Ordering;

extern "C" fn mixf(a: i64, b: i64, c: f64, d: f64, e: i64, f: i64) -> f64 { a as f64 * 1.5 + b as f64 - c * d + e as f64 * 0.25 - f as f64 }
extern "C" fn many(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64, j: u64, k: u64, l: u64, m: u64, n: u64) -> u64 {
    a ^ b.rotate_left(3) ^ c.rotate_left(7) ^ d.rotate_left(11) ^ e.rotate_left(13) ^ f.rotate_left(17) ^ g.rotate_left(19) ^ h.rotate_left(23) ^ i.rotate_left(29) ^ j.rotate_left(31) ^ k.rotate_left(37) ^ l.rotate_left(41) ^ m.rotate_left(43) ^ n.rotate_left(47)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    prof::ON.store(true, Ordering::SeqCst);
    prof::init();
    let mut ok = true;
    // ①
    let w = prof::wrap("mixf", mixf as usize);
    let g: extern "C" fn(i64, i64, f64, f64, i64, i64) -> f64 = unsafe { std::mem::transmute(w) };
    for k in 0..1000i64 {
        let (x, y) = (mixf(k, -k * 3, 0.5 + k as f64, -2.25, k * 7, 11), g(k, -k * 3, 0.5 + k as f64, -2.25, k * 7, 11));
        if x.to_bits() != y.to_bits() { ok = false; println!("mixf 틀림 {} {} {}", k, x, y); break; }
    }
    // ② 스택 인자 10칸(5..14번째)
    let w = prof::wrap("many", many as usize);
    let g: extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64 = unsafe { std::mem::transmute(w) };
    for k in 0..1000u64 {
        let v: Vec<u64> = (0..14).map(|i| k.wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(i * 0x1234567)).collect();
        let x = many(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13]);
        let y = g(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13]);
        if x != y { ok = false; println!("many 틀림 {}", k); break; }
    }
    // ②-2 Rust 내부 호출 규약의 짝 반환(rax:rdx) — 엔진 안쪽 함수(0x1aaa0)가 이렇게 돌려준다
    #[inline(never)]
    fn pair(a: u64) -> (u64, u64) { (a.wrapping_mul(3), std::hint::black_box(a ^ 0xdead_beef_1234)) }
    let w = prof::wrap("pair", pair as fn(u64) -> (u64, u64) as usize);
    let g: fn(u64) -> (u64, u64) = unsafe { std::mem::transmute(w) };
    for k in 0..1000u64 { if pair(k) != g(k) { ok = false; println!("짝 반환 틀림 {} {:?} {:?}", k, pair(k), g(k)); break; } }
    // ③ 엔진
    if let Some(p) = a.get(1) {
        let file = std::fs::read(p).expect("read");
        let t = loader::build(&file).expect("build");
        println!("{}", prof::patch_template(&t, &[(0x17780, "in:nav_search_entry", 0xF | 1 << 4), (0x1aaa0, "in:nav_search_body", 0xF), (0x10390, "in:nav_motion_step", 0xE | 3 << 4)]));
        let b = loader::map_view(&t).expect("map");
        // nav_find(null 문맥) → 안쪽 0x17780(패치됨)을 지나 2 를 돌려줘야 한다
        let nf = loader::export(&t, b, "nav_find");
        let g: extern "C" fn(usize, usize, usize, usize) -> u32 = unsafe { std::mem::transmute(nf) };
        for _ in 0..3 { if g(0, 1, 2, 0) != 2 { ok = false; println!("패치 후 nav_find(null) 반환 틀림"); } }
        // nav_motion_step(0,0,0,0) → 2
        let ms = loader::export(&t, b, "nav_motion_step");
        let g: extern "C" fn(usize, usize, usize, usize) -> u32 = unsafe { std::mem::transmute(ms) };
        if g(0, 0, 0, 0) != 2 { ok = false; println!("패치 후 nav_motion_step 반환 틀림"); }
        // 두 번째 뷰에서도
        let b2 = loader::map_view(&t).expect("map2");
        let g: extern "C" fn(usize, usize, usize, usize) -> u32 = unsafe { std::mem::transmute(loader::export(&t, b2, "nav_find")) };
        if g(0, 1, 2, 0) != 2 { ok = false; println!("두 번째 뷰 nav_find 틀림"); }
        let f = loader::export(&t, b, "nav_context_size");
        let w = prof::wrap("nav_context_size", f);
        let g: extern "C" fn() -> usize = unsafe { std::mem::transmute(w) };
        if g() != 136 { ok = false; println!("엔진 nav_context_size 틀림"); }
        if prof::wrap("nav_context_size", f) != w { ok = false; println!("같은 주소 썽크 재사용 안 됨"); }
    }
    // ④ 동시
    let w = prof::wrap("mixf", mixf as usize);
    let hs: Vec<_> = (0..8).map(|t| std::thread::spawn(move || {
        let g: extern "C" fn(i64, i64, f64, f64, i64, i64) -> f64 = unsafe { std::mem::transmute(w) };
        let mut bad = 0;
        for k in 0..200000i64 { if mixf(k, t, 1.0, k as f64, 3, t) .to_bits() != g(k, t, 1.0, k as f64, 3, t).to_bits() { bad += 1; } }
        bad
    })).collect();
    let bad: i32 = hs.into_iter().map(|h| h.join().unwrap()).sum();
    if bad != 0 { ok = false; println!("동시 틀림 {}", bad); }
    // 오버헤드
    let g: extern "C" fn(i64, i64, f64, f64, i64, i64) -> f64 = unsafe { std::mem::transmute(w) };
    let t0 = std::time::Instant::now(); let mut s = 0.0;
    for k in 0..1_000_000i64 { s += g(k, 1, 1.0, 2.0, 3, 4); }
    println!("썽크 1회 오버헤드 약 {:.0}ns (합 {})", t0.elapsed().as_nanos() as f64 / 1e6, s as i64 % 7);
    println!("{}", prof::report(5));
    println!("결과: {}", if ok { "PASS" } else { "FAIL" });
    std::process::exit(if ok { 0 } else { 1 });
}
