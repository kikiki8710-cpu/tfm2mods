//! 글자 한 줄을 그림으로(GDI). 흰 글자 + 선택적 검은 테두리.
use image::{Rgba, RgbaImage};
use std::ffi::c_void;
use windows::{core::w, Win32::{Foundation::{COLORREF, RECT, SIZE}, Graphics::Gdi::*}};

/// 게임 글자를 GDI 에 넘기기 전에 다듬는다: 제어 문자를 빼고 **글자 단위로** 48자에서 자른다.
/// (0.1.1 은 UTF-16 64칸에서 잘라 이모지 같은 두 칸 글자를 반으로 자를 수 있었다 — 뷰어가 DrawText 안에서 죽은 것과 관련 의심 · 2026-12-04)
pub fn clean(text: &str) -> String { text.chars().filter(|c| !c.is_control()).take(48).collect() }

#[cfg(test)]
mod tests {
    #[test]
    fn clean_keeps_whole_characters_and_drops_controls() {
        // 이모지(서로게이트 쌍)가 경계에 걸려도 반으로 잘리지 않는다
        let s: String = std::iter::repeat('가').take(47).chain(['😀', '😀']).collect();
        let c = super::clean(&s);
        assert_eq!(c.chars().count(), 48);
        assert!(c.ends_with('😀'));
        assert!(String::from_utf16(&c.encode_utf16().collect::<Vec<_>>()).is_ok());
        assert_eq!(super::clean("a\tb\r\nc\u{0}"), "abc");
    }
}

pub fn render(text: &str, px: i32, outline: bool) -> Option<RgbaImage> {
    let text = clean(text);
    if text.trim().is_empty() { return None; }
    crate::crash::note(&format!("글자 그림 {text:?}"));
    unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() { return None; }
        let font = CreateFontW(-px, 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, w!("Malgun Gothic"));
        let old_font = SelectObject(dc, HGDIOBJ(font.0));
        // 길이는 슬라이스로 넘기지만 끝에 0 을 하나 더 두어, 길이를 넘어 한 칸을 읽는 경우에도 할당 밖을 읽지 않게 한다.
        let mut buffer: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let n = buffer.len() - 1;
        let wide = &mut buffer[..n];
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(dc, wide, &mut size);
        let pad = 4;
        let (w, h) = (size.cx + pad * 2, size.cy + pad * 2);
        let mut out = None;
        if (1..=2000).contains(&w) && (1..=240).contains(&h) {
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut bits: *mut c_void = std::ptr::null_mut();
            if let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                let old = SelectObject(dc, HGDIOBJ(bitmap.0));
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, COLORREF(0x00ffffff));
                let mut rect = RECT { left: pad, top: pad, right: w, bottom: h };
                DrawTextW(dc, wide, &mut rect, DT_LEFT | DT_TOP | DT_SINGLELINE | DT_NOPREFIX);
                let _ = GdiFlush();
                let data = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
                let cover = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 0u8 } else { data[((y * w + x) * 4) as usize + 1] };
                let mut im = RgbaImage::new(w as u32, h as u32);
                for y in 0..h { for x in 0..w {
                    let c = cover(x, y);
                    let mut edge = 0u8;
                    if outline { for dy in -2..=2 { for dx in -2i32..=2 { if dx * dx + dy * dy <= 5 { edge = edge.max(cover(x + dx, y + dy)); } } } }
                    let a = c.max(edge);
                    // 테두리는 검정, 글자는 흰색(색은 인스턴스가 곱한다). 프리멀티가 아닌 값으로 둔다.
                    let v = if a == 0 { 0 } else { ((c as u32 * 255) / a as u32) as u8 };
                    im.put_pixel(x as u32, y as u32, Rgba([v, v, v, a]));
                } }
                out = Some(im);
                SelectObject(dc, old);
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
            }
        }
        SelectObject(dc, old_font);
        let _ = DeleteObject(HGDIOBJ(font.0));
        let _ = DeleteDC(dc);
        crate::crash::note("");
        out
    }
}
