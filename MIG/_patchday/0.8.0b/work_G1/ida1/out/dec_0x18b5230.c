// rva 0x18b5230  func 0x18b5230..0x18b54e2
void __fastcall sub_1418B5230(_QWORD *a1, __int64 a2, _QWORD *a3, _BYTE *a4, __int64 a5)
{
  _QWORD *v5; // rbx
  __int64 v6; // rax
  unsigned __int64 i; // r14
  size_t v8; // r15
  const void *v9; // r12
  __int64 v10; // rbp
  _QWORD *v11; // rdi
  __int64 v12; // r13
  __int64 v13; // rsi
  __int64 v14; // rax
  __int64 v15; // rax
  unsigned __int64 v16; // rcx
  __int64 v17; // rdx
  unsigned __int64 v18; // r8
  _BYTE *v21; // [rsp+40h] [rbp-58h]
  __int64 v22; // [rsp+48h] [rbp-50h]
  _BYTE *v23; // [rsp+50h] [rbp-48h]

  if ( a2 != 0 )
  {
    v21 = &a4[a5];
    v5 = &a1[2 * a2];
    v6 = 4;
    for ( i = 0; ; ++i )
    {
      if ( a4 == v21 )
        return;
      v22 = v6;
      v23 = a4;
      switch ( *a4 )
      {
        case 0:
        case 7:
          goto LABEL_4;
        case 1:
          v8 = 0x18;
          v9 = &unk_144775488;
          goto LABEL_21;
        case 2:
          v8 = 0x14;
          v9 = &unk_1447754A0;
          goto LABEL_21;
        case 3:
          v8 = 0xF;
          v9 = &unk_1447754B4;
          goto LABEL_21;
        case 4:
          v8 = 0x14;
          v9 = &unk_1447754C3;
          goto LABEL_21;
        case 5:
          v8 = 0x14;
          v9 = &unk_1447754D7;
          goto LABEL_21;
        case 6:
          v8 = 0x11;
          v9 = &unk_1447754EB;
          goto LABEL_21;
        case 8:
          v8 = 0x15;
          v9 = &unk_1447754FC;
          goto LABEL_21;
        case 9:
          v8 = 0xC;
          v9 = &unk_144775511;
          goto LABEL_21;
        case 0xA:
          v8 = 0x11;
          v9 = &unk_14477551D;
          goto LABEL_21;
        case 0xB:
          v8 = 0x10;
          v9 = &unk_14477552E;
          goto LABEL_21;
        case 0xC:
          v8 = 0xF;
          v9 = &unk_14477553E;
          goto LABEL_21;
        case 0xD:
          v8 = 0xE;
          v9 = &unk_14477554D;
          goto LABEL_21;
        case 0xE:
          v8 = 0xA;
          v9 = &unk_14477555B;
          goto LABEL_21;
        case 0xF:
          v8 = 0x11;
          v9 = &unk_144775565;
LABEL_21:
          v10 = 0;
          v11 = a1;
          break;
      }
      while ( 1 )
      {
        v12 = *v11;
        v13 = v11[1];
        v14 = (*(__int64 (__fastcall **)(_QWORD))(v13 + 0x58))(*v11);
        if ( *(_QWORD *)(v14 + 0x10) == v8 && memcmp(*(const void **)(v14 + 8), v9, v8) == 0 && (*(unsigned __int8 (__fastcall **)(__int64))(v13 + 0x50))(v12) != 0 )
          break;
        ++v10;
        v11 += 2;
        if ( v11 == v5 )
          goto LABEL_4;
      }
      v15 = a3[1];
      v16 = a3[2];
      if ( v16 == 0 )
      {
LABEL_34:
        if ( i < v16 )
        {
          *(_QWORD *)(v15 + 8 * i) = v10;
        }
        else if ( i == v16 )
        {
          if ( i == *a3 )
          {
            sub_144496C40(a3);
            v15 = a3[1];
          }
          *(_QWORD *)(v15 + 8 * i) = v10;
          a3[2] = i + 1;
        }
        goto LABEL_4;
      }
      if ( v16 == 1 )
        break;
      v17 = 0;
      v18 = 0;
      do
      {
        v18 += ((i != v17) & (unsigned __int8)(*(_QWORD *)(v15 + 8 * v17) == v10)) + (unsigned __int64)((v17 + 1 != i) & (unsigned __int8)(*(_QWORD *)(v15 + 8 * v17 + 8) == v10));
        v17 += 2;
      }
      while ( v17 != (v16 & 0xFFFFFFFFFFFFFFFEuLL) );
      if ( (v16 & 1) != 0 )
        goto LABEL_32;
LABEL_33:
      if ( v18 <= 1 )
        goto LABEL_34;
LABEL_4:
      v6 = v22 - 1;
      a4 = v23 + 1;
      if ( v22 == 1 )
        return;
    }
    v17 = 0;
    v18 = 0;
LABEL_32:
    v18 += (v17 != i) & (unsigned __int8)(*(_QWORD *)(v15 + 8 * v17) == v10);
    goto LABEL_33;
  }
}
