# 협곡 바깥 dll(32번째)의 진입 `tfm2_mod_entry_stable`(RVA 0x13d10) 앞에 코드를 붙여,
# 같은 폴더의 `sr_core_share.dat` 를 LoadLibraryW 하고 내보내기 `sr_core_share_start` 를 부르게 한다.
# (2026-12-03 Claude · 유저 「기존 협곡모드에 덮어씌우면 그대로 작동하게」)
# 이유: 게임 로더는 한 모드 폴더에 .dll 이 둘 이상이면 그 모드를 통째로 거부한다(0.8.0b 로더 0x3a46a70
#   "Multiple native entry modules for this platform; keep exactly one") → sr_core_share 는 .dat 로 넣고 협곡이 직접 올린다.
# 붙인 코드는 실패하면(경로·파일 없음 등) 아무 것도 안 하고 원래 진입으로 간다 = sr_core_share.dat 가 없어도 협곡은 원래대로.
# 동굴 = 마지막 섹션 .sr080b 끝을 0x200 늘린 자리(파일 끝에 덧붙임 · 뒤에 다른 데이터 없음 확인).
# 사용: python -X utf8 sr_embed_share.py <입력 dll> <출력 dll>
import hashlib
import struct
import sys

import pefile
from capstone import CS_ARCH_X86, CS_MODE_64, Cs

ENTRY = 0x13D10
ENTRY_ORIG = bytes.fromhex("5657" "4883ec78" "4889cf")  # push rsi; push rdi; sub rsp,0x78; mov rdi,rcx (9B)
ENTRY_RESUME = ENTRY + 9
IAT = {"GetProcAddress": 0x1A2000, "LoadLibraryW": 0x1A2020, "GetModuleFileNameW": 0x1A2068, "GetModuleHandleExW": 0x1A2088}
GROW = 0x200


