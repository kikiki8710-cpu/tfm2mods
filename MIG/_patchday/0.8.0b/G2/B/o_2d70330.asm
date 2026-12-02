2d70330  push     rbp
2d70331  push     r15
2d70333  push     r14
2d70335  push     r13
2d70337  push     r12
2d70339  push     rsi
2d7033a  push     rdi
2d7033b  push     rbx
2d7033c  mov      eax, 0x1e9b8
2d70341  call     0x3f4f100
2d70346  sub      rsp, rax
2d70349  lea      rbp, [rsp + 0x80]
2d70351  movaps   xmmword ptr [rbp + 0x1e920], xmm7
2d70358  movdqa   xmmword ptr [rbp + 0x1e910], xmm6
2d70360  mov      qword ptr [rbp + 0x1e908], 0xfffffffffffffffe
2d7036b  mov      bl, 1
2d7036d  xor      eax, eax
2d7036f  cmp      rax, qword ptr [rdx + 0x18]
2d70373  jno      0x2d705fa
2d70379  mov      rsi, rdx
2d7037c  mov      rdi, qword ptr [rdx + 0x68]
2d70380  mov      qword ptr [rbp + 0x169f0], 0
2d7038b  mov      qword ptr [rbp + 0x169f8], 8
2d70396  lea      rax, [rip + 0x15a26bf]
2d7039d  mov      qword ptr [rbp + 0x16a00], rax
2d703a4  mov      qword ptr [rbp + 0x16a08], 8
2d703af  mov      qword ptr [rbp + 0x16a10], 0
2d703ba  mov      qword ptr [rbp + 0x16a18], 8
2d703c5  movabs   rax, 0x2e0000002e
2d703cf  mov      qword ptr [rbp + 0x16a20], rax
2d703d6  mov      byte ptr [rbp + 0x16a28], 1
2d703dd  mov      word ptr [rbp + 0x16a30], 1
2d703e6  lea      rcx, [rbp + 0xd140]
2d703ed  lea      rdx, [rbp + 0x169f0]
2d703f4  call     0x1aec80
2d703f9  mov      rbx, qword ptr [rbp + 0xd148]
2d70400  mov      r8, qword ptr [rbp + 0xd150]
2d70407  mov      rcx, rdi
2d7040a  mov      rdx, rbx
2d7040d  call     0x1e42f0
2d70412  mov      rdi, rax
2d70415  cmp      qword ptr [rbp + 0xd140], 0
2d7041d  je       0x2d70433
2d7041f  call     qword ptr [rip + 0x127f8fb]
2d70425  mov      rcx, rax
2d70428  xor      edx, edx
2d7042a  mov      r8, rbx
2d7042d  call     qword ptr [rip + 0x127f8e5]
2d70433  test     rdi, rdi
2d70436  je       0x2d705e0
2d7043c  mov      rcx, qword ptr [rdi + 0x230]
2d70443  mov      rax, qword ptr [rdi + 0x238]
2d7044a  call     qword ptr [rax + 0x48]
2d7044d  mov      rdi, rax
2d70450  mov      rax, rdx
2d70453  lea      rcx, [rbp + 0x169f0]
2d7045a  mov      rdx, rdi
2d7045d  call     qword ptr [rax + 0x18]
2d70460  xor      ebx, ebx
2d70462  test     rdi, rdi
2d70465  je       0x2d705fa
2d7046b  movabs   rax, 0xe42c70608f78dc52
2d70475  xor      rax, qword ptr [rbp + 0x169f0]
2d7047c  movabs   rcx, 0xc0e0f5fd9549f5db
2d70486  xor      rcx, qword ptr [rbp + 0x169f8]
2d7048d  or       rcx, rax
2d70490  jne      0x2d705fa
2d70496  mov      rax, qword ptr [rdi + 0x10]
2d7049a  cmp      qword ptr [rax + 0x10], 0
2d7049f  jne      0x2d7093e
2d704a5  mov      qword ptr [rbp + 0x1e8f8], rax
2d704ac  mov      qword ptr [rax + 0x10], 0xffffffffffffffff
2d704b4  mov      rdx, qword ptr [rsi + 0x28]
2d704b8  mov      rbx, qword ptr [rsi + 0x30]
2d704bc  mov      qword ptr [rsp + 0x20], 1
2d704c5  lea      r9, [rip + 0x159f034]
2d704cc  lea      rcx, [rbp + 0xd140]
2d704d3  mov      r8, rbx
2d704d6  call     0x667d0
2d704db  nop      
2d704dc  mov      rax, qword ptr [rbp + 0x1e8f8]
2d704e3  lea      rdi, [rax + 0x18]
2d704e7  mov      rax, qword ptr [rbp + 0xd1a0]
2d704ee  mov      qword ptr [rbp + 0x16a50], rax
2d704f5  movups   xmm0, xmmword ptr [rbp + 0xd190]
2d704fc  movaps   xmmword ptr [rbp + 0x16a40], xmm0
2d70503  movups   xmm0, xmmword ptr [rbp + 0xd180]
2d7050a  movaps   xmmword ptr [rbp + 0x16a30], xmm0
2d70511  movdqu   xmm0, xmmword ptr [rbp + 0xd140]
2d70519  movdqu   xmm1, xmmword ptr [rbp + 0xd150]
2d70521  movdqu   xmm2, xmmword ptr [rbp + 0xd160]
2d70529  movdqu   xmm3, xmmword ptr [rbp + 0xd170]
2d70531  movdqa   xmmword ptr [rbp + 0x16a20], xmm3
2d70539  movdqa   xmmword ptr [rbp + 0x16a10], xmm2
2d70541  movdqa   xmmword ptr [rbp + 0x16a00], xmm1
2d70549  movdqa   xmmword ptr [rbp + 0x169f0], xmm0
2d70551  mov      qword ptr [rbp + 0x16a58], 0
2d7055c  mov      qword ptr [rbp + 0x16a60], rbx
2d70563  mov      word ptr [rbp + 0x16a68], 1
2d7056c  xor      r15d, r15d
2d7056f  lea      rbx, [rbp + 0xd140]
2d70576  lea      r14, [rbp + 0x169f0]
2d7057d  jmp      0x2d70597
2d7057f  nop      
2d70580  mov      rax, qword ptr [rbp + 0xd150]
2d70587  mov      qword ptr [rbp + 0x16a58], rax
2d7058e  test     r15b, 1
2d70592  mov      r15b, 1
2d70595  jne      0x2d705e4
2d70597  cmp      byte ptr [rbp + 0x16a69], 0
2d7059e  jne      0x2d705ed
2d705a0  mov      rcx, rbx
2d705a3  mov      rdx, r14
2d705a6  call     0x2de73a0
2d705ab  nop      
2d705ac  cmp      dword ptr [rbp + 0xd140], 1
2d705b3  je       0x2d70580
2d705b5  cmp      byte ptr [rbp + 0x16a69], 0
2d705bc  jne      0x2d705ed
2d705be  mov      byte ptr [rbp + 0x16a69], 1
2d705c5  cmp      byte ptr [rbp + 0x16a68], 0
2d705cc  jne      0x2d7058e
2d705ce  mov      rax, qword ptr [rbp + 0x16a60]
2d705d5  cmp      rax, qword ptr [rbp + 0x16a58]
2d705dc  jne      0x2d7058e
2d705de  jmp      0x2d705ed
2d705e0  xor      ebx, ebx
2d705e2  jmp      0x2d705fa
2d705e4  cmp      byte ptr [rbp + 0x16a69], 0
2d705eb  je       0x2d7061e
2d705ed  xor      ebx, ebx
2d705ef  mov      rax, qword ptr [rbp + 0x1e8f8]
2d705f6  inc      qword ptr [rax + 0x10]
2d705fa  mov      eax, ebx
2d705fc  movaps   xmm6, xmmword ptr [rbp + 0x1e910]
2d70603  movaps   xmm7, xmmword ptr [rbp + 0x1e920]
2d7060a  add      rsp, 0x1e9b8
2d70611  pop      rbx
2d70612  pop      rdi
2d70613  pop      rsi
2d70614  pop      r12
2d70616  pop      r13
2d70618  pop      r14
2d7061a  pop      r15
2d7061c  pop      rbp
2d7061d  ret      
2d7061e  mov      rbx, qword ptr [rbp + 0x16a38]
2d70625  lea      rcx, [rbp + 0xd140]
2d7062c  lea      rdx, [rbp + 0x169f0]
2d70633  call     0x2de73a0
2d70638  nop      
2d70639  cmp      dword ptr [rbp + 0xd140], 1
2d70640  jne      0x2d70658
2d70642  mov      rcx, qword ptr [rbp + 0xd148]
2d70649  mov      rax, qword ptr [rbp + 0x16a58]
2d70650  sub      rcx, rax
2d70653  add      rbx, rax
2d70656  jmp      0x2d7069b
2d70658  cmp      byte ptr [rbp + 0x16a69], 0
2d7065f  jne      0x2d705ed
2d70661  cmp      byte ptr [rbp + 0x16a68], 1
2d70668  jne      0x2d7067a
2d7066a  mov      rbx, qword ptr [rbp + 0x16a58]
2d70671  mov      rcx, qword ptr [rbp + 0x16a60]
2d70678  jmp      0x2d70691
2d7067a  mov      rbx, qword ptr [rbp + 0x16a58]
2d70681  mov      rcx, qword ptr [rbp + 0x16a60]
2d70688  cmp      rcx, rbx
2d7068b  je       0x2d705ed
2d70691  sub      rcx, rbx
2d70694  add      rbx, qword ptr [rbp + 0x16a38]
2d7069b  test     rcx, rcx
2d7069e  je       0x2d705ed
2d706a4  cmp      rcx, 1
2d706a8  jne      0x2d706c1
2d706aa  movzx    eax, byte ptr [rbx]
2d706ad  cmp      eax, 0x2b
2d706b0  je       0x2d705ed
2d706b6  cmp      eax, 0x2d
2d706b9  je       0x2d705ed
2d706bf  jmp      0x2d706c4
2d706c1  movzx    eax, byte ptr [rbx]
2d706c4  xor      r8d, r8d
2d706c7  cmp      al, 0x2b
2d706c9  sete     r8b
2d706cd  mov      rdx, rcx
2d706d0  sub      rdx, r8
2d706d3  add      rbx, r8
2d706d6  mov      rax, r8
2d706d9  neg      rax
2d706dc  cmp      rdx, 0x11
2d706e0  jae      0x2d7071c
2d706e2  test     rdx, rdx
2d706e5  je       0x2d70763
2d706e7  add      rcx, rax
2d706ea  neg      rcx
2d706ed  xor      eax, eax
2d706ef  xor      edx, edx
2d706f1  movzx    r8d, byte ptr [rbx + rdx]
2d706f6  add      r8d, -0x30
2d706fa  cmp      r8d, 9
2d706fe  ja       0x2d705ed
2d70704  lea      rax, [rax + rax*4]
2d70708  mov      r8d, r8d
2d7070b  lea      rax, [r8 + rax*2]
2d7070f  inc      rdx
2d70712  mov      r8, rcx
2d70715  add      r8, rdx
2d70718  jne      0x2d706f1
2d7071a  jmp      0x2d70765
2d7071c  add      rcx, rax
2d7071f  neg      rcx
2d70722  xor      eax, eax
2d70724  mov      r8d, 0xa
2d7072a  xor      r9d, r9d
2d7072d  mov      rdx, rcx
2d70730  add      rdx, r9
2d70733  je       0x2d70765
2d70735  mul      r8
2d70738  jo       0x2d705ed
2d7073e  movzx    r10d, byte ptr [rbx + r9]
2d70743  add      r10d, -0x30
2d70747  add      rax, r10
2d7074a  setb     dl
2d7074d  cmp      r10d, 9
2d70751  ja       0x2d705ed
2d70757  inc      r9
2d7075a  test     dl, dl
2d7075c  je       0x2d7072d
2d7075e  jmp      0x2d705ed
2d70763  xor      eax, eax
2d70765  mov      qword ptr [rbp + 0x1e888], rax
2d7076c  mov      rbx, qword ptr [rbp + 0x1e8f8]
2d70773  cmp      qword ptr [rbx + 0xf030], 0
2d7077b  je       0x2d705ed
2d70781  mov      qword ptr [rbp + 0x1e8e8], rax
2d70788  lea      rcx, [rbx + 0xf038]
2d7078f  lea      rdx, [rbp + 0x1e888]
2d70796  call     0x1bf050
2d7079b  mov      r8, rax
2d7079e  shr      r8, 0x39
2d707a2  mov      rdx, qword ptr [rbx + 0xf018]
2d707a9  mov      rcx, qword ptr [rbx + 0xf020]
2d707b0  movd     xmm0, r8d
2d707b5  punpcklbw xmm0, xmm0
2d707b9  pshuflw  xmm0, xmm0, 0
2d707be  pshufd   xmm0, xmm0, 0x44
2d707c3  xor      r8d, r8d
2d707c6  pcmpeqd  xmm1, xmm1
2d707ca  and      rax, rcx
2d707cd  movdqu   xmm2, xmmword ptr [rdx + rax]
2d707d2  movdqa   xmm3, xmm2
2d707d6  pcmpeqb  xmm3, xmm0
2d707da  pmovmskb r9d, xmm3
2d707df  test     r9d, r9d
2d707e2  mov      r10, qword ptr [rbp + 0x1e8e8]
2d707e9  je       0x2d7081e
2d707eb  tzcnt    r11d, r9d
2d707f0  add      r11, rax
2d707f3  and      r11, rcx
2d707f6  neg      r11
2d707f9  imul     r11, r11, 0x330
2d70800  cmp      r10, qword ptr [rdx + r11 - 0x330]
2d70808  je       0x2d7083d
2d7080a  lea      r10d, [r9 - 1]
2d7080e  and      r10w, r9w
2d70812  mov      r9d, r10d
2d70815  mov      r10, qword ptr [rbp + 0x1e8e8]
2d7081c  jne      0x2d707eb
2d7081e  pcmpeqb  xmm2, xmm1
2d70822  pmovmskb r9d, xmm2
2d70827  test     r9d, r9d
2d7082a  jne      0x2d705ed
2d70830  add      rax, r8
2d70833  add      rax, 0x10
2d70837  add      r8, 0x10
2d7083b  jmp      0x2d707ca
2d7083d  add      rdx, r11
2d70840  add      rdx, -0x328
2d70847  lea      rcx, [rbp + 0x1e4a0]
2d7084e  call     0x2de5c10
2d70853  nop      
2d70854  mov      bl, 1
2d70856  cmp      byte ptr [rbp + 0x1e7c1], 0
2d7085d  jne      0x2d711b4
2d70863  mov      r8, qword ptr [rbp + 0x1e4d8]
2d7086a  mov      rax, qword ptr [rbp + 0x1e4f0]
2d70871  mov      rcx, qword ptr [rbp + 0x1e4f8]
2d70878  imul     r9, qword ptr [rbp + 0x1e4e0], 0x270
2d70883  mov      rdx, qword ptr [rbp + 0x1e8e8]
2d7088a  test     r9, r9
2d7088d  je       0x2d708a9
2d7088f  add      r9, -0x270
2d70896  cmp      qword ptr [r8 + 0x60], -1
2d7089b  lea      r8, [r8 + 0x270]
2d708a2  jne      0x2d7088a
2d708a4  jmp      0x2d711b4
2d708a9  imul     rcx, rcx, 0x270
2d708b0  test     rcx, rcx
2d708b3  je       0x2d708cf
2d708b5  add      rcx, -0x270
2d708bc  cmp      qword ptr [rax + 0x60], -1
2d708c1  lea      rax, [rax + 0x270]
2d708c8  jne      0x2d708b0
2d708ca  jmp      0x2d711b4
2d708cf  mov      r9, qword ptr [rbp + 0x1e8f8]
2d708d6  mov      rax, qword ptr [r9 + 0xefe8]
2d708dd  mov      rcx, qword ptr [r9 + 0xeff0]
2d708e4  add      rcx, rax
2d708e7  inc      rcx
2d708ea  movdqa   xmm0, xmmword ptr [rax]
2d708ee  pmovmskb r8d, xmm0
2d708f3  not      r8d
2d708f6  mov      r9, qword ptr [r9 + 0xf000]
2d708fd  mov      qword ptr [rbp + 0x169f0], rax
2d70904  add      rax, 0x10
2d70908  mov      qword ptr [rbp + 0x169f8], rax
2d7090f  mov      qword ptr [rbp + 0x16a00], rcx
2d70916  mov      word ptr [rbp + 0x16a08], r8w
2d7091e  mov      qword ptr [rbp + 0x16a10], r9
2d70925  lea      rcx, [rbp + 0x169f0]
2d7092c  call     0x2cd29e0
2d70931  test     rax, rax
2d70934  je       0x2d7094c
2d70936  mov      ebx, dword ptr [rax + 0x90]
2d7093c  jmp      0x2d7094e
2d7093e  lea      rcx, [rip + 0x15a2d23]
2d70945  call     0x3f54b70
2d7094a  ud2      
2d7094c  xor      ebx, ebx
2d7094e  mov      rdx, qword ptr [rbp + 0x1e508]
2d70955  mov      r8, qword ptr [rbp + 0x1e510]
2d7095c  mov      rcx, rdi
2d7095f  mov      r9d, ebx
2d70962  call     0x2275b80
2d70967  nop      
2d70968  lea      rcx, [rbp + 0xbc08]
2d7096f  mov      rdx, rax
2d70972  call     0x34d830
2d70977  nop      
2d70978  mov      rax, qword ptr [rbp + 0x1e8f8]
2d7097f  lea      rdx, [rax + 0xb4e8]
2d70986  lea      rcx, [rbp + 0x1e7c8]
2d7098d  call     0x2ddbc60
2d70992  nop      
2d70993  mov      rax, qword ptr [rbp + 0x1e8f8]
2d7099a  lea      rdx, [rax + 0xb540]
2d709a1  lea      rcx, [rbp + 0x7a58]
2d709a8  call     0x2dd4330
2d709ad  nop      
2d709ae  mov      rdx, qword ptr [rbp + 0x1e508]
2d709b5  mov      r8, qword ptr [rbp + 0x1e510]
2d709bc  mov      rcx, rdi
2d709bf  mov      r9d, ebx
2d709c2  call     0x2273ed0
2d709c7  nop      
2d709c8  lea      rcx, [rbp - 0x40]
2d709cc  mov      rdx, rax
2d709cf  call     0x21cd830
2d709d4  nop      
2d709d5  mov      rcx, qword ptr [rbp + 0x1e8f8]
2d709dc  mov      rax, qword ptr [rcx + 0xf3e0]
2d709e3  cmp      qword ptr [rbp + 0x1e7a0], rax
2d709ea  setne    r13b
2d709ee  sete     r12b
2d709f2  cmp      qword ptr [rbp + 0x1e7a8], rax
2d709f9  sete     r15b
2d709fd  mov      bl, byte ptr [rcx + 0x752]
2d70a03  mov      rdi, qword ptr [rbp + 0x1e7b0]
2d70a0a  lea      rcx, [rbp + 0xd140]
2d70a11  lea      rdx, [rbp + 0xbc08]
2d70a18  call     0x34d830
2d70a1d  nop      
2d70a1e  mov      qword ptr [rbp + 0x169f0], 1
2d70a29  mov      qword ptr [rbp + 0x169f8], 1
2d70a34  lea      rcx, [rbp + 0x16a00]
2d70a3b  lea      rdx, [rbp + 0xd140]
2d70a42  mov      r8d, 0x1538
2d70a48  call     0x3f514b3
2d70a4d  nop      
2d70a4e  mov      ecx, 0x1548
2d70a53  call     0x9226b0
2d70a58  nop      
2d70a59  mov      r14, rax
2d70a5c  mov      byte ptr [rbp + 0x1e8e0], r15b
2d70a63  lea      rdx, [rbp + 0x169f0]
2d70a6a  mov      r8d, 0x1548
2d70a70  mov      rcx, rax
2d70a73  call     0x3f514b3
2d70a78  mov      qword ptr [rbp + 0x1e8b8], r14
2d70a7f  mov      byte ptr [rbp + 0x1e905], 1
2d70a86  lea      rcx, [rbp + 0xd140]
2d70a8d  lea      rdx, [rbp + 0x1e7c8]
2d70a94  call     0x2ddbc60
2d70a99  nop      
2d70a9a  mov      qword ptr [rbp + 0x169f0], 1
2d70aa5  mov      qword ptr [rbp + 0x169f8], 1
2d70ab0  movups   xmm0, xmmword ptr [rbp + 0xd140]
2d70ab7  movdqu   xmm1, xmmword ptr [rbp + 0xd150]
2d70abf  movdqu   xmm2, xmmword ptr [rbp + 0xd160]
2d70ac7  movdqu   xmm3, xmmword ptr [rbp + 0xd170]
2d70acf  movups   xmmword ptr [rbp + 0x16a00], xmm0
2d70ad6  movdqu   xmmword ptr [rbp + 0x16a10], xmm1
2d70ade  movdqu   xmmword ptr [rbp + 0x16a20], xmm2
2d70ae6  movdqu   xmmword ptr [rbp + 0x16a30], xmm3
2d70aee  movdqu   xmm0, xmmword ptr [rbp + 0xd180]
2d70af6  movdqu   xmmword ptr [rbp + 0x16a40], xmm0
2d70afe  mov      rax, qword ptr [rbp + 0xd190]
2d70b05  mov      qword ptr [rbp + 0x16a50], rax
2d70b0c  mov      ecx, 0x68
2d70b11  call     0x9226b0
2d70b16  nop      
2d70b17  mov      r15, rax
2d70b1a  mov      rax, qword ptr [rbp + 0x16a50]
2d70b21  mov      qword ptr [r15 + 0x60], rax
2d70b25  movups   xmm0, xmmword ptr [rbp + 0x16a40]
2d70b2c  movups   xmmword ptr [r15 + 0x50], xmm0
2d70b31  movups   xmm0, xmmword ptr [rbp + 0x16a30]
2d70b38  movups   xmmword ptr [r15 + 0x40], xmm0
2d70b3d  movdqu   xmm0, xmmword ptr [rbp + 0x169f0]
2d70b45  movdqu   xmm1, xmmword ptr [rbp + 0x16a00]
2d70b4d  movdqu   xmm2, xmmword ptr [rbp + 0x16a10]
2d70b55  movdqu   xmm3, xmmword ptr [rbp + 0x16a20]
2d70b5d  movdqu   xmmword ptr [r15 + 0x30], xmm3
2d70b63  movdqu   xmmword ptr [r15 + 0x20], xmm2
2d70b69  movdqu   xmmword ptr [r15 + 0x10], xmm1
2d70b6f  movdqu   xmmword ptr [r15], xmm0
2d70b74  mov      qword ptr [rbp + 0x1e8c8], r15
2d70b7b  mov      byte ptr [rbp + 0x1e904], 1
2d70b82  lea      rcx, [rbp + 0xd140]
2d70b89  lea      rdx, [rbp + 0x7a58]
2d70b90  call     0x2dd4330
2d70b95  nop      
2d70b96  mov      qword ptr [rbp + 0x169f0], 1
2d70ba1  mov      qword ptr [rbp + 0x169f8], 1
2d70bac  lea      rcx, [rbp + 0x16a00]
2d70bb3  lea      rdx, [rbp + 0xd140]
2d70bba  mov      r8d, 0x3040
2d70bc0  call     0x3f514b3
2d70bc5  nop      
2d70bc6  mov      ecx, 0x3050
2d70bcb  call     0x9226b0
2d70bd0  nop      
2d70bd1  mov      byte ptr [rbp + 0x1e901], r12b
2d70bd8  lea      rdx, [rbp + 0x169f0]
2d70bdf  mov      r8d, 0x3050
2d70be5  mov      rcx, rax
2d70be8  mov      r12, rax
2d70beb  call     0x3f514b3
2d70bf0  mov      qword ptr [rbp + 0x1e8f0], r12
2d70bf7  mov      qword ptr [rbp + 0x1e8a0], r12
2d70bfe  mov      byte ptr [rbp + 0x1e902], 1
2d70c05  lea      rcx, [rbp + 0xd140]
2d70c0c  lea      rdx, [rbp - 0x40]
2d70c10  call     0x21cd830
2d70c15  nop      
2d70c16  mov      qword ptr [rbp + 0x169f0], 1
2d70c21  mov      qword ptr [rbp + 0x169f8], 1
2d70c2c  lea      rcx, [rbp + 0x16a00]
2d70c33  lea      rdx, [rbp + 0xd140]
2d70c3a  mov      r8d, 0x7a98
2d70c40  call     0x3f514b3
2d70c45  nop      
2d70c46  mov      ecx, 0x7aa8
2d70c4b  call     0x9226b0
2d70c50  nop      
2d70c51  mov      r12, rax
2d70c54  lea      rdx, [rbp + 0x169f0]
2d70c5b  mov      r8d, 0x7aa8
2d70c61  mov      rcx, rax
2d70c64  call     0x3f514b3
2d70c69  mov      byte ptr [rbp + 0x1e902], 0
2d70c70  mov      qword ptr [rsp + 0x38], r12
2d70c75  mov      rax, qword ptr [rbp + 0x1e8f0]
2d70c7c  mov      qword ptr [rsp + 0x30], rax
2d70c81  mov      qword ptr [rsp + 0x28], r15
2d70c86  mov      qword ptr [rsp + 0x20], r14
2d70c8b  lea      rcx, [rbp + 0x14be0]
2d70c92  mov      edx, ebx
2d70c94  mov      r8, rdi
2d70c97  xor      r9d, r9d
2d70c9a  call     0x19a3370
2d70c9f  nop      
2d70ca0  mov      rax, qword ptr [rbp + 0x1e8f8]
2d70ca7  lea      rdx, [rax + 0xe580]
2d70cae  mov      byte ptr [rbp + 0x1e903], 1
2d70cb5  lea      rcx, [rbp + 0x14be0]
2d70cbc  call     0x19a5b30
2d70cc1  nop      
2d70cc2  lea      rdx, [rbp + 0x1e4d0]
2d70cc9  mov      byte ptr [rbp + 0x1e903], 1
2d70cd0  lea      rcx, [rbp + 0x1e8c8]
2d70cd7  call     0x2016480
2d70cdc  nop      
2d70cdd  mov      rbx, qword ptr [rbp + 0x1e8d0]
2d70ce4  mov      rdi, qword ptr [rbp + 0x1e8d8]
2d70ceb  mov      byte ptr [rbp + 0x1e906], 1
2d70cf2  mov      rcx, rbx
2d70cf5  mov      rdx, rdi
2d70cf8  call     0x2c632c0
2d70cfd  nop      
2d70cfe  mov      dl, byte ptr [rbp + 0x1e8e0]
2d70d04  mov      rax, qword ptr [rbp + 0x1e8f8]
2d70d0b  lea      rcx, [rax + 0xefe8]
2d70d12  mov      qword ptr [rbp + 0x1e898], rcx
2d70d19  or       byte ptr [rbp + 0x1e901], dl
2d70d1f  and      r13b, dl
2d70d22  movzx    ecx, r13b
2d70d26  mov      qword ptr [rbp + 0x1e890], rcx
2d70d2d  imul     rdi, rdi, 0x270
2d70d34  add      rdi, rbx
2d70d37  lea      rcx, [rax + 0xf0a8]
2d70d3e  mov      qword ptr [rbp + 0x1e8e0], rcx
2d70d45  add      rax, 0xf0c8
2d70d4b  mov      qword ptr [rbp + 0x1e8f0], rax
2d70d52  pcmpeqd  xmm6, xmm6
2d70d56  lea      r15, [rbp + 0xd140]
2d70d5d  cmp      rbx, rdi
2d70d60  je       0x2d70eed
2d70d66  mov      rax, qword ptr [rbp + 0x1e8f8]
2d70d6d  cmp      qword ptr [rax + 0xf0c0], 0
2d70d75  je       0x2d71161
2d70d7b  lea      r13, [rbx + 0x270]
2d70d82  lea      r12, [rbx + 0x238]
2d70d89  mov      rcx, qword ptr [rbp + 0x1e8f0]
2d70d90  mov      rdx, r12
2d70d93  call     0x1bf050
2d70d98  mov      r8, rax
2d70d9b  shr      r8, 0x39
2d70d9f  mov      rcx, qword ptr [rbp + 0x1e8f8]
2d70da6  mov      rdx, qword ptr [rcx + 0xf0a8]
2d70dad  mov      rcx, qword ptr [rcx + 0xf0b0]
2d70db4  movd     xmm0, r8d
2d70db9  punpcklbw xmm0, xmm0
2d70dbd  pshuflw  xmm0, xmm0, 0
2d70dc2  pshufd   xmm0, xmm0, 0x44
2d70dc7  xor      r8d, r8d
2d70dca  and      rax, rcx
2d70dcd  movdqu   xmm1, xmmword ptr [rdx + rax]
2d70dd2  movdqa   xmm2, xmm1
2d70dd6  pcmpeqb  xmm2, xmm0
2d70dda  pmovmskb r9d, xmm2
2d70ddf  test     r9d, r9d
2d70de2  je       0x2d70e14
2d70de4  mov      r10, qword ptr [r12]
2d70de8  tzcnt    r11d, r9d
2d70ded  add      r11, rax
2d70df0  and      r11, rcx
2d70df3  neg      r11
2d70df6  imul     r11, r11, 0x7f8
2d70dfd  cmp      r10, qword ptr [rdx + r11 - 0x7f8]
2d70e05  je       0x2d70e33
2d70e07  lea      r11d, [r9 - 1]
2d70e0b  and      r11w, r9w
2d70e0f  mov      r9d, r11d
2d70e12  jne      0x2d70de8
2d70e14  pcmpeqb  xmm1, xmm6
2d70e18  pmovmskb r9d, xmm1
2d70e1d  test     r9d, r9d
2d70e20  jne      0x2d71161
2d70e26  add      rax, r8
2d70e29  add      rax, 0x10
2d70e2d  add      r8, 0x10
2d70e31  jmp      0x2d70dca
2d70e33  add      rdx, r11
2d70e36  add      rdx, -0x7c0
2d70e3d  mov      byte ptr [rbp + 0x1e906], 1
2d70e44  mov      rcx, r15
2d70e47  call     0x33e40
2d70e4c  nop      
2d70e4d  mov      r12, qword ptr [rbp + 0xd148]
2d70e54  mov      r14, qword ptr [rbp + 0xd150]
2d70e5b  mov      rdx, qword ptr [rbx + 8]
2d70e5f  mov      r8, qword ptr [rbx + 0x10]
2d70e63  lea      rcx, [rbp - 0x40]
2d70e67  call     0x1dc1a30
2d70e6c  nop      
2d70e6d  test     rax, rax
2d70e70  je       0x2d71133
2d70e76  mov      qword ptr [rsp + 0x30], rdx
2d70e7b  mov      qword ptr [rsp + 0x28], rax
2d70e80  mov      qword ptr [rsp + 0x20], 0
2d70e89  lea      rcx, [rbp + 0x169f0]
2d70e90  mov      rdx, rbx
2d70e93  mov      r8, r12
2d70e96  mov      r9, r14
2d70e99  call     0x2c26bf0
2d70e9e  nop      
2d70e9f  cmp      dword ptr [rbp + 0x169f0], -1
2d70ea6  je       0x2d71133
2d70eac  mov      r8d, 0x8b8
2d70eb2  lea      rbx, [rbp + 0xb350]
2d70eb9  mov      rcx, rbx
2d70ebc  lea      rdx, [rbp + 0x169f0]
2d70ec3  call     0x3f514b3
2d70ec8  nop      
2d70ec9  lea      rcx, [rbp + 0x14be0]
2d70ed0  mov      rdx, rbx
2d70ed3  call     0x19a5ed0
2d70ed8  nop      
2d70ed9  mov      rcx, r15
2d70edc  call     0x128f0
2d70ee1  mov      rbx, r13
2d70ee4  cmp      rbx, rdi
2d70ee7  jne      0x2d70d66
2d70eed  lea      rdx, [rbp + 0x1e4e8]
2d70ef4  mov      byte ptr [rbp + 0x1e906], 1
2d70efb  lea      rcx, [rbp + 0x1e8a0]
2d70f02  call     0x2016480
2d70f07  nop      
2d70f08  mov      rdi, qword ptr [rbp + 0x1e8a8]
2d70f0f  mov      rbx, qword ptr [rbp + 0x1e8b0]
2d70f16  mov      byte ptr [rbp + 0x1e907], 1
2d70f1d  mov      rcx, rdi
2d70f20  mov      rdx, rbx
2d70f23  call     0x2c632c0
2d70f28  nop      
2d70f29  imul     r12, rbx, 0x270
2d70f30  add      r12, rdi
2d70f33  lea      rbx, [rbp + 0xd140]
2d70f3a  lea      r15, [rbp + 0x169f0]
2d70f41  cmp      rdi, r12
2d70f44  je       0x2d71019
2d70f4a  lea      rdx, [rdi + 0x238]
2d70f51  mov      rcx, qword ptr [rbp + 0x1e8e0]
2d70f58  call     0x971560
2d70f5d  test     rax, rax
2d70f60  je       0x2d7114d
2d70f66  add      rax, 0x30
2d70f6a  mov      byte ptr [rbp + 0x1e907], 1
2d70f71  mov      rcx, rbx
2d70f74  mov      rdx, rax
2d70f77  call     0x33e40
2d70f7c  nop      
2d70f7d  mov      r13, qword ptr [rbp + 0xd148]
2d70f84  mov      r14, qword ptr [rbp + 0xd150]
2d70f8b  mov      rdx, qword ptr [rdi + 8]
2d70f8f  mov      r8, qword ptr [rdi + 0x10]
2d70f93  lea      rcx, [rbp - 0x40]
2d70f97  call     0x1dc1a30
2d70f9c  nop      
2d70f9d  test     rax, rax
2d70fa0  je       0x2d71141
2d70fa6  mov      qword ptr [rsp + 0x30], rdx
2d70fab  mov      qword ptr [rsp + 0x28], rax
2d70fb0  mov      qword ptr [rsp + 0x20], 1
2d70fb9  mov      rcx, r15
2d70fbc  mov      rdx, rdi
2d70fbf  mov      r8, r13
2d70fc2  mov      r9, r14
2d70fc5  call     0x2c26bf0
2d70fca  nop      
2d70fcb  cmp      dword ptr [rbp + 0x169f0], -1
2d70fd2  je       0x2d71141
2d70fd8  mov      r8d, 0x8b8
2d70fde  lea      r14, [rbp + 0xaa98]
2d70fe5  mov      rcx, r14
2d70fe8  mov      rdx, r15
2d70feb  call     0x3f514b3
2d70ff0  nop      
2d70ff1  lea      rcx, [rbp + 0x14be0]
2d70ff8  mov      rdx, r14
2d70ffb  call     0x19a5ed0
2d71000  nop      
2d71001  add      rdi, 0x270
2d71008  mov      rcx, rbx
2d7100b  call     0x128f0
2d71010  cmp      rdi, r12
2d71013  jne      0x2d70f4a
2d71019  mov      rcx, qword ptr [rbp + 0x16720]
2d71020  mov      rax, qword ptr [rbp + 0x16728]
2d71027  mov      rdx, qword ptr [rbp + 0x1e528]
2d7102e  mov      qword ptr [rbp + 0x16a00], rdx
2d71035  movdqu   xmm0, xmmword ptr [rbp + 0x1e518]
2d7103d  movdqa   xmmword ptr [rbp + 0x169f0], xmm0
2d71045  mov      rax, qword ptr [rax + 0x198]
2d7104c  mov      byte ptr [rbp + 0x1e907], 1
2d71053  lea      r8, [rbp + 0x169f0]
2d7105a  xor      edx, edx
2d7105c  call     rax
2d7105e  nop      
2d7105f  mov      rcx, qword ptr [rbp + 0x16720]
2d71066  mov      rax, qword ptr [rbp + 0x16728]
2d7106d  mov      rdx, qword ptr [rbp + 0x1e540]
2d71074  mov      qword ptr [rbp + 0x16a00], rdx
2d7107b  movdqu   xmm0, xmmword ptr [rbp + 0x1e530]
2d71083  movdqa   xmmword ptr [rbp + 0x169f0], xmm0
2d7108b  mov      rax, qword ptr [rax + 0x198]
2d71092  mov      byte ptr [rbp + 0x1e907], 1
2d71099  lea      r8, [rbp + 0x169f0]
2d710a0  mov      edx, 1
2d710a5  call     rax
2d710a7  nop      
2d710a8  mov      rax, qword ptr [rbp + 0x1e8f8]
2d710af  mov      rax, qword ptr [rax + 0x24e0]
2d710b6  test     rax, rax
2d710b9  je       0x2d7114d
2d710bf  mov      rcx, qword ptr [rbp + 0x1e8f8]
2d710c6  mov      rcx, qword ptr [rcx + 0x24d8]
2d710cd  shl      rax, 5
2d710d1  cmp      dword ptr [rcx + rax - 0x20], 7
2d710d6  jne      0x2d7114d
2d710d8  add      rcx, rax
2d710db  mov      rbx, qword ptr [rcx - 0x18]
2d710df  mov      rdi, qword ptr [rcx - 0x10]
2d710e3  mov      qword ptr [rbp + 0x1e8b8], rbx
2d710ea  mov      qword ptr [rbp + 0x1e8c0], rdi
2d710f1  mov      byte ptr [rbp + 0x1e907], 1
2d710f8  lea      rdx, [rbp + 0x1e8b8]
2d710ff  mov      rcx, qword ptr [rbp + 0x1e898]
2d71106  call     0x2c64490
2d7110b  nop      
2d7110c  test     rax, rax
2d7110f  je       0x2d711dd
2d71115  movzx    eax, byte ptr [rax + 0x9e]
2d7111c  lea      rcx, [rip + 0x15a6f49]
2d71123  movsxd   rax, dword ptr [rcx + rax*4]
2d71127  add      rax, rcx
2d7112a  jmp      rax
2d7112c  mov      al, 3
2d7112e  jmp      0x2d711d7
2d71133  lea      rcx, [rbp + 0xd140]
2d7113a  call     0x128f0
2d7113f  jmp      0x2d71161
2d71141  lea      rcx, [rbp + 0xd140]
2d71148  call     0x128f0
2d7114d  mov      byte ptr [rbp + 0x1e906], 1
2d71154  lea      rcx, [rbp + 0x1e8a0]
2d7115b  call     0x3624d0
2d71160  nop      
2d71161  mov      byte ptr [rbp + 0x1e903], 1
2d71168  lea      rcx, [rbp + 0x1e8c8]
2d7116f  call     0x3624d0
2d71174  nop      
2d71175  lea      rcx, [rbp + 0x14be0]
2d7117c  call     0x2ccae90
2d71181  nop      
2d71182  lea      rcx, [rbp - 0x40]
2d71186  call     0x2041a90
2d7118b  nop      
2d7118c  lea      rcx, [rbp + 0x7a58]
2d71193  call     0x2ce6c0
2d71198  nop      
2d71199  lea      rcx, [rbp + 0x1e7c8]
2d711a0  call     0x2cbc10
2d711a5  nop      
2d711a6  lea      rcx, [rbp + 0xbc08]
2d711ad  call     0x298970
2d711b2  xor      ebx, ebx
2d711b4  lea      rcx, [rbp + 0x1e4a0]
2d711bb  call     0xa28cc0
2d711c0  nop      
2d711c1  jmp      0x2d705ef
2d711c6  mov      al, 7
2d711c8  jmp      0x2d711d7
2d711ca  test     rbx, rbx
2d711cd  sete     al
2d711d0  shl      al, 3
2d711d3  jmp      0x2d711d7
2d711d5  mov      al, 5
2d711d7  mov      byte ptr [rbp + 0x169e0], al
2d711dd  mov      rax, qword ptr [rbp + 0x1e8f8]
2d711e4  mov      rax, qword ptr [rax + 0x24e0]
2d711eb  test     rax, rax
2d711ee  je       0x2d71201
2d711f0  dec      rax
2d711f3  mov      rcx, qword ptr [rbp + 0x1e8f8]
2d711fa  mov      qword ptr [rcx + 0x24e0], rax
2d71201  mov      rax, qword ptr [rbp + 0x1e8f8]
2d71208  mov      qword ptr [rax + 0x13d0], rbx
2d7120f  mov      qword ptr [rax + 0x13d8], rdi
2d71216  mov      rcx, qword ptr [rbp + 0x16720]
2d7121d  mov      rdx, qword ptr [rbp + 0x16728]
2d71224  xor      eax, eax
2d71226  cmp      rbx, 1
2d7122a  sete     al
2d7122d  mov      byte ptr [rbp + 0x16a20], 4
2d71234  mov      qword ptr [rbp + 0x169f0], rax
2d7123b  mov      qword ptr [rbp + 0x169f8], rdi
2d71242  mov      qword ptr [rbp + 0x16a00], 1
2d7124d  mov      rax, qword ptr [rbp + 0x1e8e8]
2d71254  mov      qword ptr [rbp + 0x16a08], rax
2d7125b  mov      qword ptr [rbp + 0x16a10], 0
2d71266  mov      rax, qword ptr [rdx + 0x38]
2d7126a  mov      byte ptr [rbp + 0x1e907], 1
2d71271  lea      rdx, [rbp + 0x169f0]
2d71278  call     rax
2d7127a  nop      
2d7127b  movups   xmm7, xmmword ptr [rbp + 0x1e758]
2d71282  movdqu   xmm6, xmmword ptr [rbp + 0x1e7a0]
2d7128a  lea      rdx, [rbp + 0x1e738]
2d71291  mov      byte ptr [rbp + 0x1e907], 1
2d71298  lea      rcx, [rbp + 0x169f0]
2d7129f  call     0x244ddc0
2d712a4  nop      
2d712a5  movups   xmmword ptr [rbp + 0x16a10], xmm7
2d712ac  movups   xmm0, xmmword ptr [rbp + 0x169f0]
2d712b3  movdqu   xmm1, xmmword ptr [rbp + 0x16a00]
2d712bb  movaps   xmmword ptr [rbp + 0xd140], xmm0
2d712c2  movdqa   xmmword ptr [rbp + 0xd150], xmm1
2d712ca  movdqu   xmm0, xmmword ptr [rbp + 0x16a10]
2d712d2  movdqa   xmmword ptr [rbp + 0xd160], xmm0
2d712da  lea      rdx, [rbp + 0x1e768]
2d712e1  movups   xmm7, xmmword ptr [rbp + 0x1e788]
2d712e8  lea      rcx, [rbp + 0x169f0]
2d712ef  call     0x244ddc0
2d712f4  nop      
2d712f5  movups   xmmword ptr [rbp + 0x16a10], xmm7
2d712fc  movups   xmm0, xmmword ptr [rbp + 0x169f0]
2d71303  movups   xmm1, xmmword ptr [rbp + 0x16a00]
2d7130a  movaps   xmmword ptr [rbp + 0x1e850], xmm0
2d71311  movaps   xmmword ptr [rbp + 0x1e860], xmm1
2d71318  movups   xmm0, xmmword ptr [rbp + 0x16a10]
2d7131f  movaps   xmmword ptr [rbp + 0x1e870], xmm0
2d71326  movaps   xmm0, xmmword ptr [rbp + 0xd140]
2d7132d  movaps   xmm1, xmmword ptr [rbp + 0xd150]
2d71334  movaps   xmm2, xmmword ptr [rbp + 0xd160]
2d7133b  movaps   xmmword ptr [rbp + 0x1e820], xmm0
2d71342  movaps   xmmword ptr [rbp + 0x1e830], xmm1
2d71349  movaps   xmmword ptr [rbp + 0x1e840], xmm2
2d71350  mov      rsi, qword ptr [rsi + 0xc0]
2d71357  lea      rdi, [rbp + 0x169f0]
2d7135e  lea      rdx, [rbp + 0x14be0]
2d71365  mov      r8d, 0x1e10
2d7136b  mov      rcx, rdi
2d7136e  call     0x3f514b3
2d71373  mov      rax, qword ptr [rbp + 0x1e890]
2d7137a  mov      qword ptr [rbp + 0x18870], rax
2d71381  movzx    eax, byte ptr [rbp + 0x1e901]
2d71388  mov      byte ptr [rbp + 0x18878], al
2d7138e  movaps   xmm0, xmmword ptr [rbp + 0x1e820]
2d71395  movdqa   xmm1, xmmword ptr [rbp + 0x1e830]
2d7139d  movdqa   xmm2, xmmword ptr [rbp + 0x1e840]
2d713a5  movdqa   xmm3, xmmword ptr [rbp + 0x1e850]
2d713ad  movaps   xmmword ptr [rbp + 0x18800], xmm0
2d713b4  movdqa   xmmword ptr [rbp + 0x18810], xmm1
2d713bc  movdqa   xmmword ptr [rbp + 0x18820], xmm2
2d713c4  movdqa   xmmword ptr [rbp + 0x18830], xmm3
2d713cc  movaps   xmm0, xmmword ptr [rbp + 0x1e860]
2d713d3  movaps   xmmword ptr [rbp + 0x18840], xmm0
2d713da  movdqa   xmm0, xmmword ptr [rbp + 0x1e870]
2d713e2  movdqa   xmmword ptr [rbp + 0x18850], xmm0
2d713ea  movdqa   xmmword ptr [rbp + 0x18860], xmm6
2d713f2  mov      byte ptr [rbp + 0x1e907], 0
2d713f9  mov      rcx, rsi
2d713fc  mov      rdx, rdi
2d713ff  call     0x2da9000
2d71404  nop      
2d71405  mov      byte ptr [rbp + 0x1e906], 0
2d7140c  lea      rcx, [rbp + 0x1e8a0]
2d71413  call     0x3624d0
2d71418  nop      
2d71419  mov      byte ptr [rbp + 0x1e903], 0
2d71420  lea      rcx, [rbp + 0x1e8c8]
2d71427  call     0x3624d0
2d7142c  nop      
2d7142d  lea      rcx, [rbp - 0x40]
2d71431  call     0x2041a90
2d71436  nop      
2d71437  lea      rcx, [rbp + 0x7a58]
2d7143e  call     0x2ce6c0
2d71443  nop      
2d71444  lea      rcx, [rbp + 0x1e7c8]
2d7144b  call     0x2cbc10
2d71450  nop      
2d71451  lea      rcx, [rbp + 0xbc08]
2d71458  call     0x298970
2d7145d  nop      
2d7145e  lea      rcx, [rbp + 0x1e4a0]
2d71465  call     0xa28cc0
2d7146a  nop      
2d7146b  mov      bl, 1
2d7146d  jmp      0x2d705ef
