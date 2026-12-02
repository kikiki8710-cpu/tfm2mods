23fd640  push     rbp
23fd641  push     r15
23fd643  push     r14
23fd645  push     r12
23fd647  push     rsi
23fd648  push     rdi
23fd649  push     rbx
23fd64a  mov      eax, 0x3dd0
23fd64f  call     0x448fcd0
23fd654  sub      rsp, rax
23fd657  lea      rbp, [rsp + 0x80]
23fd65f  mov      qword ptr [rbp + 0x3d48], 0xfffffffffffffffe
23fd66a  mov      al, 1
23fd66c  xor      ecx, ecx
23fd66e  cmp      rcx, qword ptr [rdx + 0x18]
23fd672  jno      0x23fd8fa
23fd678  mov      rsi, rdx
23fd67b  mov      rdi, qword ptr [rdx + 0x68]
23fd67f  mov      qword ptr [rbp + 0x1e40], 0
23fd68a  mov      qword ptr [rbp + 0x1e48], 8
23fd695  lea      rax, [rip + 0x2486954]
23fd69c  mov      qword ptr [rbp + 0x1e50], rax
23fd6a3  mov      qword ptr [rbp + 0x1e58], 8
23fd6ae  mov      qword ptr [rbp + 0x1e60], 0
23fd6b9  mov      qword ptr [rbp + 0x1e68], 8
23fd6c4  movabs   rax, 0x2e0000002e
23fd6ce  mov      qword ptr [rbp + 0x1e70], rax
23fd6d5  mov      byte ptr [rbp + 0x1e78], 1
23fd6dc  mov      word ptr [rbp + 0x1e80], 1
23fd6e5  lea      rcx, [rbp + 0x3cd8]
23fd6ec  lea      rdx, [rbp + 0x1e40]
23fd6f3  call     0x1af5a0
23fd6f8  mov      rbx, qword ptr [rbp + 0x3ce0]
23fd6ff  mov      r8, qword ptr [rbp + 0x3ce8]
23fd706  mov      rcx, rdi
23fd709  mov      rdx, rbx
23fd70c  call     0x1c4310
23fd711  mov      rdi, rax
23fd714  cmp      qword ptr [rbp + 0x3cd8], 0
23fd71c  je       0x23fd732
23fd71e  call     qword ptr [rip + 0x21c75fc]
23fd724  mov      rcx, rax
23fd727  xor      edx, edx
23fd729  mov      r8, rbx
23fd72c  call     qword ptr [rip + 0x21c75e6]
23fd732  test     rdi, rdi
23fd735  je       0x23fd8e0
23fd73b  mov      rcx, qword ptr [rdi + 0x230]
23fd742  mov      rax, qword ptr [rdi + 0x238]
23fd749  call     qword ptr [rax + 0x48]
23fd74c  mov      rdi, rax
23fd74f  mov      rax, rdx
23fd752  lea      rcx, [rbp + 0x1e40]
23fd759  mov      rdx, rdi
23fd75c  call     qword ptr [rax + 0x18]
23fd75f  xor      eax, eax
23fd761  test     rdi, rdi
23fd764  je       0x23fd8fa
23fd76a  movabs   rcx, 0x8699193be2393edc
23fd774  xor      rcx, qword ptr [rbp + 0x1e40]
23fd77b  movabs   rdx, 0xb1f13b82ecfb9f6a
23fd785  xor      rdx, qword ptr [rbp + 0x1e48]
23fd78c  or       rdx, rcx
23fd78f  jne      0x23fd8fa
23fd795  mov      rax, qword ptr [rdi + 0x18]
23fd799  cmp      qword ptr [rax + 0x10], 0
23fd79e  jne      0x23fdcab
23fd7a4  mov      qword ptr [rbp + 0x3d40], rax
23fd7ab  mov      qword ptr [rax + 0x10], 0xffffffffffffffff
23fd7b3  mov      rdx, qword ptr [rsi + 0x28]
23fd7b7  mov      rbx, qword ptr [rsi + 0x30]
23fd7bb  mov      qword ptr [rsp + 0x20], 1
23fd7c4  lea      r9, [rip + 0x2475c71]
23fd7cb  lea      rcx, [rbp + 0x3cd8]
23fd7d2  mov      r8, rbx
23fd7d5  call     0x667d0
23fd7da  nop      
23fd7db  mov      rax, qword ptr [rbp + 0x3d40]
23fd7e2  lea      rdi, [rax + 0x18]
23fd7e6  mov      rax, qword ptr [rbp + 0x3d38]
23fd7ed  mov      qword ptr [rbp + 0x1ea0], rax
23fd7f4  movups   xmm0, xmmword ptr [rbp + 0x3d28]
23fd7fb  movaps   xmmword ptr [rbp + 0x1e90], xmm0
23fd802  movups   xmm0, xmmword ptr [rbp + 0x3d18]
23fd809  movaps   xmmword ptr [rbp + 0x1e80], xmm0
23fd810  movdqu   xmm0, xmmword ptr [rbp + 0x3cd8]
23fd818  movdqu   xmm1, xmmword ptr [rbp + 0x3ce8]
23fd820  movdqu   xmm2, xmmword ptr [rbp + 0x3cf8]
23fd828  movdqu   xmm3, xmmword ptr [rbp + 0x3d08]
23fd830  movdqa   xmmword ptr [rbp + 0x1e70], xmm3
23fd838  movdqa   xmmword ptr [rbp + 0x1e60], xmm2
23fd840  movdqa   xmmword ptr [rbp + 0x1e50], xmm1
23fd848  movdqa   xmmword ptr [rbp + 0x1e40], xmm0
23fd850  mov      qword ptr [rbp + 0x1ea8], 0
23fd85b  mov      qword ptr [rbp + 0x1eb0], rbx
23fd862  mov      word ptr [rbp + 0x1eb8], 1
23fd86b  xor      r15d, r15d
23fd86e  lea      rbx, [rbp + 0x3cd8]
23fd875  lea      r14, [rbp + 0x1e40]
23fd87c  jmp      0x23fd897
23fd87e  nop      
23fd880  mov      rax, qword ptr [rbp + 0x3ce8]
23fd887  mov      qword ptr [rbp + 0x1ea8], rax
23fd88e  test     r15b, 1
23fd892  mov      r15b, 1
23fd895  jne      0x23fd8e4
23fd897  cmp      byte ptr [rbp + 0x1eb9], 0
23fd89e  jne      0x23fd8ed
23fd8a0  mov      rcx, rbx
23fd8a3  mov      rdx, r14
23fd8a6  call     0x24cfb90
23fd8ab  nop      
23fd8ac  cmp      dword ptr [rbp + 0x3cd8], 1
23fd8b3  je       0x23fd880
23fd8b5  cmp      byte ptr [rbp + 0x1eb9], 0
23fd8bc  jne      0x23fd8ed
23fd8be  mov      byte ptr [rbp + 0x1eb9], 1
23fd8c5  cmp      byte ptr [rbp + 0x1eb8], 0
23fd8cc  jne      0x23fd88e
23fd8ce  mov      rax, qword ptr [rbp + 0x1eb0]
23fd8d5  cmp      rax, qword ptr [rbp + 0x1ea8]
23fd8dc  jne      0x23fd88e
23fd8de  jmp      0x23fd8ed
23fd8e0  xor      eax, eax
23fd8e2  jmp      0x23fd8fa
23fd8e4  cmp      byte ptr [rbp + 0x1eb9], 0
23fd8eb  je       0x23fd90c
23fd8ed  xor      eax, eax
23fd8ef  mov      rdx, qword ptr [rbp + 0x3d40]
23fd8f6  inc      qword ptr [rdx + 0x10]
23fd8fa  add      rsp, 0x3dd0
23fd901  pop      rbx
23fd902  pop      rdi
23fd903  pop      rsi
23fd904  pop      r12
23fd906  pop      r14
23fd908  pop      r15
23fd90a  pop      rbp
23fd90b  ret      
23fd90c  mov      rbx, qword ptr [rbp + 0x1e88]
23fd913  lea      rcx, [rbp + 0x3cd8]
23fd91a  lea      rdx, [rbp + 0x1e40]
23fd921  call     0x24cfb90
23fd926  nop      
23fd927  cmp      dword ptr [rbp + 0x3cd8], 1
23fd92e  jne      0x23fd946
23fd930  mov      rcx, qword ptr [rbp + 0x3ce0]
23fd937  mov      rax, qword ptr [rbp + 0x1ea8]
23fd93e  sub      rcx, rax
23fd941  add      rbx, rax
23fd944  jmp      0x23fd989
23fd946  cmp      byte ptr [rbp + 0x1eb9], 0
23fd94d  jne      0x23fd8ed
23fd94f  cmp      byte ptr [rbp + 0x1eb8], 1
23fd956  jne      0x23fd968
23fd958  mov      rbx, qword ptr [rbp + 0x1ea8]
23fd95f  mov      rcx, qword ptr [rbp + 0x1eb0]
23fd966  jmp      0x23fd97f
23fd968  mov      rbx, qword ptr [rbp + 0x1ea8]
23fd96f  mov      rcx, qword ptr [rbp + 0x1eb0]
23fd976  cmp      rcx, rbx
23fd979  je       0x23fd8ed
23fd97f  sub      rcx, rbx
23fd982  add      rbx, qword ptr [rbp + 0x1e88]
23fd989  test     rcx, rcx
23fd98c  je       0x23fd8ed
23fd992  cmp      rcx, 1
23fd996  jne      0x23fd9af
23fd998  movzx    eax, byte ptr [rbx]
23fd99b  cmp      eax, 0x2b
23fd99e  je       0x23fd8ed
23fd9a4  cmp      eax, 0x2d
23fd9a7  je       0x23fd8ed
23fd9ad  jmp      0x23fd9b2
23fd9af  movzx    eax, byte ptr [rbx]
23fd9b2  xor      r8d, r8d
23fd9b5  cmp      al, 0x2b
23fd9b7  sete     r8b
23fd9bb  mov      rdx, rcx
23fd9be  sub      rdx, r8
23fd9c1  add      rbx, r8
23fd9c4  mov      rax, r8
23fd9c7  neg      rax
23fd9ca  cmp      rdx, 0x11
23fd9ce  jae      0x23fda0a
23fd9d0  test     rdx, rdx
23fd9d3  je       0x23fda51
23fd9d5  add      rcx, rax
23fd9d8  neg      rcx
23fd9db  xor      eax, eax
23fd9dd  xor      edx, edx
23fd9df  movzx    r8d, byte ptr [rbx + rdx]
23fd9e4  add      r8d, -0x30
23fd9e8  cmp      r8d, 9
23fd9ec  ja       0x23fd8ed
23fd9f2  lea      rax, [rax + rax*4]
23fd9f6  mov      r8d, r8d
23fd9f9  lea      rax, [r8 + rax*2]
23fd9fd  inc      rdx
23fda00  mov      r8, rcx
23fda03  add      r8, rdx
23fda06  jne      0x23fd9df
23fda08  jmp      0x23fda53
23fda0a  add      rcx, rax
23fda0d  neg      rcx
23fda10  xor      eax, eax
23fda12  mov      r8d, 0xa
23fda18  xor      r9d, r9d
23fda1b  mov      rdx, rcx
23fda1e  add      rdx, r9
23fda21  je       0x23fda53
23fda23  mul      r8
23fda26  jo       0x23fd8ed
23fda2c  movzx    r10d, byte ptr [rbx + r9]
23fda31  add      r10d, -0x30
23fda35  add      rax, r10
23fda38  setb     dl
23fda3b  cmp      r10d, 9
23fda3f  ja       0x23fd8ed
23fda45  inc      r9
23fda48  test     dl, dl
23fda4a  je       0x23fda1b
23fda4c  jmp      0x23fd8ed
23fda51  xor      eax, eax
23fda53  mov      qword ptr [rbp + 0x3cd8], rax
23fda5a  mov      rdx, qword ptr [rbp + 0x3d40]
23fda61  cmp      qword ptr [rdx + 0xf810], 0
23fda69  je       0x23fdca4
23fda6f  mov      rbx, rax
23fda72  lea      rcx, [rdx + 0xf818]
23fda79  mov      r14, rdx
23fda7c  lea      rdx, [rbp + 0x3cd8]
23fda83  call     0x1ce7a0
23fda88  mov      r8, rax
23fda8b  shr      r8, 0x39
23fda8f  mov      rcx, qword ptr [r14 + 0xf7f8]
23fda96  mov      rdx, qword ptr [r14 + 0xf800]
23fda9d  movd     xmm0, r8d
23fdaa2  punpcklbw xmm0, xmm0
23fdaa6  pshuflw  xmm0, xmm0, 0
23fdaab  pshufd   xmm0, xmm0, 0x44
23fdab0  xor      r8d, r8d
23fdab3  pcmpeqd  xmm1, xmm1
23fdab7  and      rax, rdx
23fdaba  movdqu   xmm2, xmmword ptr [rcx + rax]
23fdabf  movdqa   xmm3, xmm2
23fdac3  pcmpeqb  xmm3, xmm0
23fdac7  pmovmskb r9d, xmm3
23fdacc  test     r9d, r9d
23fdacf  je       0x23fdb03
23fdad1  mov      r10, rbx
23fdad4  tzcnt    r11d, r9d
23fdad9  add      r11, rax
23fdadc  and      r11, rdx
23fdadf  neg      r11
23fdae2  imul     r11, r11, 0x360
23fdae9  cmp      r10, qword ptr [rcx + r11 - 0x360]
23fdaf1  je       0x23fdb22
23fdaf3  lea      r10d, [r9 - 1]
23fdaf7  and      r10w, r9w
23fdafb  mov      r9d, r10d
23fdafe  mov      r10, rbx
23fdb01  jne      0x23fdad4
23fdb03  pcmpeqb  xmm2, xmm1
23fdb07  pmovmskb r9d, xmm2
23fdb0c  test     r9d, r9d
23fdb0f  jne      0x23fd8ed
23fdb15  add      rax, r8
23fdb18  add      rax, 0x10
23fdb1c  add      r8, 0x10
23fdb20  jmp      0x23fdab7
23fdb22  add      rcx, r11
23fdb25  add      rcx, -0x358
23fdb2c  call     0x1fe7a70
23fdb31  nop      
23fdb32  mov      ecx, eax
23fdb34  mov      al, 1
23fdb36  test     cl, cl
23fdb38  je       0x23fd8ef
23fdb3e  mov      rdx, qword ptr [rbp + 0x3d40]
23fdb45  mov      rax, qword ptr [rdx + 0x2a50]
23fdb4c  test     rax, rax
23fdb4f  je       0x23fdca4
23fdb55  mov      rcx, qword ptr [rdx + 0x2a48]
23fdb5c  shl      rax, 5
23fdb60  cmp      byte ptr [rcx + rax - 0x20], 7
23fdb65  jne      0x23fdca4
23fdb6b  add      rcx, rax
23fdb6e  mov      r14, qword ptr [rcx - 0x18]
23fdb72  mov      r15, qword ptr [rcx - 0x10]
23fdb76  mov      qword ptr [rsp + 0x20], r15
23fdb7b  mov      qword ptr [rsp + 0x28], 0
23fdb84  lea      rcx, [rbp + 0x1e40]
23fdb8b  mov      rdx, rdi
23fdb8e  mov      r8, rbx
23fdb91  mov      r9, r14
23fdb94  call     0x260d6d0
23fdb99  nop      
23fdb9a  cmp      qword ptr [rbp + 0x1e40], -1
23fdba2  je       0x23fd8ed
23fdba8  lea      rcx, [rbp - 0x40]
23fdbac  lea      rdx, [rbp + 0x1e40]
23fdbb3  mov      r8d, 0x1e80
23fdbb9  call     0x4492083
23fdbbe  mov      r12, qword ptr [rbp + 0x3cc0]
23fdbc5  movzx    ebx, byte ptr [rbp + 0x3cc8]
23fdbcc  mov      rcx, qword ptr [rbp + 0x3d40]
23fdbd3  mov      rax, qword ptr [rcx + 0x2a50]
23fdbda  test     rax, rax
23fdbdd  je       0x23fdbe9
23fdbdf  dec      rax
23fdbe2  mov      qword ptr [rcx + 0x2a50], rax
23fdbe9  mov      qword ptr [rcx + 0x1768], r14
23fdbf0  mov      qword ptr [rcx + 0x1770], r15
23fdbf7  mov      rsi, qword ptr [rsi + 0xc0]
23fdbfe  lea      rdi, [rbp + 0x1e40]
23fdc05  lea      rdx, [rbp - 0x40]
23fdc09  mov      r8d, 0x1e10
23fdc0f  mov      rcx, rdi
23fdc12  call     0x4492083
23fdc17  movaps   xmm0, xmmword ptr [rbp + 0x1dd0]
23fdc1e  movdqa   xmm1, xmmword ptr [rbp + 0x1de0]
23fdc26  movdqa   xmm2, xmmword ptr [rbp + 0x1df0]
23fdc2e  movdqa   xmm3, xmmword ptr [rbp + 0x1e00]
23fdc36  movaps   xmmword ptr [rbp + 0x3c50], xmm0
23fdc3d  movdqa   xmmword ptr [rbp + 0x3c60], xmm1
23fdc45  movdqa   xmmword ptr [rbp + 0x3c70], xmm2
23fdc4d  movdqa   xmmword ptr [rbp + 0x3c80], xmm3
23fdc55  movaps   xmm0, xmmword ptr [rbp + 0x1e10]
23fdc5c  movaps   xmmword ptr [rbp + 0x3c90], xmm0
23fdc63  movaps   xmm0, xmmword ptr [rbp + 0x1e20]
23fdc6a  movaps   xmmword ptr [rbp + 0x3ca0], xmm0
23fdc71  movdqa   xmm0, xmmword ptr [rbp + 0x1e30]
23fdc79  movdqa   xmmword ptr [rbp + 0x3cb0], xmm0
23fdc81  mov      qword ptr [rbp + 0x3cc0], r12
23fdc88  and      bl, 1
23fdc8b  mov      byte ptr [rbp + 0x3cc8], bl
23fdc91  mov      rcx, rsi
23fdc94  mov      rdx, rdi
23fdc97  call     0x2436140
23fdc9c  nop      
23fdc9d  mov      al, 1
23fdc9f  jmp      0x23fd8ef
23fdca4  xor      eax, eax
23fdca6  jmp      0x23fd8f6
23fdcab  lea      rcx, [rip + 0x2487246]
23fdcb2  call     0x4495740
23fdcb7  ud2      
