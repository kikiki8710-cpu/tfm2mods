// rva 0x1ca5de0  func 0x1ca5de0..0x1ca614d
__int64 __fastcall sub_141CA5DE0(unsigned __int64 a1, __int64 a2, __int64 *a3, int a4, int a5, unsigned __int64 a6, char a7, char a8, __int64 a9)
{
  __int64 v9; // r11
  unsigned __int64 v10; // rsi
  int v11; // ebx
  unsigned __int64 v12; // r14
  char v13; // r10
  volatile signed __int64 *v14; // rax
  unsigned __int64 v15; // rax
  unsigned __int64 v16; // rdi
  unsigned __int64 v17; // rax
  __int64 v18; // r14
  __int64 v19; // r8
  char v20; // cl
  volatile signed __int64 *v21; // rdx
  __int64 v22; // rdi
  __int64 v23; // rdx
  bool v24; // cf
  unsigned __int64 v25; // rdx
  __int64 result; // rax
  __int64 v27; // rdx
  char v28; // [rsp+22h] [rbp-56h] BYREF
  bool v29; // [rsp+23h] [rbp-55h] BYREF
  int v30; // [rsp+24h] [rbp-54h] BYREF
  unsigned __int64 v31; // [rsp+28h] [rbp-50h] BYREF
  _QWORD v32[9]; // [rsp+30h] [rbp-48h] BYREF

  v10 = a1;
  v11 = a5;
  v30 = a4;
  v28 = a8;
  v12 = *(_QWORD *)(a1 + 0xC8);
  if ( v12 == 0xF )
  {
    v13 = 1;
    if ( byte_145EE9478 == 0 )
      goto LABEL_8;
    v14 = (volatile signed __int64 *)&unk_145EE9F00;
    goto LABEL_7;
  }
  if ( (_DWORD)v12 != 3 )
  {
    v13 = 0;
    v15 = a3[1];
    v16 = 0xFFFFFFFFFFFFFFFFuLL;
    if ( v15 != 0xFFFFFFFFFFFFFFFFuLL )
      goto LABEL_9;
LABEL_14:
    if ( *(_DWORD *)(a1 + 0xB8) == 0xFFFFFFFF )
      goto LABEL_17;
    goto LABEL_11;
  }
  v13 = 0;
  if ( byte_145EE9478 != 0 )
  {
    v14 = (volatile signed __int64 *)&unk_145EE9E98;
LABEL_7:
    _InterlockedIncrement64(v14);
  }
LABEL_8:
  v15 = a3[1];
  v16 = 0xFFFFFFFFFFFFFFFFuLL;
  if ( v15 == 0xFFFFFFFFFFFFFFFFuLL )
    goto LABEL_14;
LABEL_9:
  v9 = *a3;
  if ( *a3 == *(_QWORD *)(a1 + 0x640) )
  {
    if ( *(_DWORD *)(a1 + 0xB8) != 0xFFFFFFFF )
      goto LABEL_11;
LABEL_17:
    *(_QWORD *)(v10 + 0x70) = (_DWORD)v16 != 0xFFFFFFFF;
    *(_QWORD *)(v10 + 0x78) = v9;
    *(_DWORD *)(v10 + 0x778) = a4;
    if ( v16 != 0 )
      goto LABEL_20;
    goto LABEL_18;
  }
  a1 = a3[2];
  v16 = v15;
  if ( *(_DWORD *)(v10 + 0xB8) == 0xFFFFFFFF )
    goto LABEL_17;
LABEL_11:
  if ( v16 == 0 )
  {
LABEL_18:
    if ( a1 > 1 )
      sub_1444958A3(a1, 2, &stru_1447BAA60);
    *(_QWORD *)(v10 + 8 * a1 + 0x738) = 0xB4;
  }
LABEL_20:
  v17 = a6;
  v24 = v12 < 2;
  v18 = v12 - 2;
  v19 = 6;
  if ( !v24 )
    v19 = v18;
  switch ( v19 )
  {
    case 1LL:
      if ( *(_BYTE *)(v10 + 0x179) != 0 )
      {
        *(_QWORD *)(v10 + 0xE8) = (_DWORD)v16 != 0xFFFFFFFF;
        *(_QWORD *)(v10 + 0xF0) = v9;
        *(_BYTE *)(v10 + 0x179) = 0;
      }
      break;
    case 2LL:
      *(_QWORD *)(v10 + 0x100) = v9;
      *(_QWORD *)(v10 + 0x108) = v16;
      *(_QWORD *)(v10 + 0x110) = a1;
      break;
    case 4LL:
      *(_QWORD *)(v10 + 0xE8) = (_DWORD)v16 != 0xFFFFFFFF;
      *(_QWORD *)(v10 + 0xF0) = v9;
      break;
    case 5LL:
      if ( *(_QWORD *)(v10 + 0xE8) == 0 )
      {
        *(_QWORD *)(v10 + 0xE8) = (_DWORD)v16 != 0xFFFFFFFF;
        *(_QWORD *)(v10 + 0xF0) = v9;
      }
      if ( (_DWORD)v16 != 0xFFFFFFFF )
      {
        *(_QWORD *)(v10 + 0xF8) = v9;
        *(_QWORD *)(v10 + 0x100) = v16;
        *(_QWORD *)(v10 + 0x108) = a1;
        *(_QWORD *)(v10 + 0x180) = a2;
      }
      break;
    case 6LL:
      if ( *(_QWORD *)(v10 + 0xE0) == 0 )
      {
        *(_QWORD *)(v10 + 0xE0) = (_DWORD)v16 != 0xFFFFFFFF;
        *(_QWORD *)(v10 + 0xE8) = v9;
      }
      if ( (_DWORD)v16 != 0xFFFFFFFF )
      {
        *(_QWORD *)(v10 + 0xF0) = v9;
        *(_QWORD *)(v10 + 0xF8) = v16;
        *(_QWORD *)(v10 + 0x100) = a1;
        *(_QWORD *)(v10 + 0x298) = a2;
      }
      break;
    default:
      break;
  }
  v20 = a7;
  v31 = v17;
  if ( v13 != 0 )
  {
    if ( a4 != 0 )
    {
      if ( *(_BYTE *)(*((_QWORD *)NtCurrentTeb()->ThreadLocalStoragePointer + (unsigned int)TlsIndex) + 0x225A8LL) == 1 )
      {
        v21 = (volatile signed __int64 *)&unk_145EE74E8;
        if ( *(_QWORD *)(v10 + 0x758) >= 0x1389u )
          v21 = (volatile signed __int64 *)&unk_145EE74E0;
      }
      else
      {
        v21 = (volatile signed __int64 *)&unk_145EE78F0;
      }
    }
    else
    {
      v21 = (volatile signed __int64 *)&unk_145EE71F8;
    }
    _InterlockedAdd64(v21, v17);
  }
  v22 = a9;
  if ( v20 == 0 )
    v17 = sub_141C9ACA0(v10, v17);
  v23 = *(_QWORD *)(v10 + 0x6F0);
  v24 = v23 != 0;
  v25 = v23 - 1;
  if ( v25 >= v17 )
    v25 = v17;
  if ( !v24 )
    v25 = v17;
  if ( *(_BYTE *)(v10 + 0x4F8) == 0 )
    v25 = v17;
  result = sub_141C99C20(v10, v25, v22);
  if ( *(_DWORD *)(v10 + 0xC8) == 0xF )
  {
    v29 = v11 == 2;
    v27 = *(_QWORD *)(v10 + 0x640);
    v32[0] = &v31;
    v32[1] = &v28;
    v32[2] = &v30;
    v32[3] = &v29;
    v32[4] = &a5;
    result = sub_141AF3270(v22, v27, v32);
    if ( *(_DWORD *)(v10 + 0xC8) == 0xF )
    {
      result = *(_QWORD *)(v10 + 0xD0);
      if ( (_DWORD)result == 1 )
      {
        *(_QWORD *)(v10 + 0xD0) = 0;
        return sub_141AF2720(v22, *(_QWORD *)(v10 + 0x640));
      }
    }
  }
  return result;
}
