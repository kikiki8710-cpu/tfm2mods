# 창작마당 헤드리스 업로드 (2026-12-08) — TFM2ModUploader.exe 화면 없이 같은 스팀 API(ISteamUGC)로 항목을 고친다.
#
# 쓰는 것: 게임 폴더의 steam_api64.dll + 이 PC 에서 로그인해 돌고 있는 스팀 클라이언트(비밀번호 입력 없음).
# appid = 3009300(SteamAppId 환경 변수). 도는 동안 스팀 프로필에 「팀파매2 플레이 중」으로 잠깐 보일 수 있다.
#
#   python -I ws_headless.py info <published_file_id>
#       읽기만: 제목·태그·키-값 태그·메타데이터·설명 길이를 보여 준다.
#   python -I ws_headless.py update <package_dir> --note "<변경 메모>" [--yes]
#       package_dir = mod.mod_info + mod.workshop_id 가 든 업로드 폴더(업로더가 고르는 그 폴더).
#       업로더처럼 임시 사본(mod.workshop_id·src/·target/·Cargo.* 제외)을 만들어 올린다.
#       바꾸는 것 = 파일 + 변경 메모뿐. 제목·설명·태그·키-값 태그·메타데이터·미리보기·공개 범위는 건드리지 않는다
#       → 업로더처럼 설명이 평문으로 돌아가지 않는다.
#       업로더가 넣는 메타데이터(12-08 실측 · 3849517702) = {"kind":"mod","package_id":<폴더명>,"schema":1,
#       "tfm2_code_files":[<dll 들>],"tfm2_contains_code":true,"tfm2_mod_type":"code","tfm2_platforms":["Windows"]} ·
#       키-값 태그 = tfm2_mod_type=code · tfm2_contains_code=true. 버전은 안 들어간다. 그래서 파일만 바꾸고,
#       패키지의 dll 목록·폴더명이 지금 메타데이터와 다르면(새 dll·이름 변경) 멈춘다 — 그땐 업로더를 쓴다.
#       --retarget [--title <제목>] [--preview <png>] = 다른 모드로 바꿔 올림(메타데이터 재작성 · 12-10).
#       --desc <파일> 을 주면 설명도 같이 바꾼다(12-10 · 파일 = 설명 전체 · [Code Mod Notice] 블록 포함).
#       --yes 없이 돌리면 무엇을 올릴지 보여 주기만 한다(드라이런).
#   python -I ws_headless.py create <package_dir> --title <제목> --desc <설명 전체> --preview <png> [--shot <png>]... --note <메모> [--yes]
#       새 항목(12-10): 업로더와 같은 태그·키-값 태그·메타데이터로 만들고 공개 · mod.workshop_id 를 패키지에 쓴다.
import ctypes, json, os, shutil, sys, tempfile, time

APP_ID = 3009300
BS = chr(92)
GAME = os.path.join('C:' + BS, 'Program Files (x86)', 'Steam', 'steamapps', 'common', 'Teamfight Manager2')
DLL = os.path.join(GAME, 'steam_api64.dll')
SKIP_NAMES = {'mod.workshop_id', 'database_pack.workshop_id', 'Cargo.toml', 'Cargo.lock'}
SKIP_DIRS = {'src', 'target'}
CODE_EXT = ('.dll', '.exe', '.bat')

u8, u32, u64, i32, b_, p_, s_ = (ctypes.c_uint8, ctypes.c_uint32, ctypes.c_uint64, ctypes.c_int32,
                                 ctypes.c_bool, ctypes.c_void_p, ctypes.c_char_p)


class CallbackMsg(ctypes.Structure):
    _fields_ = [('user', i32), ('callback', i32), ('param', p_), ('size', i32)]


class QueryCompleted(ctypes.Structure):  # SteamUGCQueryCompleted_t (3401)
    _fields_ = [('handle', u64), ('result', i32), ('returned', u32), ('total', u32), ('cached', b_),
                ('cursor', ctypes.c_char * 256)]


class SubmitResult(ctypes.Structure):  # SubmitItemUpdateResult_t (3404)
    _fields_ = [('result', i32), ('needs_legal', b_), ('file_id', u64)]


