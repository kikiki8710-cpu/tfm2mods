use crate::mem;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> usize;
    fn VirtualAlloc(address: usize, size: usize, kind: u32, protect: u32) -> usize;
    fn VirtualFree(address: usize, size: usize, kind: u32) -> i32;
    fn VirtualProtect(address: usize, size: usize, kind: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: usize, address: usize, size: usize) -> i32;
}

const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const MEM_RESERVE_COMMIT: u32 = 0x3000;
const MEM_RELEASE: u32 = 0x8000;

pub(crate) fn image_base() -> usize {
    unsafe { GetModuleHandleW(std::ptr::null()) }
}

pub(crate) fn word(address: usize) -> Option<usize> {
    let mut bytes = [0; 8];
    mem::read(address, &mut bytes).then(|| usize::from_le_bytes(bytes))
}

pub(crate) fn matches(address: usize, expected: &[u8]) -> bool {
    let mut actual = vec![0; expected.len()];
    mem::read(address, &mut actual) && actual == expected
}

fn flush(address: usize, size: usize) -> bool {
    unsafe { FlushInstructionCache(GetCurrentProcess(), address, size) != 0 }
}

fn protect(address: usize, size: usize, kind: u32) -> Option<u32> {
    let mut old = 0;
    (unsafe { VirtualProtect(address, size, kind, &mut old) } != 0).then_some(old)
}

pub(crate) const fn indirect_jump(target: usize) -> [u8; 14] {
    let address = target.to_le_bytes();
    [0xff, 0x25, 0, 0, 0, 0, address[0], address[1], address[2], address[3],
        address[4], address[5], address[6], address[7]]
}

pub(crate) struct Branch {
    pub rva: usize,
    pub expected: &'static [u8],
    pub opcode: u8,
    pub stub: Vec<u8>,
}

impl Branch {
    pub fn call(rva: usize, expected: &'static [u8], target: usize) -> Self {
        Self { rva, expected, opcode: 0xe8, stub: indirect_jump(target).to_vec() }
    }
}

fn replace(address: usize, bytes: &[u8]) -> bool {
    let Some(old) = protect(address, bytes.len(), PAGE_EXECUTE_READWRITE) else { return false };
    let written = mem::write(address, bytes);
    let restored = protect(address, bytes.len(), old).is_some();
    let flushed = flush(address, bytes.len());
    written && restored && flushed
}

pub(crate) fn install_branches(base: usize, branches: &[Branch]) -> Result<(), &'static str> {
    if branches.iter().any(|branch| branch.expected.len() < 5
        || !matches(base + branch.rva, branch.expected))
    {
        return Err("native call or branch signature");
    }
    let bytes: usize = branches.iter().map(|branch| branch.stub.len()).sum();
    let page = (0..4096).map(|index| (base + 0x600_0000 + index * 0x10000) & !0xffff)
        .find_map(|address| {
            let page = unsafe { VirtualAlloc(address, bytes, MEM_RESERVE_COMMIT, PAGE_READWRITE) };
            (page != 0).then_some(page)
        }).ok_or("native calls need a nearby code page")?;

    let prepare = || -> Option<Vec<Vec<u8>>> {
        let mut stub = page;
        let mut patches = Vec::with_capacity(branches.len());
        for branch in branches {
            let displacement = i32::try_from(stub as i64 - (base + branch.rva + 5) as i64).ok()?;
            let mut patch = vec![0x90; branch.expected.len()];
            patch[0] = branch.opcode;
            patch[1..5].copy_from_slice(&displacement.to_le_bytes());
            if !mem::write(stub, &branch.stub) { return None }
            patches.push(patch);
            stub += branch.stub.len();
        }
        protect(page, bytes, PAGE_EXECUTE_READ)?;
        flush(page, bytes).then_some(patches)
    };
    let Some(patches) = prepare() else {
        unsafe { VirtualFree(page, 0, MEM_RELEASE) };
        return Err("prepare native call thunks");
    };
    for (index, (branch, patch)) in branches.iter().zip(patches).enumerate() {
        if !replace(base + branch.rva, &patch) {
            let restored = branches[..=index].iter().fold(true, |ok, branch| {
                replace(base + branch.rva, branch.expected) && ok
            });
            if restored { unsafe { VirtualFree(page, 0, MEM_RELEASE) }; }
            return Err("write native call sites");
        }
    }
    Ok(())
}
