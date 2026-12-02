# -*- coding: utf-8 -*-
# IDA(idat 배치)로 자동 분석 후 모든 함수를 Hex-Rays 로 디컴파일해 한 파일로 쓴다 (2026-12-02 · 협곡 바깥 dll 정적 분석 · 읽기 전용)
# 사용: idat -A -S"ida_dump_all.py <출력.c>" -L<로그> -o<db.i64> <대상.dll>
import idc, idautils, ida_auto, ida_hexrays, ida_funcs, ida_pro, ida_nalt

out = idc.ARGV[1] if len(idc.ARGV) > 1 else 'ida_decomp_all.c'
ida_auto.auto_wait()
base = ida_nalt.get_imagebase()
n = fail = 0
ok_hr = ida_hexrays.init_hexrays_plugin()
with open(out, 'w', encoding='utf-8') as w:
    if not ok_hr:
        w.write('// Hex-Rays 사용 불가\n')
    for ea in idautils.Functions():
        f = ida_funcs.get_func(ea)
        w.write('//==== FUNC %x %s size=%d\n' % (ea - base, idc.get_func_name(ea), f.size() if f else 0))
        try:
            c = ida_hexrays.decompile(ea) if ok_hr else None
            w.write(str(c) if c else '// 디컴파일 실패\n')
            if not c: fail += 1
        except Exception as e:
            w.write('// 디컴파일 실패: %s\n' % e); fail += 1
        w.write('\n')
        n += 1
        if n % 1000 == 0: print('decomp %d fail %d' % (n, fail))
print('done %d fail %d -> %s' % (n, fail, out))
ida_pro.qexit(0)