class CreateResult(ctypes.Structure):  # CreateItemResult_t (3403)
    _fields_ = [('result', i32), ('file_id', u64), ('needs_legal', b_)]


class ParamStrings(ctypes.Structure):  # SteamParamStringArray_t
    _fields_ = [('strings', ctypes.POINTER(s_)), ('num', i32)]


class Steam:
    def __init__(self):
        os.environ['SteamAppId'] = str(APP_ID)
        os.environ['SteamGameId'] = str(APP_ID)
        d = ctypes.CDLL(DLL)
        self.d = d

        def f(name, res, *args):
            fn = getattr(d, name)
            fn.restype, fn.argtypes = res, list(args)
            return fn
        self.f = f
        f('SteamAPI_ManualDispatch_Init', None)()
        err = ctypes.create_string_buffer(1024)
        versions = b'STEAMUGC_INTERFACE_VERSION018\0SteamUtils010\0SteamUser023\0\0'
        rc = f('SteamInternal_SteamAPI_Init', i32, s_, p_)(versions, ctypes.addressof(err))
        if rc != 0:
            sys.exit('스팀 초기화 실패 rc=%d %s (스팀 클라이언트가 켜져 있고 로그인돼 있는지)' % (rc, err.value.decode('utf-8', 'replace')))
        self.pipe = f('SteamAPI_GetHSteamPipe', i32)()
        self.ugc = f('SteamAPI_SteamUGC_v018', p_)()
        self.utils = f('SteamAPI_SteamUtils_v010', p_)()
        if not self.ugc or not self.utils:
            sys.exit('ISteamUGC/ISteamUtils 를 얻지 못함')
        self._run_frame = f('SteamAPI_ManualDispatch_RunFrame', None, i32)
        self._next = f('SteamAPI_ManualDispatch_GetNextCallback', b_, i32, ctypes.POINTER(CallbackMsg))
        self._free = f('SteamAPI_ManualDispatch_FreeLastCallback', None, i32)
        self._completed = f('SteamAPI_ISteamUtils_IsAPICallCompleted', b_, p_, u64, ctypes.POINTER(b_))
        self._result = f('SteamAPI_ISteamUtils_GetAPICallResult', b_, p_, u64, p_, i32, i32, ctypes.POINTER(b_))

    def pump(self):
        self._run_frame(self.pipe)
        msg = CallbackMsg()
        while self._next(self.pipe, ctypes.byref(msg)):
            self._free(self.pipe)

    def wait(self, call, struct, callback_id, timeout=600, progress=None):
        if call == 0:
            sys.exit('스팀 API 호출이 시작되지 않음(k_uAPICallInvalid)')
        failed = b_(False)
        end = time.time() + timeout
        while time.time() < end:
            self.pump()
            if self._completed(self.utils, call, ctypes.byref(failed)):
                out = struct()
                ok = self._result(self.utils, call, ctypes.addressof(out), ctypes.sizeof(out), callback_id, ctypes.byref(failed))
                if not ok or failed.value:
                    sys.exit('스팀 API 결과를 읽지 못함(failed=%s)' % failed.value)
                return out
            if progress:
                progress()
            time.sleep(0.2)
        sys.exit('스팀 API 응답 시간 초과(%ds)' % timeout)

    def shutdown(self):
        self.f('SteamAPI_Shutdown', None)()