def main(src, dst):
    data = bytearray(open(src, "rb").read())
    pe = pefile.PE(data=bytes(data))
    for k, rva in IAT.items():  # IAT 칸 이름 대조
        found = [i for d in pe.DIRECTORY_ENTRY_IMPORT for i in d.imports if i.address - pe.OPTIONAL_HEADER.ImageBase == rva]
        assert found and found[0].name.decode() == k, (k, found)
    exp = {e.name.decode(): e.address for e in pe.DIRECTORY_ENTRY_EXPORT.symbols if e.name}
    assert exp["tfm2_mod_entry_stable"] == ENTRY
    sec = pe.sections[-1]
    assert sec.Name.rstrip(b"\0") == b".sr080b"
    end_raw = sec.PointerToRawData + sec.SizeOfRawData
    assert end_raw == len(data), "섹션 뒤에 다른 데이터(오버레이)가 있음"
    assert bytes(data[pe.get_offset_from_rva(ENTRY):pe.get_offset_from_rva(ENTRY) + 9]) == ENTRY_ORIG
    falign = pe.OPTIONAL_HEADER.FileAlignment
    salign = pe.OPTIONAL_HEADER.SectionAlignment
    cave = sec.VirtualAddress + ((sec.Misc_VirtualSize + 15) & ~15)
    cave_off = sec.PointerToRawData + (cave - sec.VirtualAddress)

    code = bytearray()
    fix = []  # (code 안 rel32 위치, 대상 rva, 명령 끝 기준)
    labels = {}
    jumps = []  # (rel32 위치, 라벨)

    def emit(b):
        code.extend(b)

    def rip(op, target):  # op + rel32(rip 상대 · 명령 끝 = rel32 바로 뒤)
        emit(op)
        fix.append((len(code), target))
        emit(b"\0\0\0\0")

    def jcc(op, label):
        emit(op)
        jumps.append((len(code), label))
        emit(b"\0\0\0\0")

    emit(bytes.fromhex("51535657"))                 # push rcx/rbx/rsi/rdi
    emit(bytes.fromhex("4881ec48040000"))           # sub rsp,0x448 (rsp 16 정렬)
    emit(bytes.fromhex("4c8d442420"))               # lea r8,[rsp+0x20]   ; &h
    rip(bytes.fromhex("488d15"), cave)              # lea rdx,[rip+cave] ; 이 모듈 안 주소
    emit(bytes.fromhex("b906000000"))               # mov ecx,6 (FROM_ADDRESS|UNCHANGED_REFCOUNT)
    rip(bytes.fromhex("ff15"), IAT["GetModuleHandleExW"])
    emit(bytes.fromhex("85c0")); jcc(bytes.fromhex("0f84"), "done")
    emit(bytes.fromhex("488b4c2420"))               # mov rcx,[rsp+0x20]
    emit(bytes.fromhex("488d542430"))               # lea rdx,[rsp+0x30]  ; 버퍼 520 wchar
    emit(bytes.fromhex("41b808020000"))             # mov r8d,0x208
    rip(bytes.fromhex("ff15"), IAT["GetModuleFileNameW"])
    emit(bytes.fromhex("85c0")); jcc(bytes.fromhex("0f84"), "done")
    emit(bytes.fromhex("3d08020000")); jcc(bytes.fromhex("0f83"), "done")  # 잘렸으면 포기
    emit(bytes.fromhex("488d7c2430"))               # lea rdi,[rsp+0x30]
    emit(bytes.fromhex("89c1"))                     # mov ecx,eax
    labels["loop"] = len(code)
    emit(bytes.fromhex("ffc9")); jcc(bytes.fromhex("0f88"), "done")       # dec ecx ; js done
    emit(bytes.fromhex("66833c4f5c"))               # cmp word [rdi+rcx*2],'\\'
    emit(b"\x75"); emit(bytes([(labels["loop"] - (len(code) + 1)) & 0xFF]))  # jne loop
    emit(bytes.fromhex("81f9f5010000")); jcc(bytes.fromhex("0f87"), "done")  # 자리 부족이면 포기
    emit(bytes.fromhex("488d7c4f02"))               # lea rdi,[rdi+rcx*2+2]
    rip(bytes.fromhex("488d35"), "name_w")          # lea rsi,[rip+name_w]
    emit(bytes.fromhex("b912000000"))               # mov ecx,18
    emit(bytes.fromhex("66f3a5"))                   # rep movsw
    emit(bytes.fromhex("488d4c2430"))               # lea rcx,[rsp+0x30]
    rip(bytes.fromhex("ff15"), IAT["LoadLibraryW"])
    emit(bytes.fromhex("4885c0")); jcc(bytes.fromhex("0f84"), "done")
    emit(bytes.fromhex("4889c1"))                   # mov rcx,rax
    rip(bytes.fromhex("488d15"), "name_a")          # lea rdx,[rip+name_a]
    rip(bytes.fromhex("ff15"), IAT["GetProcAddress"])
    emit(bytes.fromhex("4885c0")); jcc(bytes.fromhex("0f84"), "done")
    emit(bytes.fromhex("ffd0"))                     # call rax
    labels["done"] = len(code)
    emit(bytes.fromhex("4881c448040000"))           # add rsp,0x448
    emit(bytes.fromhex("5f5e5b59"))                 # pop rdi/rsi/rbx/rcx
    emit(ENTRY_ORIG)                                # 원래 진입 9바이트
    emit(b"\xe9"); fix.append((len(code), ENTRY_RESUME)); emit(b"\0\0\0\0")
    while len(code) % 8:
        emit(b"\xcc")
    labels["name_w"] = len(code)
    emit("sr_core_share.dat\0".encode("utf-16-le"))
    labels["name_a"] = len(code)
    emit(b"sr_core_share_start\0")

    for pos, tgt in fix:
        t = cave + labels[tgt] if isinstance(tgt, str) else tgt
        struct.pack_into("<i", code, pos, t - (cave + pos + 4))
    for pos, lab in jumps:
        struct.pack_into("<i", code, pos, labels[lab] - (pos + 4))
    assert len(code) <= GROW - 16

    # 섹션 키우기(파일 끝 덧붙임)
    new_vsize = (cave - sec.VirtualAddress) + len(code)
    new_raw = (new_vsize + falign - 1) // falign * falign
    data.extend(b"\0" * (sec.PointerToRawData + new_raw - len(data)))
    data[cave_off:cave_off + len(code)] = code
    hdr = sec.get_file_offset()
    struct.pack_into("<I", data, hdr + 8, new_vsize)        # VirtualSize
    struct.pack_into("<I", data, hdr + 16, new_raw)         # SizeOfRawData
    size_img = (sec.VirtualAddress + new_vsize + salign - 1) // salign * salign
    oh = pe.OPTIONAL_HEADER.get_file_offset()
    struct.pack_into("<I", data, oh + 56, max(size_img, pe.OPTIONAL_HEADER.SizeOfImage))  # SizeOfImage
    # 진입 → 동굴
    eo = pe.get_offset_from_rva(ENTRY)
    j = b"\xe9" + struct.pack("<i", cave - (ENTRY + 5)) + b"\x90" * 4
    data[eo:eo + 9] = j
    # PE 체크섬 다시 계산
    pe2 = pefile.PE(data=bytes(data))
    pe2.OPTIONAL_HEADER.CheckSum = pe2.generate_checksum()
    out = pe2.write()
    open(dst, "wb").write(out)

    md = Cs(CS_ARCH_X86, CS_MODE_64)
    print("cave rva", hex(cave), "len", len(code))
    for i in md.disasm(bytes(out[eo:eo + 9]), ENTRY):
        print(" ", hex(i.address), i.mnemonic, i.op_str)
    co = pefile.PE(data=out).get_offset_from_rva(cave)
    for i in md.disasm(bytes(out[co:co + labels["name_w"]]), cave):
        print(" ", hex(i.address), i.bytes.hex(), i.mnemonic, i.op_str)
    print("strings", out[co + labels["name_w"]:co + len(code)])
    print("size", len(out), "sha256", hashlib.sha256(out).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
