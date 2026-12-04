# tfm2_champ_pos_lock — 게임 0.7.4 판 릴리스 zip (2026-12-04)
# 구성 = 직전 0.7.4 zip(release\0.7.4\tfm2_champ_pos_lock.zip)과 같은 엔트리·순서.
#   dll      = build_g074.py 산출물(_tmp\poslock074\target\release) — --sha 앞자리로 고정 확인
#   mod_info = 직전 zip 의 것에서 version·last_updated 문자열만 바꾼다(형식·설명·deps 그대로 · BOM 없음)
#   나머지(override_info·cfg·i18n) = 직전 zip 바이트 그대로
# 옛 zip 은 release\0.7.4\tfm2_champ_pos_lock-<옛 버전>.zip 으로 보관한 뒤 덮어쓴다.
# 사용: python mk_zip_g074.py --ver 0.7.11 --date 2026-12-04 --sha B3EB143C
import argparse, hashlib, json, os, shutil, sys, time, zipfile

BS = chr(92)
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
M = 'tfm2_champ_pos_lock'
REL = os.path.join(REPO, 'release', '0.7.4')
DLL = os.path.join(REPO, '_tmp', 'poslock074', 'target', 'release', M + '.dll')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--ver', required=True)
    ap.add_argument('--date', required=True)
    ap.add_argument('--sha', required=True, help='dll SHA256 앞자리(빌드 결과와 대조)')
    a = ap.parse_args()
    cur = os.path.join(REL, M + '.zip')
    old = zipfile.ZipFile(cur)
    mi_b = old.read(M + '/mod.mod_info')
    mi = json.loads(mi_b.decode('utf-8'))
    ov = mi['version']
    if ov == a.ver:
        sys.exit('FAIL: 현재 zip 이 이미 ' + a.ver + ' — 옛 zip 보관을 다시 하지 않는다')
    dep = mi['dependencies'][0]['version']
    if dep != '>=0.7.4, <0.7.5':
        sys.exit('FAIL: deps 가 0.7.4 가 아님: ' + dep)
    s = mi_b.decode('utf-8')
    s2 = s.replace('"version": "' + ov + '"', '"version": "' + a.ver + '"', 1)
    s2 = s2.replace('"last_updated": "' + mi['last_updated'] + '"', '"last_updated": "' + a.date + '"', 1)
    new_mi = s2.encode('utf-8')
    chk = json.loads(s2)
    diff = sorted(k for k in set(chk) | set(mi) if chk.get(k) != mi.get(k))
    if diff not in (['last_updated', 'version'], ['version']):  # 같은 날 재릴리스면 last_updated 는 그대로
        sys.exit('FAIL: mod_info 바뀐 키 = %r' % diff)
    dll = open(DLL, 'rb').read()
    dsha = hashlib.sha256(dll).hexdigest().upper()
    if not dsha.startswith(a.sha.upper()):
        sys.exit('FAIL: dll sha ' + dsha[:16] + ' != --sha ' + a.sha)
    infos = old.infolist()
    datas = {i.filename: old.read(i.filename) for i in infos}
    old.close()
    keep = os.path.join(REL, M + '-' + ov + '.zip')
    if os.path.exists(keep):
        sys.exit('FAIL: 보관 파일이 이미 있음 ' + keep)
    shutil.copyfile(cur, keep)
    now = time.localtime()[:6]
    tmp = cur + '.tmp'
    with zipfile.ZipFile(tmp, 'w', zipfile.ZIP_DEFLATED) as z:
        for i in infos:
            n = i.filename
            if n.endswith('.dll'):
                zi = zipfile.ZipInfo(n, now); zi.compress_type = zipfile.ZIP_DEFLATED; z.writestr(zi, dll)
            elif n.endswith('mod.mod_info'):
                zi = zipfile.ZipInfo(n, now); zi.compress_type = zipfile.ZIP_DEFLATED; z.writestr(zi, new_mi)
            else:
                zi = zipfile.ZipInfo(n, i.date_time); zi.compress_type = zipfile.ZIP_DEFLATED
                zi.external_attr = i.external_attr; z.writestr(zi, datas[n])
    os.replace(tmp, cur)
    # 검사
    with zipfile.ZipFile(cur) as z:
        assert z.testzip() is None
        names = z.namelist()
        assert names == [i.filename for i in infos], names
        assert all(n.startswith(M + '/') for n in names)
        m2 = z.read(M + '/mod.mod_info')
        assert m2[:1] == b'{', 'BOM 또는 형식 이상'
        j = json.loads(m2.decode('utf-8'))
        assert j['version'] == a.ver and j['dependencies'][0]['version'] == '>=0.7.4, <0.7.5'
        assert hashlib.sha256(z.read(M + '/' + M + '.dll')).hexdigest().upper() == dsha
        allb = b''.join(z.read(n) for n in names)
        pats = (b'jungs', b'kikiki', b'C:' + BS.encode() + b'Users', b'F:' + BS.encode() + b'claude', b'Desktop', b'jungsub')
        bad = [p for p in pats if p in allb]
        for i in z.infolist():
            print('  ', i.filename, i.file_size, hashlib.sha256(z.read(i.filename)).hexdigest()[:12])
    b = open(cur, 'rb').read()
    print('OK:', cur, len(b), 'B sha256', hashlib.sha256(b).hexdigest(), '| 옛 zip 보관', keep, '| 개인 문자열', bad or '없음')
    if bad:
        sys.exit(2)


if __name__ == '__main__':
    main()
