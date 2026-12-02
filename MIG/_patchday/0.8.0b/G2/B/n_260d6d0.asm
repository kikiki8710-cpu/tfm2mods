260d6d0  push     rbp
260d6d1  push     r15
260d6d3  push     r14
260d6d5  push     r13
260d6d7  push     r12
260d6d9  push     rsi
260d6da  push     rdi
260d6db  push     rbx
260d6dc  mov      eax, 0x1b918
260d6e1  call     0x448fcd0
260d6e6  sub      rsp, rax
260d6e9  lea      rbp, [rsp + 0x80]
260d6f1  movaps   xmmword ptr [rbp + 0x1b880], xmm15
260d6f9  movaps   xmmword ptr [rbp + 0x1b870], xmm14
260d701  movaps   xmmword ptr [rbp + 0x1b860], xmm13
260d709  movaps   xmmword ptr [rbp + 0x1b850], xmm12
260d711  movaps   xmmword ptr [rbp + 0x1b840], xmm11
260d719  movaps   xmmword ptr [rbp + 0x1b830], xmm10
260d721  movaps   xmmword ptr [rbp + 0x1b820], xmm9
260d729  movaps   xmmword ptr [rbp + 0x1b810], xmm8
260d731  movaps   xmmword ptr [rbp + 0x1b800], xmm7
260d738  movdqa   xmmword ptr [rbp + 0x1b7f0], xmm6
260d740  mov      qword ptr [rbp + 0x1b7e8], 0xfffffffffffffffe
260d74b  mov      rsi, rcx
260d74e  mov      rax, qword ptr [rbp + 0x1b900]
260d755  mov      qword ptr [rbp + 0x1b6f8], r8
260d75c  mov      qword ptr [rbp + 0x1b6a8], r9
260d763  mov      qword ptr [rbp + 0x1b6b0], rax
260d76a  cmp      qword ptr [rdx + 0xf7f8], 0
260d772  je       0x260d8ae
260d778  mov      r14, r9
260d77b  mov      rbx, r8
260d77e  mov      r15, rdx
260d781  lea      rcx, [rdx + 0xf800]
260d788  lea      rdx, [rbp + 0x1b6f8]
260d78f  call     0x1ce7a0
260d794  mov      rdx, rax
260d797  shr      rdx, 0x39
260d79b  mov      rdi, qword ptr [r15 + 0xf7e0]
260d7a2  mov      rcx, qword ptr [r15 + 0xf7e8]
260d7a9  movd     xmm0, edx
260d7ad  punpcklbw xmm0, xmm0
260d7b1  pshuflw  xmm0, xmm0, 0
260d7b6  pshufd   xmm0, xmm0, 0x44
260d7bb  xor      edx, edx
260d7bd  pcmpeqd  xmm1, xmm1
260d7c1  and      rax, rcx
260d7c4  movdqu   xmm2, xmmword ptr [rdi + rax]
260d7c9  movdqa   xmm3, xmm2
260d7cd  pcmpeqb  xmm3, xmm0
260d7d1  pmovmskb r8d, xmm3
260d7d6  test     r8d, r8d
260d7d9  je       0x260d810
260d7db  tzcnt    r9d, r8d
260d7e0  add      r9, rax
260d7e3  and      r9, rcx
260d7e6  neg      r9
260d7e9  imul     r9, r9, 0x360
260d7f0  cmp      rbx, qword ptr [rdi + r9 - 0x360]
260d7f8  je       0x260d82f
260d7fa  lea      r9d, [r8 - 1]
260d7fe  and      r9w, r8w
260d802  mov      r8d, r9d
260d805  jne      0x260d7db
260d807  nop      word ptr [rax + rax]
260d810  pcmpeqb  xmm2, xmm1
260d814  pmovmskb r8d, xmm2
260d819  test     r8d, r8d
260d81c  jne      0x260d8ae
260d822  add      rax, rdx
260d825  add      rax, 0x10
260d829  add      rdx, 0x10
260d82d  jmp      0x260d7c1
260d82f  add      rdi, r9
260d832  cmp      byte ptr [rdi - 7], 0
260d836  jne      0x260d8ae
260d838  mov      rdx, qword ptr [rdi - 0x320]
260d83f  mov      rax, qword ptr [rdi - 0x308]
260d846  mov      rcx, qword ptr [rdi - 0x300]
260d84d  imul     r8, qword ptr [rdi - 0x318], 0x270
260d858  nop      dword ptr [rax + rax]
260d860  test     r8, r8
260d863  je       0x260d87c
260d865  add      r8, -0x270
260d86c  cmp      qword ptr [rdx + 0x60], -1
260d871  lea      rdx, [rdx + 0x270]
260d878  jne      0x260d860
260d87a  jmp      0x260d8ae
260d87c  imul     rcx, rcx, 0x270
260d883  nop      word ptr cs:[rax + rax]
260d890  test     rcx, rcx
260d893  je       0x260d91a
260d899  add      rcx, -0x270
260d8a0  cmp      qword ptr [rax + 0x60], -1
260d8a5  lea      rax, [rax + 0x270]
260d8ac  jne      0x260d890
260d8ae  mov      qword ptr [rsi], 0xffffffffffffffff
260d8b5  mov      rax, rsi
260d8b8  movaps   xmm6, xmmword ptr [rbp + 0x1b7f0]
260d8bf  movaps   xmm7, xmmword ptr [rbp + 0x1b800]
260d8c6  movaps   xmm8, xmmword ptr [rbp + 0x1b810]
260d8ce  movaps   xmm9, xmmword ptr [rbp + 0x1b820]
260d8d6  movaps   xmm10, xmmword ptr [rbp + 0x1b830]
260d8de  movaps   xmm11, xmmword ptr [rbp + 0x1b840]
260d8e6  movaps   xmm12, xmmword ptr [rbp + 0x1b850]
260d8ee  movaps   xmm13, xmmword ptr [rbp + 0x1b860]
260d8f6  movaps   xmm14, xmmword ptr [rbp + 0x1b870]
260d8fe  movaps   xmm15, xmmword ptr [rbp + 0x1b880]
260d906  add      rsp, 0x1b918
260d90d  pop      rbx
260d90e  pop      rdi
260d90f  pop      rsi
260d910  pop      r12
260d912  pop      r13
260d914  pop      r14
260d916  pop      r15
260d918  pop      rbp
260d919  ret      
260d91a  lea      rcx, [r15 + 0xf7b0]
260d921  mov      rax, qword ptr [r15 + 0xf7c8]
260d928  test     rax, rax
260d92b  mov      qword ptr [rbp + 0x1b7a0], r14
260d932  mov      qword ptr [rbp + 0x1b700], rcx
260d939  je       0x260da87
260d93f  mov      rcx, qword ptr [rcx]
260d942  movdqa   xmm0, xmmword ptr [rcx]
260d946  pmovmskb r9d, xmm0
260d94b  not      r9d
260d94e  lea      rdx, [rcx + 0x10]
260d952  movabs   r8, 0xffffffffffffff8
260d95c  test     r9w, r9w
260d960  jne      0x260d98d
260d962  nop      word ptr cs:[rax + rax]
260d970  movdqa   xmm0, xmmword ptr [rdx]
260d974  add      rcx, -0xb00
260d97b  add      rdx, 0x10
260d97f  pmovmskb r9d, xmm0
260d984  xor      r9d, 0xffff
260d98b  je       0x260d970
260d98d  lea      r10d, [r9 - 1]
260d991  tzcnt    r11d, r9d
260d996  and      r10d, r9d
260d999  mov      r9d, r10d
260d99c  neg      r11
260d99f  imul     r11, r11, 0xb0
260d9a6  lea      r10, [rcx + r11]
260d9aa  dec      rax
260d9ad  mov      r14, qword ptr [rcx + r11 - 0x30]
260d9b2  mov      r11, qword ptr [rcx + r11 - 0x28]
260d9b7  mov      r12, r11
260d9ba  and      r12, r8
260d9bd  xor      r13d, r13d
260d9c0  cmp      r12, r13
260d9c3  je       0x260da1a
260d9c5  cmp      qword ptr [r14 + r13*8], rbx
260d9c9  je       0x260da8c
260d9cf  cmp      qword ptr [r14 + r13*8 + 8], rbx
260d9d4  je       0x260da8c
260d9da  cmp      qword ptr [r14 + r13*8 + 0x10], rbx
260d9df  je       0x260da8c
260d9e5  cmp      qword ptr [r14 + r13*8 + 0x18], rbx
260d9ea  je       0x260da8c
260d9f0  cmp      qword ptr [r14 + r13*8 + 0x20], rbx
260d9f5  je       0x260da8c
260d9fb  cmp      qword ptr [r14 + r13*8 + 0x28], rbx
260da00  je       0x260da8c
260da06  cmp      qword ptr [r14 + r13*8 + 0x30], rbx
260da0b  je       0x260da8c
260da0d  cmp      qword ptr [r14 + r13*8 + 0x38], rbx
260da12  lea      r13, [r13 + 8]
260da16  jne      0x260d9c0
260da18  jmp      0x260da8c
260da1a  shl      r11d, 3
260da1e  and      r11d, 0x38
260da22  je       0x260da7e
260da24  cmp      qword ptr [r14 + r12*8], rbx
260da28  je       0x260da8c
260da2a  cmp      r11d, 8
260da2e  je       0x260da7e
260da30  cmp      qword ptr [r14 + r12*8 + 8], rbx
260da35  je       0x260da8c
260da37  cmp      r11d, 0x10
260da3b  je       0x260da7e
260da3d  cmp      qword ptr [r14 + r12*8 + 0x10], rbx
260da42  je       0x260da8c
260da44  cmp      r11d, 0x18
260da48  je       0x260da7e
260da4a  cmp      qword ptr [r14 + r12*8 + 0x18], rbx
260da4f  je       0x260da8c
260da51  cmp      r11d, 0x20
260da55  je       0x260da7e
260da57  cmp      qword ptr [r14 + r12*8 + 0x20], rbx
260da5c  je       0x260da8c
260da5e  cmp      r11d, 0x28
260da62  je       0x260da7e
260da64  cmp      qword ptr [r14 + r12*8 + 0x28], rbx
260da69  je       0x260da8c
260da6b  cmp      r11d, 0x30
260da6f  je       0x260da7e
260da71  cmp      qword ptr [r14 + r12*8 + 0x30], rbx
260da76  je       0x260da8c
260da78  cmp      r11d, 0x38
260da7c  jne      0x260da8c
260da7e  test     rax, rax
260da81  jne      0x260d95c
260da87  xor      r12d, r12d
260da8a  jmp      0x260da90
260da8c  mov      r12d, dword ptr [r10 - 0x10]
260da90  mov      r13, qword ptr [rdi - 0x2f0]
260da97  mov      r14, qword ptr [rdi - 0x2e8]
260da9e  mov      rcx, r15
260daa1  mov      rdx, r13
260daa4  mov      r8, r14
260daa7  mov      r9d, r12d
260daaa  call     0x3054d30
260daaf  lea      rcx, [rbp + 0x7a78]
260dab6  mov      rdx, rax
260dab9  call     0x347e20
260dabe  mov      byte ptr [rbp + 0x1b7e4], 1
260dac5  mov      rcx, r15
260dac8  mov      rdx, r13
260dacb  mov      r8, r14
260dace  mov      r9d, r12d
260dad1  call     0x30529b0
260dad6  nop      
260dad7  mov      byte ptr [rbp + 0x1b7e4], 1
260dade  lea      rcx, [rbp - 0x20]
260dae2  mov      rdx, rax
260dae5  call     0x24a5ba0
260daea  nop      
260daeb  cmp      byte ptr [r15 + 0x750], 3
260daf3  jne      0x260dafa
260daf5  xor      r14d, r14d
260daf8  jmp      0x260db2a
260dafa  mov      rax, qword ptr [r15 + 0xfba8]
260db01  mov      rcx, qword ptr [rdi - 0x28]
260db05  mov      rdx, qword ptr [rdi - 0x20]
260db09  cmp      rcx, rax
260db0c  sete     r14b
260db10  cmp      rdx, rax
260db13  sete     dl
260db16  jne      0x260db27
260db18  xor      r13d, r13d
260db1b  cmp      rcx, rax
260db1e  setne    r13b
260db22  mov      r14b, 1
260db25  jmp      0x260db2d
260db27  or       r14b, dl
260db2a  xor      r13d, r13d
260db2d  movzx    eax, byte ptr [r15 + 0x74b]
260db35  mov      byte ptr [rbp + 0x1b7d8], al
260db3b  mov      rax, qword ptr [rdi - 0x18]
260db3f  mov      qword ptr [rbp + 0x1b7d0], rax
260db46  lea      rcx, [rbp + 0x128b0]
260db4d  lea      rdx, [rbp + 0x7a78]
260db54  mov      r8d, 0x1578
260db5a  call     0x4492083
260db5f  mov      qword ptr [rbp + 0x128a0], 1
260db6a  mov      qword ptr [rbp + 0x128a8], 1
260db75  mov      r8d, 0x1588
260db7b  xor      edx, edx
260db7d  call     0x3babbf0
260db82  test     rax, rax
260db85  je       0x260ebdd
260db8b  mov      r12, rax
260db8e  lea      rdx, [rbp + 0x128a0]
260db95  mov      r8d, 0x1588
260db9b  mov      rcx, rax
260db9e  call     0x4492083
260dba3  mov      qword ptr [rbp + 0x1b6b8], r12
260dbaa  lea      rdx, [r15 + 0xba80]
260dbb1  mov      byte ptr [rbp + 0x1b7e6], 1
260dbb8  lea      rcx, [rbp + 0x8ff0]
260dbbf  call     0x2b1930
260dbc4  nop      
260dbc5  mov      r8, qword ptr [r15 + 0xbaa8]
260dbcc  test     r8, r8
260dbcf  jns      0x260dbe1
260dbd1  xor      ecx, ecx
260dbd3  mov      rdx, r8
260dbd6  call     0x4492baf
260dbdb  nop      
260dbdc  jmp      0x260ecec
260dbe1  movdqu   xmm6, xmmword ptr [r15 + 0xbaa8]
260dbea  mov      qword ptr [rbp + 0x1b708], r14
260dbf1  mov      qword ptr [rbp + 0x1b750], r13
260dbf8  mov      qword ptr [rbp + 0x1b780], r12
260dbff  mov      qword ptr [rbp + 0x1b7b8], r8
260dc06  je       0x260dc39
260dc08  mov      r12, qword ptr [r15 + 0xbaa0]
260dc0f  xor      edx, edx
260dc11  mov      r14, r8
260dc14  call     0x3babbf0
260dc19  test     rax, rax
260dc1c  je       0x260ec56
260dc22  mov      qword ptr [rbp + 0x1b7a8], rax
260dc29  mov      rcx, rax
260dc2c  mov      rdx, r12
260dc2f  mov      r8, r14
260dc32  call     0x4492083
260dc37  jmp      0x260dc45
260dc39  mov      eax, 1
260dc3e  mov      qword ptr [rbp + 0x1b7a8], rax
260dc45  mov      r13, qword ptr [r15 + 0xbac8]
260dc4c  test     r13, r13
260dc4f  jns      0x260dc61
260dc51  xor      ecx, ecx
260dc53  mov      rdx, r13
260dc56  call     0x4492baf
260dc5b  nop      
260dc5c  jmp      0x260ecec
260dc61  movups   xmm7, xmmword ptr [r15 + 0xbac8]
260dc69  je       0x260dc9b
260dc6b  mov      r12, qword ptr [r15 + 0xbac0]
260dc72  xor      edx, edx
260dc74  mov      r8, r13
260dc77  call     0x3babbf0
260dc7c  test     rax, rax
260dc7f  je       0x260ec63
260dc85  mov      r14, rax
260dc88  mov      rcx, rax
260dc8b  mov      rdx, r12
260dc8e  mov      r8, r13
260dc91  call     0x4492083
260dc96  mov      rcx, r14
260dc99  jmp      0x260dca0
260dc9b  mov      ecx, 1
260dca0  mov      rax, qword ptr [rbp + 0x9000]
260dca7  mov      qword ptr [rbp + 0x128c0], rax
260dcae  movdqu   xmm0, xmmword ptr [rbp + 0x8ff0]
260dcb6  movdqu   xmmword ptr [rbp + 0x128b0], xmm0
260dcbe  mov      qword ptr [rbp + 0x128a0], 1
260dcc9  mov      qword ptr [rbp + 0x128a8], 1
260dcd4  mov      rax, qword ptr [rbp + 0x1b7b8]
260dcdb  mov      qword ptr [rbp + 0x128c8], rax
260dce2  mov      rax, qword ptr [rbp + 0x1b7a8]
260dce9  mov      qword ptr [rbp + 0x128d0], rax
260dcf0  movdqu   xmmword ptr [rbp + 0x128d8], xmm6
260dcf8  mov      qword ptr [rbp + 0x128e8], r13
260dcff  mov      qword ptr [rbp + 0x128f0], rcx
260dd06  movups   xmmword ptr [rbp + 0x128f8], xmm7
260dd0d  mov      r8d, 0x68
260dd13  xor      edx, edx
260dd15  call     0x3babbf0
260dd1a  test     rax, rax
260dd1d  je       0x260ebf2
260dd23  mov      r13, rax
260dd26  mov      rax, qword ptr [rbp + 0x12900]
260dd2d  mov      qword ptr [r13 + 0x60], rax
260dd31  movups   xmm0, xmmword ptr [rbp + 0x128f0]
260dd38  movups   xmmword ptr [r13 + 0x50], xmm0
260dd3d  movups   xmm0, xmmword ptr [rbp + 0x128e0]
260dd44  movups   xmmword ptr [r13 + 0x40], xmm0
260dd49  movdqu   xmm0, xmmword ptr [rbp + 0x128a0]
260dd51  movdqu   xmm1, xmmword ptr [rbp + 0x128b0]
260dd59  movdqu   xmm2, xmmword ptr [rbp + 0x128c0]
260dd61  movdqu   xmm3, xmmword ptr [rbp + 0x128d0]
260dd69  movdqu   xmmword ptr [r13 + 0x30], xmm3
260dd6f  movdqu   xmmword ptr [r13 + 0x20], xmm2
260dd75  movdqu   xmmword ptr [r13 + 0x10], xmm1
260dd7b  movdqu   xmmword ptr [r13], xmm0
260dd81  mov      qword ptr [rbp + 0x1b570], r13
260dd88  lea      rdx, [r15 + 0xbad8]
260dd8f  mov      byte ptr [rbp + 0x1b7e3], 1
260dd96  lea      rcx, [rbp + 0x8ff0]
260dd9d  call     0x26395c0
260dda2  nop      
260dda3  mov      qword ptr [rbp + 0x128a0], 1
260ddae  mov      qword ptr [rbp + 0x128a8], 1
260ddb9  lea      rcx, [rbp + 0x128b0]
260ddc0  lea      rdx, [rbp + 0x8ff0]
260ddc7  mov      r8d, 0x3040
260ddcd  call     0x4492083
260ddd2  mov      r8d, 0x3050
260ddd8  xor      edx, edx
260ddda  call     0x3babbf0
260dddf  test     rax, rax
260dde2  je       0x260ec07
260dde8  lea      rdx, [rbp + 0x128a0]
260ddef  mov      r8d, 0x3050
260ddf5  mov      rcx, rax
260ddf8  mov      r14, rax
260ddfb  call     0x4492083
260de00  mov      qword ptr [rbp + 0x1b7b8], r14
260de07  mov      qword ptr [rbp + 0x1ac60], r14
260de0e  mov      byte ptr [rbp + 0x1b7e2], 1
260de15  lea      rcx, [rbp + 0x8ff0]
260de1c  lea      rdx, [rbp - 0x20]
260de20  call     0x24a5ba0
260de25  nop      
260de26  mov      qword ptr [rbp + 0x128a0], 1
260de31  mov      qword ptr [rbp + 0x128a8], 1
260de3c  lea      rcx, [rbp + 0x128b0]
260de43  lea      rdx, [rbp + 0x8ff0]
260de4a  mov      r8d, 0x7a98
260de50  call     0x4492083
260de55  mov      r8d, 0x7aa8
260de5b  xor      edx, edx
260de5d  call     0x3babbf0
260de62  test     rax, rax
260de65  je       0x260ec1c
260de6b  mov      r12, rax
260de6e  lea      rdx, [rbp + 0x128a0]
260de75  mov      r8d, 0x7aa8
260de7b  mov      rcx, rax
260de7e  call     0x4492083
260de83  mov      byte ptr [rbp + 0x1b7e2], 0
260de8a  mov      qword ptr [rsp + 0x38], r12
260de8f  mov      rax, qword ptr [rbp + 0x1b7b8]
260de96  mov      qword ptr [rsp + 0x30], rax
260de9b  mov      qword ptr [rsp + 0x28], r13
260dea0  mov      rax, qword ptr [rbp + 0x1b780]
260dea7  mov      qword ptr [rsp + 0x20], rax
260deac  lea      rcx, [rbp + 0x10a90]
260deb3  movzx    edx, byte ptr [rbp + 0x1b7d8]
260deba  mov      r8, qword ptr [rbp + 0x1b7d0]
260dec1  xor      r9d, r9d
260dec4  call     0x1ff3220
260dec9  nop      
260deca  lea      rdx, [r15 + 0xeb30]
260ded1  mov      byte ptr [rbp + 0x1b7e7], 1
260ded8  lea      rcx, [rbp + 0x128a0]
260dedf  call     0x1397130
260dee4  nop      
260dee5  mov      r14, qword ptr [rbp + 0x1b900]
260deec  mov      r12, qword ptr [rbp + 0x1b910]
260def3  mov      r13, qword ptr [rbp + 0x1b750]
260defa  mov      byte ptr [rbp + 0x1b7e7], 1
260df01  lea      rcx, [rbp + 0x10a90]
260df08  lea      rdx, [rbp + 0x128a0]
260df0f  call     0x1ff5fb0
260df14  nop      
260df15  lea      rax, [rdi - 0x328]
260df1c  lea      rcx, [rdi - 0x310]
260df23  mov      qword ptr [rbp + 0x1b6c0], 2
260df2e  lea      r8, [rbp + 0x1b6c8]
260df35  mov      qword ptr [rbp + 0x1b6c8], rax
260df3c  mov      qword ptr [rbp + 0x1b6d0], 0
260df47  mov      qword ptr [rbp + 0x1b6d8], rcx
260df4e  mov      qword ptr [rbp + 0x1b6e0], 1
260df59  mov      qword ptr [rbp + 0x1b7d0], 0
260df64  pcmpeqd  xmm6, xmm6
260df68  xor      eax, eax
260df6a  cmp      rax, 2
260df6e  je       0x260e8ab
260df74  lea      rcx, [rax + 1]
260df78  mov      qword ptr [rbp + 0x1b780], rcx
260df7f  mov      qword ptr [rbp + 0x1b6b8], rcx
260df86  shl      rax, 4
260df8a  mov      rdx, qword ptr [r8 + rax]
260df8e  mov      rax, qword ptr [r8 + rax + 8]
260df93  mov      qword ptr [rbp + 0x1b7b8], rax
260df9a  mov      byte ptr [rbp + 0x1b7e7], 1
260dfa1  lea      r14, [rbp + 0x1b768]
260dfa8  mov      rcx, r14
260dfab  call     0x22bc610
260dfb0  nop      
260dfb1  mov      r13, qword ptr [rbp + 0x1b770]
260dfb8  mov      r12, qword ptr [rbp + 0x1b778]
260dfbf  lea      rax, [rbp + 0x1b7b7]
260dfc6  mov      qword ptr [rbp + 0x128a0], rax
260dfcd  cmp      r12, 2
260dfd1  jae      0x260e7b2
260dfd7  imul     rax, r12, 0x270
260dfde  add      rax, r13
260dfe1  mov      qword ptr [rbp + 0x1b7a8], rax
260dfe8  cmp      r13, rax
260dfeb  je       0x260e76f
260dff1  cmp      qword ptr [r15 + 0xf888], 0
260dff9  je       0x260e7ed
260dfff  lea      r12, [r13 + 0x238]
260e006  lea      rcx, [r15 + 0xf890]
260e00d  mov      rdx, r12
260e010  call     0x1ce7a0
260e015  mov      r8, rax
260e018  shr      r8, 0x39
260e01c  mov      rcx, qword ptr [r15 + 0xf870]
260e023  mov      rdx, qword ptr [r15 + 0xf878]
260e02a  movd     xmm0, r8d
260e02f  punpcklbw xmm0, xmm0
260e033  pshuflw  xmm0, xmm0, 0
260e038  pshufd   xmm0, xmm0, 0x44
260e03d  xor      r8d, r8d
260e040  and      rax, rdx
260e043  movdqu   xmm1, xmmword ptr [rcx + rax]
260e048  movdqa   xmm2, xmm1
260e04c  pcmpeqb  xmm2, xmm0
260e050  pmovmskb r9d, xmm2
260e055  test     r9d, r9d
260e058  je       0x260e08a
260e05a  mov      r10, qword ptr [r12]
260e05e  tzcnt    r11d, r9d
260e063  add      r11, rax
260e066  and      r11, rdx
260e069  neg      r11
260e06c  imul     r11, r11, 0x7f8
260e073  cmp      r10, qword ptr [rcx + r11 - 0x7f8]
260e07b  je       0x260e0a9
260e07d  lea      r11d, [r9 - 1]
260e081  and      r11w, r9w
260e085  mov      r9d, r11d
260e088  jne      0x260e05e
260e08a  pcmpeqb  xmm1, xmm6
260e08e  pmovmskb r9d, xmm1
260e093  test     r9d, r9d
260e096  jne      0x260e7ed
260e09c  add      rax, r8
260e09f  add      rax, 0x10
260e0a3  add      r8, 0x10
260e0a7  jmp      0x260e040
260e0a9  add      rcx, r11
260e0ac  mov      r14, qword ptr [rcx - 0x7b0]
260e0b3  test     r14, r14
260e0b6  je       0x260e0e8
260e0b8  mov      r12, qword ptr [rcx - 0x7b8]
260e0bf  xor      edx, edx
260e0c1  mov      r8, r14
260e0c4  call     0x3babbf0
260e0c9  test     rax, rax
260e0cc  je       0x260ec6d
260e0d2  mov      rcx, rax
260e0d5  mov      rdx, r12
260e0d8  mov      r8, r14
260e0db  mov      r12, rax
260e0de  call     0x4492083
260e0e3  mov      rax, r12
260e0e6  jmp      0x260e0ed
260e0e8  mov      eax, 1
260e0ed  mov      qword ptr [rbp + 0x1b690], r14
260e0f4  mov      qword ptr [rbp + 0x1b788], rax
260e0fb  mov      qword ptr [rbp + 0x1b698], rax
260e102  mov      qword ptr [rbp + 0x1b798], r14
260e109  mov      qword ptr [rbp + 0x1b6a0], r14
260e110  mov      rdx, qword ptr [r13 + 8]
260e114  mov      r8, qword ptr [r13 + 0x10]
260e118  lea      rcx, [rbp - 0x20]
260e11c  call     0x1ea60a0
260e121  nop      
260e122  test     rax, rax
260e125  je       0x260e988
260e12b  mov      r14, rdx
260e12e  mov      qword ptr [rbp + 0x1b6e8], rax
260e135  mov      qword ptr [rbp + 0x1b6f0], rdx
260e13c  cmp      qword ptr [r13 + 0x60], -1
260e141  je       0x260e975
260e147  mov      qword ptr [rbp + 0x1b7d8], rax
260e14e  mov      r12, qword ptr [r13 + 0x238]
260e155  mov      eax, dword ptr [r13 + 0x268]
260e15c  mov      dword ptr [rbp + 0x1b764], eax
260e162  lea      rdx, [r13 + 0x60]
260e166  movups   xmm7, xmmword ptr [r13 + 0xc0]
260e16e  movups   xmm8, xmmword ptr [r13 + 0xd0]
260e176  movups   xmm9, xmmword ptr [r13 + 0xe0]
260e17e  movups   xmm10, xmmword ptr [r13 + 0xf0]
260e186  movups   xmm11, xmmword ptr [r13 + 0x100]
260e18e  movups   xmm12, xmmword ptr [r13 + 0x110]
260e196  movups   xmm13, xmmword ptr [r13 + 0x120]
260e19e  movups   xmm14, xmmword ptr [r13 + 0x130]
260e1a6  mov      rax, qword ptr [r13 + 0x140]
260e1ad  mov      qword ptr [rbp + 0x1b7c8], rax
260e1b4  mov      byte ptr [rbp + 0x1b7e5], 1
260e1bb  lea      rcx, [rbp + 0x1b720]
260e1c2  call     0x17ec90
260e1c7  nop      
260e1c8  lea      rdx, [r13 + 0x78]
260e1cc  lea      rcx, [rbp + 0x1b738]
260e1d3  call     0x17ec90
260e1d8  nop      
260e1d9  mov      qword ptr [rbp + 0x1b710], r12
260e1e0  lea      rax, [r13 + 0x270]
260e1e7  mov      qword ptr [rbp + 0x1b718], rax
260e1ee  movups   xmm15, xmmword ptr [r13 + 0xb0]
260e1f6  mov      r8, qword ptr [r13 + 0x98]
260e1fd  test     r8, r8
260e200  mov      qword ptr [rbp + 0x1b758], r14
260e207  je       0x260e271
260e209  lea      r14, [r8 + 1]
260e20d  mov      rax, r14
260e210  shr      rax, 0x3c
260e214  jne      0x260e88d
260e21a  shl      r14, 4
260e21e  lea      r9, [r8 + 0x11]
260e222  mov      r12, r14
260e225  add      r12, r9
260e228  setb     al
260e22b  movabs   rcx, 0x7ffffffffffffff0
260e235  cmp      r12, rcx
260e238  seta     cl
260e23b  or       cl, al
260e23d  jne      0x260e88d
260e243  mov      qword ptr [rbp + 0x1b790], r8
260e24a  test     r12, r12
260e24d  je       0x260e27e
260e24f  xor      edx, edx
260e251  mov      r8, r12
260e254  mov      qword ptr [rbp + 0x1b7c0], r9
260e25b  call     0x3babbf0
260e260  mov      r9, qword ptr [rbp + 0x1b7c0]
260e267  test     rax, rax
260e26a  jne      0x260e283
260e26c  jmp      0x260eca2
260e271  pxor     xmm0, xmm0
260e275  lea      r9, [rip + 0x22f0b14]
260e27c  jmp      0x260e2ea
260e27e  mov      eax, 0x10
260e283  add      rax, r14
260e286  mov      qword ptr [rbp + 0x1b7c0], rax
260e28d  mov      r12, qword ptr [r13 + 0x90]
260e294  mov      rcx, rax
260e297  mov      rdx, r12
260e29a  mov      r8, r9
260e29d  call     0x4492083
260e2a2  mov      r14, qword ptr [rbp + 0x1b790]
260e2a9  mov      rcx, r14
260e2ac  not      rcx
260e2af  shl      rcx, 4
260e2b3  add      r12, rcx
260e2b6  add      rcx, qword ptr [rbp + 0x1b7c0]
260e2bd  mov      r8, r14
260e2c0  shl      r8, 4
260e2c4  add      r8, 0x10
260e2c8  mov      rdx, r12
260e2cb  call     0x4492083
260e2d0  mov      r9, qword ptr [rbp + 0x1b7c0]
260e2d7  mov      r8, r14
260e2da  movdqu   xmm0, xmmword ptr [r13 + 0xa0]
260e2e3  mov      r14, qword ptr [rbp + 0x1b758]
260e2ea  mov      rax, qword ptr [rbp + 0x1b720]
260e2f1  lea      rcx, [rbp + 0x1b728]
260e2f8  movups   xmm1, xmmword ptr [rcx]
260e2fb  movaps   xmmword ptr [rbp + 0x1b660], xmm1
260e302  mov      rcx, qword ptr [rbp + 0x1b748]
260e309  lea      rdx, [rbp + 0x1b670]
260e310  mov      qword ptr [rdx + 0x10], rcx
260e314  movups   xmm1, xmmword ptr [rbp + 0x1b738]
260e31b  movups   xmmword ptr [rdx], xmm1
260e31e  mov      qword ptr [rbp + 0x1b570], rax
260e325  mov      rax, qword ptr [rbp + 0x1b680]
260e32c  lea      rcx, [rbp + 0x1b578]
260e333  mov      qword ptr [rcx + 0x20], rax
260e337  movdqa   xmm1, xmmword ptr [rbp + 0x1b660]
260e33f  movdqa   xmm2, xmmword ptr [rbp + 0x1b670]
260e347  movdqu   xmmword ptr [rcx + 0x10], xmm2
260e34c  movdqu   xmmword ptr [rcx], xmm1
260e350  mov      qword ptr [rbp + 0x1b5a0], r9
260e357  mov      qword ptr [rbp + 0x1b5a8], r8
260e35e  movdqu   xmmword ptr [rbp + 0x1b5b0], xmm0
260e366  movups   xmmword ptr [rbp + 0x1b5c0], xmm15
260e36e  movups   xmmword ptr [rbp + 0x1b5d0], xmm7
260e375  movups   xmmword ptr [rbp + 0x1b5e0], xmm8
260e37d  movups   xmmword ptr [rbp + 0x1b5f0], xmm9
260e385  movups   xmmword ptr [rbp + 0x1b600], xmm10
260e38d  movups   xmmword ptr [rbp + 0x1b610], xmm11
260e395  movups   xmmword ptr [rbp + 0x1b620], xmm12
260e39d  movups   xmmword ptr [rbp + 0x1b630], xmm13
260e3a5  movups   xmmword ptr [rbp + 0x1b640], xmm14
260e3ad  mov      rax, qword ptr [rbp + 0x1b7c8]
260e3b4  mov      qword ptr [rbp + 0x1b650], rax
260e3bb  mov      r9, qword ptr [r13 + 8]
260e3bf  mov      r8, qword ptr [r13 + 0x10]
260e3c3  mov      rax, qword ptr [rbp + 0x1b7d8]
260e3ca  mov      qword ptr [rbp + 0x1b720], rax
260e3d1  mov      qword ptr [rbp + 0x1b728], r14
260e3d8  mov      r14, qword ptr [r13 + 0x28]
260e3dc  lea      r12, [r14*8]
260e3e4  mov      rax, r14
260e3e7  shr      rax, 0x3d
260e3eb  setne    al
260e3ee  movabs   rcx, 0x7ffffffffffffff8
260e3f8  cmp      r12, rcx
260e3fb  seta     cl
260e3fe  or       cl, al
260e400  jne      0x260ec89
260e406  mov      rdx, qword ptr [r13 + 0x20]
260e40a  test     r12, r12
260e40d  mov      qword ptr [rbp + 0x1b7c8], r9
260e414  mov      qword ptr [rbp + 0x1b7c0], r8
260e41b  je       0x260e451
260e41d  mov      qword ptr [rbp + 0x1b790], rdx
260e424  xor      edx, edx
260e426  mov      r8, r12
260e429  call     0x3babbf0
260e42e  test     rax, rax
260e431  je       0x260ec7d
260e437  mov      rcx, r14
260e43a  mov      r9, qword ptr [rbp + 0x1b7c8]
260e441  mov      r8, qword ptr [rbp + 0x1b7c0]
260e448  mov      rdx, qword ptr [rbp + 0x1b790]
260e44f  jmp      0x260e458
260e451  mov      eax, 8
260e456  xor      ecx, ecx
260e458  mov      qword ptr [rbp + 0x1b738], rcx
260e45f  mov      qword ptr [rbp + 0x1b740], rax
260e466  mov      qword ptr [rbp + 0x1b748], 0
260e471  test     r14, r14
260e474  je       0x260e496
260e476  mov      rcx, rax
260e479  mov      r8, r12
260e47c  call     0x4492083
260e481  mov      r8, qword ptr [rbp + 0x1b7c0]
260e488  mov      r9, qword ptr [rbp + 0x1b7c8]
260e48f  mov      qword ptr [rbp + 0x1b748], r14
260e496  mov      byte ptr [rbp + 0x1b7e0], 0
260e49d  lea      rax, [rbp + 0x1b738]
260e4a4  mov      qword ptr [rsp + 0x58], rax
260e4a9  mov      rax, qword ptr [rbp + 0x1b758]
260e4b0  mov      qword ptr [rsp + 0x50], rax
260e4b5  mov      rax, qword ptr [rbp + 0x1b7d8]
260e4bc  mov      qword ptr [rsp + 0x48], rax
260e4c1  mov      qword ptr [rsp + 0x40], r8
260e4c6  mov      qword ptr [rsp + 0x38], r9
260e4cb  lea      rax, [rbp + 0x1b570]
260e4d2  mov      qword ptr [rsp + 0x30], rax
260e4d7  mov      eax, dword ptr [rbp + 0x1b764]
260e4dd  mov      dword ptr [rsp + 0x28], eax
260e4e1  mov      rax, qword ptr [rbp + 0x1b7b8]
260e4e8  mov      qword ptr [rsp + 0x20], rax
260e4ed  lea      rcx, [rbp + 0x128a0]
260e4f4  mov      rdx, qword ptr [rbp + 0x1b710]
260e4fb  mov      r8, qword ptr [rbp + 0x1b788]
260e502  mov      r9, qword ptr [rbp + 0x1b798]
260e509  call     0x1b4bf10
260e50e  nop      
260e50f  mov      r12, qword ptr [r13 + 0x40]
260e513  test     r12, r12
260e516  js       0x260ecbe
260e51c  je       0x260e553
260e51e  mov      rax, qword ptr [r13 + 0x38]
260e522  mov      qword ptr [rbp + 0x1b7c8], rax
260e529  xor      edx, edx
260e52b  mov      r8, r12
260e52e  call     0x3babbf0
260e533  test     rax, rax
260e536  je       0x260ecb2
260e53c  mov      r14, rax
260e53f  mov      rcx, rax
260e542  mov      rdx, qword ptr [rbp + 0x1b7c8]
260e549  mov      r8, r12
260e54c  call     0x4492083
260e551  jmp      0x260e559
260e553  mov      r14d, 1
260e559  cmp      qword ptr [rbp + 0x12b68], 0
260e561  je       0x260e58c
260e563  mov      qword ptr [rbp + 0x1b7c8], r14
260e56a  mov      r14, qword ptr [rbp + 0x12b70]
260e571  call     qword ptr [rip + 0x1fb67a9]
260e577  mov      rcx, rax
260e57a  xor      edx, edx
260e57c  mov      r8, r14
260e57f  mov      r14, qword ptr [rbp + 0x1b7c8]
260e586  call     qword ptr [rip + 0x1fb678c]
260e58c  mov      qword ptr [rbp + 0x12b68], r12
260e593  mov      qword ptr [rbp + 0x12b70], r14
260e59a  mov      qword ptr [rbp + 0x12b78], r12
260e5a1  mov      r8d, 0x918
260e5a7  lea      rcx, [rbp + 0x8ff0]
260e5ae  lea      rdx, [rbp + 0x128a0]
260e5b5  call     0x4492083
260e5ba  mov      r14, qword ptr [r13 + 0x58]
260e5be  lea      rax, [r14*8]
260e5c6  lea      r12, [rax + rax*2]
260e5ca  movabs   rax, 0x555555555555555
260e5d4  cmp      r14, rax
260e5d7  ja       0x260ecdc
260e5dd  mov      rdx, qword ptr [r13 + 0x50]
260e5e1  test     r12, r12
260e5e4  je       0x260e60b
260e5e6  mov      r13, rdx
260e5e9  xor      edx, edx
260e5eb  mov      r8, r12
260e5ee  call     0x3babbf0
260e5f3  test     rax, rax
260e5f6  je       0x260ecd0
260e5fc  mov      qword ptr [rbp + 0x1b7d8], r14
260e603  mov      rdx, r13
260e606  mov      r13, rax
260e609  jmp      0x260e61c
260e60b  mov      r13d, 8
260e611  mov      qword ptr [rbp + 0x1b7d8], 0
260e61c  test     r14, r14
260e61f  je       0x260e62c
260e621  mov      rcx, r13
260e624  mov      r8, r12
260e627  call     0x4492083
260e62c  cmp      qword ptr [rbp + 0x92d0], 0
260e634  je       0x260e651
260e636  mov      r12, qword ptr [rbp + 0x92d8]
260e63d  call     qword ptr [rip + 0x1fb66dd]
260e643  mov      rcx, rax
260e646  xor      edx, edx
260e648  mov      r8, r12
260e64b  call     qword ptr [rip + 0x1fb66c7]
260e651  mov      rax, qword ptr [rbp + 0x1b7d8]
260e658  mov      qword ptr [rbp + 0x92d0], rax
260e65f  mov      qword ptr [rbp + 0x92d8], r13
260e666  mov      qword ptr [rbp + 0x92e0], r14
260e66d  mov      r14, qword ptr [rbp + 0x8ff0]
260e674  mov      r8d, 0x910
260e67a  lea      r12, [rbp + 0x1ac60]
260e681  mov      rcx, r12
260e684  lea      rdx, [rbp + 0x8ff8]
260e68b  call     0x4492083
260e690  cmp      r14, -1
260e694  je       0x260e988
260e69a  mov      r8d, 0x910
260e6a0  lea      rcx, [rbp + 0x1a350]
260e6a7  mov      rdx, r12
260e6aa  call     0x4492083
260e6af  mov      qword ptr [rbp + 0x1a348], r14
260e6b6  mov      r8, qword ptr [rbp + 0x1abc8]
260e6bd  mov      r9d, dword ptr [rbp + 0x1ac58]
260e6c4  mov      eax, dword ptr [rip + 0x37edf5e]
260e6ca  test     eax, eax
260e6cc  jne      0x260ec31
260e6d2  mov      rax, qword ptr [rip + 0x37edf47]
260e6d9  mov      byte ptr [rbp + 0x1b7e1], 1
260e6e0  mov      edx, 0xd
260e6e5  lea      rcx, [rbp + 0x12670]
260e6ec  call     rax
260e6ee  nop      
260e6ef  lea      r14, [rbp + 0x1b768]
260e6f6  mov      r12, rax
260e6f9  mov      r13, rdx
260e6fc  mov      r8d, 0x918
260e702  lea      rcx, [rbp + 0x128a0]
260e709  lea      rdx, [rbp + 0x1a348]
260e710  call     0x4492083
260e715  mov      byte ptr [rbp + 0x1b7e1], 0
260e71c  lea      rcx, [rbp + 0x10a90]
260e723  lea      rdx, [rbp + 0x128a0]
260e72a  mov      r8, r12
260e72d  mov      r9, r13
260e730  call     0x1ff64b0
260e735  nop      
260e736  cmp      qword ptr [rbp + 0x1b798], 0
260e73e  je       0x260e758
260e740  call     qword ptr [rip + 0x1fb65da]
260e746  mov      rcx, rax
260e749  xor      edx, edx
260e74b  mov      r8, qword ptr [rbp + 0x1b788]
260e752  call     qword ptr [rip + 0x1fb65c0]
260e758  mov      r13, qword ptr [rbp + 0x1b718]
260e75f  mov      rax, qword ptr [rbp + 0x1b7a8]
260e766  cmp      r13, rax
260e769  jne      0x260dff1
260e76f  mov      rcx, r14
260e772  call     0x962f30
260e777  nop      
260e778  mov      rcx, r14
260e77b  call     0x128f0
260e780  mov      rax, qword ptr [rbp + 0x1b780]
260e787  mov      r14, qword ptr [rbp + 0x1b900]
260e78e  mov      r12, qword ptr [rbp + 0x1b910]
260e795  mov      r13, qword ptr [rbp + 0x1b750]
260e79c  lea      r8, [rbp + 0x1b6c8]
260e7a3  cmp      rax, 2
260e7a7  jne      0x260df74
260e7ad  jmp      0x260e8ab
260e7b2  cmp      r12, 0x15
260e7b6  jae      0x260e7d5
260e7b8  mov      r8d, 1
260e7be  mov      rcx, r13
260e7c1  mov      rdx, r12
260e7c4  lea      r9, [rbp + 0x128a0]
260e7cb  call     0xac2b20
260e7d0  jmp      0x260dfd7
260e7d5  mov      rcx, r13
260e7d8  mov      rdx, r12
260e7db  lea      r8, [rbp + 0x128a0]
260e7e2  call     0x35dec30
260e7e7  nop      
260e7e8  jmp      0x260dfd7
260e7ed  mov      qword ptr [rsi], 0xffffffffffffffff
260e7f4  mov      rcx, qword ptr [rbp + 0x1b770]
260e7fb  mov      rax, qword ptr [rbp + 0x1b778]
260e802  mov      qword ptr [rbp + 0x1b7d0], rax
260e809  mov      qword ptr [rbp + 0x1b7d8], 0
260e814  mov      qword ptr [rbp + 0x1b7a0], rcx
260e81b  mov      rax, qword ptr [rbp + 0x1b7d8]
260e822  cmp      qword ptr [rbp + 0x1b7d0], rax
260e829  je       0x260e847
260e82b  inc      rax
260e82e  mov      qword ptr [rbp + 0x1b7d8], rax
260e835  lea      rdi, [rcx + 0x270]
260e83c  call     0x29c310
260e841  nop      
260e842  mov      rcx, rdi
260e845  jmp      0x260e81b
260e847  cmp      qword ptr [rbp + 0x1b768], 0
260e84f  je       0x260e86a
260e851  call     qword ptr [rip + 0x1fb64c9]
260e857  mov      rcx, rax
260e85a  xor      edx, edx
260e85c  mov      r8, qword ptr [rbp + 0x1b7a0]
260e863  call     qword ptr [rip + 0x1fb64af]
260e869  nop      
260e86a  lea      rcx, [rbp + 0x10a90]
260e871  call     0x24ea030
260e876  nop      
260e877  mov      byte ptr [rbp + 0x1b7e4], 0
260e87e  lea      rcx, [rbp - 0x20]
260e882  call     0x234ded0
260e887  nop      
260e888  jmp      0x260d8b5
260e88d  lea      rcx, [rip + 0x236002c]
260e894  lea      r8, [rip + 0x236006d]
260e89b  mov      edx, 0x39
260e8a0  call     0x4495a80
260e8a5  nop      
260e8a6  jmp      0x260ecec
260e8ab  mov      rcx, qword ptr [rbp + 0x125d0]
260e8b2  mov      rax, qword ptr [rbp + 0x125d8]
260e8b9  mov      rdx, qword ptr [rdi - 0x2a0]
260e8c0  mov      qword ptr [rbp + 0x128b0], rdx
260e8c7  movdqu   xmm0, xmmword ptr [rdi - 0x2b0]
260e8cf  movdqa   xmmword ptr [rbp + 0x128a0], xmm0
260e8d7  mov      rax, qword ptr [rax + 0x198]
260e8de  mov      byte ptr [rbp + 0x1b7e7], 1
260e8e5  lea      r8, [rbp + 0x128a0]
260e8ec  xor      edx, edx
260e8ee  call     rax
260e8f0  nop      
260e8f1  mov      rcx, qword ptr [rbp + 0x125d0]
260e8f8  mov      rax, qword ptr [rbp + 0x125d8]
260e8ff  mov      rdx, qword ptr [rdi - 0x288]
260e906  mov      qword ptr [rbp + 0x128b0], rdx
260e90d  movdqu   xmm0, xmmword ptr [rdi - 0x298]
260e915  movdqa   xmmword ptr [rbp + 0x128a0], xmm0
260e91d  mov      rax, qword ptr [rax + 0x198]
260e924  mov      byte ptr [rbp + 0x1b7e7], 1
260e92b  lea      r8, [rbp + 0x128a0]
260e932  mov      edx, 1
260e937  call     rax
260e939  nop      
260e93a  mov      byte ptr [rbp + 0x1b7e7], 1
260e941  lea      rdx, [rbp + 0x1b6a8]
260e948  mov      rcx, qword ptr [rbp + 0x1b700]
260e94f  call     0x22e22f0
260e954  nop      
260e955  test     rax, rax
260e958  je       0x260e9d8
260e95a  movzx    eax, byte ptr [rax + 0x9e]
260e961  lea      rcx, [rip + 0x2295100]
260e968  movsxd   rax, dword ptr [rcx + rax*4]
260e96c  add      rax, rcx
260e96f  jmp      rax
260e971  mov      al, 3
260e973  jmp      0x260e9d2
260e975  lock dec qword ptr [rax]
260e979  jne      0x260e988
260e97b  lea      rcx, [rbp + 0x1b6e8]
260e982  call     0x28b50
260e987  nop      
260e988  mov      qword ptr [rsi], 0xffffffffffffffff
260e98f  mov      rax, qword ptr [rbp + 0x1b798]
260e996  test     rax, rax
260e999  je       0x260e7f4
260e99f  call     qword ptr [rip + 0x1fb637b]
260e9a5  mov      rcx, rax
260e9a8  xor      edx, edx
260e9aa  mov      r8, qword ptr [rbp + 0x1b788]
260e9b1  call     qword ptr [rip + 0x1fb6361]
260e9b7  jmp      0x260e7f4
260e9bc  mov      al, 7
260e9be  jmp      0x260e9d2
260e9c0  cmp      qword ptr [rbp + 0x1b7a0], 0
260e9c8  sete     al
260e9cb  shl      al, 3
260e9ce  jmp      0x260e9d2
260e9d0  mov      al, 5
260e9d2  mov      byte ptr [rbp + 0x12890], al
260e9d8  mov      rcx, qword ptr [rbp + 0x125d0]
260e9df  mov      rax, qword ptr [rbp + 0x125d8]
260e9e6  xor      edx, edx
260e9e8  cmp      qword ptr [rbp + 0x1b7a0], 1
260e9f0  sete     dl
260e9f3  mov      byte ptr [rbp + 0x128d0], 4
260e9fa  mov      qword ptr [rbp + 0x128a0], rdx
260ea01  mov      qword ptr [rbp + 0x128a8], r14
260ea08  mov      qword ptr [rbp + 0x128b0], 1
260ea13  mov      qword ptr [rbp + 0x128b8], rbx
260ea1a  mov      rdx, qword ptr [rbp + 0x1b908]
260ea21  mov      qword ptr [rbp + 0x128c0], rdx
260ea28  mov      qword ptr [rbp + 0x128c8], r12
260ea2f  mov      rax, qword ptr [rax + 0x38]
260ea33  mov      byte ptr [rbp + 0x1b7e7], 1
260ea3a  lea      rdx, [rbp + 0x128a0]
260ea41  call     rax
260ea43  nop      
260ea44  lea      rcx, [rbp + 0x8ff0]
260ea4b  lea      rdx, [rbp + 0x10a90]
260ea52  mov      r8d, 0x1e10
260ea58  call     0x4492083
260ea5d  movdqu   xmm6, xmmword ptr [rdi - 0x28]
260ea62  lea      rdx, [rdi - 0x90]
260ea69  movups   xmm7, xmmword ptr [rdi - 0x70]
260ea6d  lea      rcx, [rbp + 0x128a0]
260ea74  call     0x2fdf9f0
260ea79  nop      
260ea7a  movups   xmmword ptr [rbp + 0x128c0], xmm7
260ea81  movups   xmm0, xmmword ptr [rbp + 0x128a0]
260ea88  movdqu   xmm1, xmmword ptr [rbp + 0x128b0]
260ea90  movaps   xmmword ptr [rbp + 0x1b570], xmm0
260ea97  movdqa   xmmword ptr [rbp + 0x1b580], xmm1
260ea9f  movdqu   xmm0, xmmword ptr [rbp + 0x128c0]
260eaa7  movdqa   xmmword ptr [rbp + 0x1b590], xmm0
260eaaf  movups   xmm7, xmmword ptr [rdi - 0x40]
260eab3  add      rdi, -0x60
260eab7  lea      rcx, [rbp + 0x128a0]
260eabe  mov      rdx, rdi
260eac1  call     0x2fdf9f0
260eac6  nop      
260eac7  mov      rbx, qword ptr [rbp + 0x1b708]
260eace  movups   xmmword ptr [rbp + 0x128c0], xmm7
260ead5  movups   xmm0, xmmword ptr [rbp + 0x128a0]
260eadc  movups   xmm1, xmmword ptr [rbp + 0x128b0]
260eae3  movaps   xmmword ptr [rbp + 0x1ac90], xmm0
260eaea  movaps   xmmword ptr [rbp + 0x1aca0], xmm1
260eaf1  movups   xmm0, xmmword ptr [rbp + 0x128c0]
260eaf8  movaps   xmmword ptr [rbp + 0x1acb0], xmm0
260eaff  movaps   xmm0, xmmword ptr [rbp + 0x1b570]
260eb06  movaps   xmm1, xmmword ptr [rbp + 0x1b580]
260eb0d  movaps   xmm2, xmmword ptr [rbp + 0x1b590]
260eb14  movaps   xmmword ptr [rbp + 0x1ac60], xmm0
260eb1b  movaps   xmmword ptr [rbp + 0x1ac70], xmm1
260eb22  movaps   xmmword ptr [rbp + 0x1ac80], xmm2
260eb29  lea      rdi, [rbp + 0x128a0]
260eb30  lea      rdx, [rbp + 0x8ff0]
260eb37  mov      r8d, 0x1e10
260eb3d  mov      rcx, rdi
260eb40  call     0x4492083
260eb45  movaps   xmm0, xmmword ptr [rbp + 0x1ac60]
260eb4c  movdqa   xmm1, xmmword ptr [rbp + 0x1ac70]
260eb54  movdqa   xmm2, xmmword ptr [rbp + 0x1ac80]
260eb5c  movdqa   xmm3, xmmword ptr [rbp + 0x1ac90]
260eb64  movaps   xmmword ptr [rbp + 0x146b0], xmm0
260eb6b  movdqa   xmmword ptr [rbp + 0x146c0], xmm1
260eb73  movdqa   xmmword ptr [rbp + 0x146d0], xmm2
260eb7b  movdqa   xmmword ptr [rbp + 0x146e0], xmm3
260eb83  movaps   xmm0, xmmword ptr [rbp + 0x1aca0]
260eb8a  movaps   xmmword ptr [rbp + 0x146f0], xmm0
260eb91  movdqa   xmm0, xmmword ptr [rbp + 0x1acb0]
260eb99  movdqa   xmmword ptr [rbp + 0x14700], xmm0
260eba1  mov      r8d, 0x1e70
260eba7  mov      rcx, rsi
260ebaa  mov      rdx, rdi
260ebad  call     0x4492083
260ebb2  movdqa   xmmword ptr [rsi + 0x1e70], xmm6
260ebba  mov      qword ptr [rsi + 0x1e80], r13
260ebc1  mov      byte ptr [rsi + 0x1e88], bl
260ebc7  mov      byte ptr [rbp + 0x1b7e4], 0
260ebce  lea      rcx, [rbp - 0x20]
260ebd2  call     0x234ded0
260ebd7  nop      
260ebd8  jmp      0x260d8b5
260ebdd  mov      ecx, 8
260ebe2  mov      edx, 0x1588
260ebe7  call     0x4492b95
260ebec  nop      
260ebed  jmp      0x260ecec
260ebf2  mov      ecx, 8
260ebf7  mov      edx, 0x68
260ebfc  call     0x4492b95
260ec01  nop      
260ec02  jmp      0x260ecec
260ec07  mov      ecx, 8
260ec0c  mov      edx, 0x3050
260ec11  call     0x4492b95
260ec16  nop      
260ec17  jmp      0x260ecec
260ec1c  mov      ecx, 8
260ec21  mov      edx, 0x7aa8
260ec26  call     0x4492b95
260ec2b  nop      
260ec2c  jmp      0x260ecec
260ec31  mov      byte ptr [rbp + 0x1b7e1], 1
260ec38  lea      rcx, [rip + 0x2233d91]
260ec3f  lea      r8, [rip + 0x2233dfa]
260ec46  mov      edx, 0x70
260ec4b  call     0x44957c0
260ec50  nop      
260ec51  jmp      0x260ecec
260ec56  mov      ecx, 1
260ec5b  mov      r8, r14
260ec5e  jmp      0x260dbd3
260ec63  mov      ecx, 1
260ec68  jmp      0x260dc53
260ec6d  mov      ecx, 1
260ec72  mov      rdx, r14
260ec75  call     0x4492baf
260ec7a  nop      
260ec7b  jmp      0x260ecec
260ec7d  mov      eax, 8
260ec82  mov      qword ptr [rbp + 0x1b7d0], rax
260ec89  mov      byte ptr [rbp + 0x1b7e0], 1
260ec90  mov      rcx, qword ptr [rbp + 0x1b7d0]
260ec97  mov      rdx, r12
260ec9a  call     0x4492baf
260ec9f  nop      
260eca0  jmp      0x260ecec
260eca2  mov      ecx, 0x10
260eca7  mov      rdx, r12
260ecaa  call     0x4492b95
260ecaf  nop      
260ecb0  jmp      0x260ecec
260ecb2  mov      eax, 1
260ecb7  mov      qword ptr [rbp + 0x1b7d0], rax
260ecbe  mov      rcx, qword ptr [rbp + 0x1b7d0]
260ecc5  mov      rdx, r12
260ecc8  call     0x4492baf
260eccd  nop      
260ecce  jmp      0x260ecec
260ecd0  mov      eax, 8
260ecd5  mov      qword ptr [rbp + 0x1b7d0], rax
260ecdc  mov      rcx, qword ptr [rbp + 0x1b7d0]
260ece3  mov      rdx, r12
260ece6  call     0x4492baf
260eceb  nop      
260ecec  ud2      