def query(st, file_id):
    f = st.f
    ids = (u64 * 1)(file_id)
    h = f('SteamAPI_ISteamUGC_CreateQueryUGCDetailsRequest', u64, p_, ctypes.POINTER(u64), u32)(st.ugc, ids, 1)
    for name in ('SetReturnKeyValueTags', 'SetReturnMetadata', 'SetReturnLongDescription'):
        f('SteamAPI_ISteamUGC_' + name, b_, p_, u64, b_)(st.ugc, h, True)
    call = f('SteamAPI_ISteamUGC_SendQueryUGCRequest', u64, p_, u64)(st.ugc, h)
    res = st.wait(call, QueryCompleted, 3401)
    if res.result != 1 or res.returned < 1:
        sys.exit('조회 실패 EResult=%d returned=%d' % (res.result, res.returned))
    kv = []
    n = f('SteamAPI_ISteamUGC_GetQueryUGCNumKeyValueTags', u32, p_, u64, u32)(st.ugc, h, 0)
    get_kv = f('SteamAPI_ISteamUGC_GetQueryUGCKeyValueTag', b_, p_, u64, u32, u32, p_, u32, p_, u32)
    for i in range(n):
        k, v = ctypes.create_string_buffer(256), ctypes.create_string_buffer(256)
        if get_kv(st.ugc, h, 0, i, ctypes.addressof(k), 256, ctypes.addressof(v), 256):
            kv.append((k.value.decode('utf-8', 'replace'), v.value.decode('utf-8', 'replace')))
    meta = ctypes.create_string_buffer(5000)
    f('SteamAPI_ISteamUGC_GetQueryUGCMetadata', b_, p_, u64, u32, p_, u32)(st.ugc, h, 0, ctypes.addressof(meta), 5000)
    tags = []
    nt = f('SteamAPI_ISteamUGC_GetQueryUGCNumTags', u32, p_, u64, u32)(st.ugc, h, 0)
    get_tag = f('SteamAPI_ISteamUGC_GetQueryUGCTag', b_, p_, u64, u32, u32, p_, u32)
    for i in range(nt):
        t = ctypes.create_string_buffer(256)
        if get_tag(st.ugc, h, 0, i, ctypes.addressof(t), 256):
            tags.append(t.value.decode('utf-8', 'replace'))
    f('SteamAPI_ISteamUGC_ReleaseQueryUGCRequest', b_, p_, u64)(st.ugc, h)
    return {'kv': kv, 'metadata': meta.value.decode('utf-8', 'replace'), 'tags': tags}


def stage(package):
    tmp = tempfile.mkdtemp(prefix='ws_headless_')
    out = os.path.join(tmp, os.path.basename(os.path.normpath(package)))
    files = []
    for dp, dn, fn in os.walk(package):
        dn[:] = [x for x in dn if not (os.path.normpath(dp) == os.path.normpath(package) and x in SKIP_DIRS)]
        for name in fn:
            if name in SKIP_NAMES:
                continue
            src = os.path.join(dp, name)
            if os.path.islink(src):
                sys.exit('링크 파일은 올리지 않음: ' + src)
            rel = os.path.relpath(src, package)
            dst = os.path.join(out, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            if rel == 'mod.mod_info':
                write_mod_info(src, dst, os.path.basename(os.path.normpath(package)))
            else:
                shutil.copyfile(src, dst)
            files.append((rel, os.path.getsize(dst)))
    return tmp, out, sorted(files)


def write_mod_info(src, dst, package_id):
    # ★12-08 사고: 창작마당 설치본은 파일이 <published_file_id>\ 바로 아래에 깔린다. 게임은 mod.mod_info 의 mod_id 가
    # 없으면 그 폴더 이름(숫자 id)을 모드 id 로 보고, dll 이 등록한 id 와 다르면
    # 「DLL registered mod_id '<id>' but asset path belongs to '<숫자>'」 로 모드를 안 켠다.
    # 공식 업로더는 올릴 때 mod_id(= 폴더명)를 넣어 mod.mod_info 를 다시 쓴다 → 여기서도 똑같이 넣는다(BOM 없는 UTF-8).
    raw = open(src, 'rb').read()
    if raw.startswith(b'\xef\xbb\xbf'):
        sys.exit('mod.mod_info 에 BOM — 게임 파서가 실패한다: ' + src)
    info = json.loads(raw.decode('utf-8'))
    have = info.get('mod_id')
    if have is not None and have != package_id:
        sys.exit('mod.mod_info 의 mod_id %r 가 폴더명 %r 과 다름' % (have, package_id))
    info['mod_id'] = package_id
    open(dst, 'wb').write(json.dumps(info, ensure_ascii=False, indent=2).encode('utf-8'))


def code_meta(package_id, files):
    # 업로더가 넣는 메타데이터와 같은 모양(정렬·공백 없음 · 12-08 실측)
    dlls = sorted(rel.replace(BS, '/') for rel, _ in files if rel.lower().endswith(CODE_EXT))
    meta = {'kind': 'mod', 'package_id': package_id, 'schema': 1, 'tfm2_code_files': dlls,
            'tfm2_contains_code': True, 'tfm2_mod_type': 'code', 'tfm2_platforms': ['Windows']}
    return dlls, json.dumps(meta, sort_keys=True, separators=(',', ':'), ensure_ascii=False)


def create(args):
    # 새 항목 만들기(12-10 · tfm2_mod_manager 첫 공개). 업로더가 만드는 항목과 같게: 태그 Mod · 키-값 태그
    # tfm2_mod_type=code·tfm2_contains_code=true · 메타데이터 code_meta · 공개. 만든 뒤 mod.workshop_id 를 패키지에 쓴다.
    #   create <package_dir> --title <제목> --desc <설명 전체 파일> --preview <png> [--shot <png>]... --note <메모> [--yes]
    package = os.path.abspath(args[0])
    opt = lambda k: args[args.index(k) + 1] if k in args else None
    title, desc_file, preview, note = opt('--title'), opt('--desc'), opt('--preview'), opt('--note')
    shots = [os.path.abspath(args[i + 1]) for i, a in enumerate(args) if a == '--shot']
    if not (title and desc_file and preview and note):
        sys.exit('--title · --desc · --preview · --note 모두 필요')
    if os.path.exists(os.path.join(package, 'mod.workshop_id')):
        sys.exit('이미 mod.workshop_id 가 있음 — update 를 쓸 것')
    desc = open(desc_file, 'rb').read().decode('utf-8')
    if len(desc) > 8000 or '[Code Mod Notice]' not in desc:
        sys.exit('설명이 8000자 초과이거나 [Code Mod Notice] 블록이 없음')
    preview = os.path.abspath(preview)
    for p in [preview] + shots:
        if not os.path.isfile(p) or os.path.getsize(p) > 1000000:
            sys.exit('그림이 없거나 1MB 초과: ' + p)
    package_id = os.path.basename(os.path.normpath(package))
    tmp, content, files = stage(package)
    dlls, meta = code_meta(package_id, files)
    print('새 항목 ·', title, '· 패키지', package_id)
    print('올릴 파일', len(files), files)
    print('메타데이터', meta)
    print('설명', len(desc), '자 · 미리보기', preview, '· 스크린샷', shots, '· 변경 메모', note)
    if not go_flag(args):
        print('드라이런 — 만들려면 --yes')
        shutil.rmtree(tmp, ignore_errors=True)
        return
    st = Steam()
    try:
        f = st.f
        call = f('SteamAPI_ISteamUGC_CreateItem', u64, p_, u32, i32)(st.ugc, APP_ID, 0)  # 0 = k_EWorkshopFileTypeCommunity
        cr = st.wait(call, CreateResult, 3403)
        print('CreateItem EResult', cr.result, '· 항목', cr.file_id, '· 약관 동의 필요' if cr.needs_legal else '')
        if cr.result != 1 or not cr.file_id:
            sys.exit(1)
        file_id = cr.file_id
        # 먼저 패키지에 id 를 적어 둔다(업로드가 실패해도 다음엔 update 로 이어 가게)
        open(os.path.join(package, 'mod.workshop_id'), 'wb').write(
            json.dumps({'published_file_id': file_id}, indent=2).encode('utf-8'))
        h = f('SteamAPI_ISteamUGC_StartItemUpdate', u64, p_, u32, u64)(st.ugc, APP_ID, file_id)
        if not f('SteamAPI_ISteamUGC_SetItemTitle', b_, p_, u64, s_)(st.ugc, h, title.encode('utf-8')):
            sys.exit('SetItemTitle 실패')
        if not f('SteamAPI_ISteamUGC_SetItemDescription', b_, p_, u64, s_)(st.ugc, h, desc.encode('utf-8')):
            sys.exit('SetItemDescription 실패')
        if not f('SteamAPI_ISteamUGC_SetItemContent', b_, p_, u64, s_)(st.ugc, h, content.encode('utf-8')):
            sys.exit('SetItemContent 실패')
        if not f('SteamAPI_ISteamUGC_SetItemPreview', b_, p_, u64, s_)(st.ugc, h, preview.encode('utf-8')):
            sys.exit('SetItemPreview 실패')
        if not f('SteamAPI_ISteamUGC_SetItemMetadata', b_, p_, u64, s_)(st.ugc, h, meta.encode('utf-8')):
            sys.exit('SetItemMetadata 실패')
        tags = (s_ * 1)(b'Mod')
        arr = ParamStrings(tags, 1)
        if not f('SteamAPI_ISteamUGC_SetItemTags', b_, p_, u64, ctypes.POINTER(ParamStrings))(st.ugc, h, ctypes.byref(arr)):
            sys.exit('SetItemTags 실패')
        add_kv = f('SteamAPI_ISteamUGC_AddItemKeyValueTag', b_, p_, u64, s_, s_)
        for k, v in (('tfm2_mod_type', 'code'), ('tfm2_contains_code', 'true')):
            if not add_kv(st.ugc, h, k.encode(), v.encode()):
                sys.exit('AddItemKeyValueTag 실패: ' + k)
        add_prev = f('SteamAPI_ISteamUGC_AddItemPreviewFile', b_, p_, u64, s_, i32)
        for p in shots:
            if not add_prev(st.ugc, h, p.encode('utf-8'), 0):  # 0 = k_EItemPreviewType_Image
                sys.exit('AddItemPreviewFile 실패: ' + p)
        if not f('SteamAPI_ISteamUGC_SetItemVisibility', b_, p_, u64, i32)(st.ugc, h, 0):  # 0 = 공개
            sys.exit('SetItemVisibility 실패')
        call = f('SteamAPI_ISteamUGC_SubmitItemUpdate', u64, p_, u64, s_)(st.ugc, h, note.encode('utf-8'))
        res = st.wait(call, SubmitResult, 3404, timeout=900)
        print('결과 EResult', res.result, '· 약관 동의 필요' if res.needs_legal else '', '· 항목', file_id)
        if res.result != 1:
            sys.exit(1)
        after = query(st, file_id)
        print('올린 뒤', json.dumps(after, ensure_ascii=False))
    finally:
        st.shutdown()
        shutil.rmtree(tmp, ignore_errors=True)


def go_flag(args):
    return '--yes' in args


def main():
    if len(sys.argv) >= 3 and sys.argv[1] == 'create':
        return create(sys.argv[2:])
    if len(sys.argv) < 3 or sys.argv[1] not in ('info', 'update'):
        sys.exit(__doc__ or '사용법은 파일 머리말')
    if sys.argv[1] == 'info':
        st = Steam()
        try:
            print(json.dumps(query(st, int(sys.argv[2])), ensure_ascii=False, indent=2))
        finally:
            st.shutdown()
        return
    package = os.path.abspath(sys.argv[2])
    args = sys.argv[3:]
    note = args[args.index('--note') + 1] if '--note' in args else sys.exit('--note "<변경 메모>" 필요')
    go = '--yes' in args
    # --desc <파일> (12-10): 설명도 같은 업데이트에서 바꾼다(SetItemDescription). 파일 = 붙일 설명 전체
    # (BBCode + 업로더가 붙인 [Code Mod Notice] 블록까지 · 상한 8000자). 없으면 설명은 그대로.
    desc = None
    # --retarget (12-10): 항목에 다른 모드(package_id·코드 파일이 다른 패키지)를 올린다. 메타데이터를 패키지에 맞춰
    # 다시 쓴다(키 순서·형식 = 업로더와 같게 정렬·공백 없음). --title <제목> · --preview <png> 도 함께 쓸 수 있다.
    retarget = '--retarget' in args
    title = args[args.index('--title') + 1] if '--title' in args else None
    preview = os.path.abspath(args[args.index('--preview') + 1]) if '--preview' in args else None
    if preview and (not os.path.isfile(preview) or os.path.getsize(preview) > 1000000):
        sys.exit('미리보기 파일이 없거나 1MB 초과: %s' % preview)
    if '--desc' in args:
        desc = open(args[args.index('--desc') + 1], 'rb').read().decode('utf-8')
        if len(desc) > 8000 or '[Code Mod Notice]' not in desc:
            sys.exit('설명 파일이 8000자 초과이거나 [Code Mod Notice] 블록이 없음')
    info = json.loads(open(os.path.join(package, 'mod.mod_info'), 'rb').read().decode('utf-8'))
    file_id = int(json.loads(open(os.path.join(package, 'mod.workshop_id'), 'rb').read().decode('utf-8'))['published_file_id'])
    tmp, content, files = stage(package)
    print('항목', file_id, '·', info.get('name'), info.get('version'))
    print('올릴 파일', len(files), files)
    print('변경 메모', note)
    print('설명', '그대로' if desc is None else '바꿈 %d자' % len(desc))
    print('제목', '그대로' if title is None else title, '· 미리보기', '그대로' if preview is None else preview)
    st = Steam()
    try:
        before = query(st, file_id)
        print('지금 키-값 태그', before['kv'])
        print('지금 메타데이터', before['metadata'][:300])
        print('지금 태그', before['tags'])
        meta = json.loads(before['metadata'] or '{}')
        # 업로더의 tfm2_code_files = .dll·.exe·.bat (12-10 실측: VR = dll+exe+bat 2개 · 전투 재생기 = exe 2개)
        dlls = sorted(rel.replace(BS, '/') for rel, _ in files if rel.lower().endswith(CODE_EXT))
        expect_id = os.path.basename(os.path.normpath(package))
        new_meta = None
        if retarget:
            new_meta = dict(meta, package_id=expect_id, tfm2_code_files=dlls)
            new_meta = json.dumps(new_meta, sort_keys=True, separators=(',', ':'), ensure_ascii=False)
            print('메타데이터 바꿈 →', new_meta)
        elif meta.get('package_id') != expect_id or sorted(meta.get('tfm2_code_files') or []) != dlls:
            sys.exit('메타데이터가 패키지와 다름(package_id %r vs %r · dll %r vs %r) — 업로더로 올릴 것'
                     % (meta.get('package_id'), expect_id, meta.get('tfm2_code_files'), dlls))
        if not retarget:
            print('메타데이터 일치(package_id·dll 목록) — 파일과 변경 메모만 바꾼다')
        if not go:
            print('드라이런 — 올리려면 --yes')
            return
        f = st.f
        h = f('SteamAPI_ISteamUGC_StartItemUpdate', u64, p_, u32, u64)(st.ugc, APP_ID, file_id)
        if not f('SteamAPI_ISteamUGC_SetItemContent', b_, p_, u64, s_)(st.ugc, h, content.encode('utf-8')):
            sys.exit('SetItemContent 실패')
        if desc is not None and not f('SteamAPI_ISteamUGC_SetItemDescription', b_, p_, u64, s_)(st.ugc, h, desc.encode('utf-8')):
            sys.exit('SetItemDescription 실패')
        if title is not None and not f('SteamAPI_ISteamUGC_SetItemTitle', b_, p_, u64, s_)(st.ugc, h, title.encode('utf-8')):
            sys.exit('SetItemTitle 실패')
        if new_meta is not None and not f('SteamAPI_ISteamUGC_SetItemMetadata', b_, p_, u64, s_)(st.ugc, h, new_meta.encode('utf-8')):
            sys.exit('SetItemMetadata 실패')
        if preview is not None and not f('SteamAPI_ISteamUGC_SetItemPreview', b_, p_, u64, s_)(st.ugc, h, preview.encode('utf-8')):
            sys.exit('SetItemPreview 실패')
        call = f('SteamAPI_ISteamUGC_SubmitItemUpdate', u64, p_, u64, s_)(st.ugc, h, note.encode('utf-8'))
        prog = f('SteamAPI_ISteamUGC_GetItemUpdateProgress', i32, p_, u64, ctypes.POINTER(u64), ctypes.POINTER(u64))
        last = [None]

        def show():
            a, b = u64(0), u64(0)
            s = prog(st.ugc, h, ctypes.byref(a), ctypes.byref(b))
            if (s, a.value, b.value) != last[0]:
                last[0] = (s, a.value, b.value)
                print('  진행 상태', s, a.value, '/', b.value)
        res = st.wait(call, SubmitResult, 3404, timeout=900, progress=show)
        print('결과 EResult', res.result, '· 약관 동의 필요' if res.needs_legal else '', '· 항목', res.file_id)
        if res.result != 1:
            sys.exit(1)
        after = query(st, file_id)
        print('올린 뒤 키-값 태그', after['kv'])
        print('올린 뒤 메타데이터', after['metadata'][:300])
    finally:
        st.shutdown()
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == '__main__':
    main()
