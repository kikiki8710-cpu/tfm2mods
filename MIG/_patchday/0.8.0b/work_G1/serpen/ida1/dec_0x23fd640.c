// rva 0x23fd640  func 0x23fd640..0x23fdcb9
char __fastcall sub_1423FD640(__int64 a1, _QWORD *a2)
{
  char result; // al
  __int64 v4; // rdi
  void *v5; // rbx
  __int64 v6; // rdi
  HANDLE ProcessHeap; // rax
  __int64 v8; // rdi
  __int64 v9; // rdx
  __int64 v10; // rax
  __int64 v11; // rbx
  int v12; // edi
  __m128i v13; // xmm0
  __m128i v14; // xmm1
  __m128i v15; // xmm2
  char v16; // r15
  bool v17; // zf
  _QWORD *v18; // rdx
  __int64 v19; // rbx
  char *v20; // rcx
  _BYTE *v21; // rbx
  __int64 v22; // rbx
  __int64 v23; // rcx
  int v24; // eax
  char *v25; // r8
  _BYTE *v26; // rbx
  __int64 v27; // rcx
  __int64 v28; // rax
  __int64 v29; // rdx
  unsigned int v30; // r8d
  __int64 v31; // rcx
  __int64 v32; // r9
  __int64 v33; // rax
  unsigned __int64 v34; // kr40_8
  __int64 v35; // r10
  bool v36; // cf
  __int64 v37; // rbx
  _QWORD *v38; // r14
  unsigned __int64 v39; // rax
  __int64 v41; // rcx
  __int64 v42; // rdx
  __m128i v43; // xmm0
  __m128i v44; // xmm0
  __int64 i; // r8
  unsigned __int64 v46; // rax
  __m128i v47; // xmm2
  __int64 v49; // r10
  int v50; // r10d
  char v51; // cl
  __int64 v52; // rax
  __int64 v53; // rcx
  __int64 v54; // rax
  __int64 v55; // rcx
  __int64 v56; // r14
  __int64 v57; // r15
  __int64 v58; // r12
  char v59; // bl
  _QWORD *v60; // rcx
  __int64 v61; // rax
  __int64 v62; // rsi
  __m128i si128; // xmm1
  __m128i v64; // xmm2
  __m128i v65; // xmm3
  _QWORD v66[976]; // [rsp+40h] [rbp-40h] BYREF
  _QWORD Src[976]; // [rsp+1EC0h] [rbp+1E40h] BYREF
  __int64 v68; // [rsp+3D40h] [rbp+3CC0h]
  char v69; // [rsp+3D48h] [rbp+3CC8h]
  LPVOID lpMem[2]; // [rsp+3D58h] [rbp+3CD8h] BYREF
  __m128i v71; // [rsp+3D68h] [rbp+3CE8h] BYREF
  __m128i v72; // [rsp+3D78h] [rbp+3CF8h] BYREF
  __m128i v73[3]; // [rsp+3D88h] [rbp+3D08h] BYREF
  __int64 v74; // [rsp+3DB8h] [rbp+3D38h]
  _QWORD *v75; // [rsp+3DC0h] [rbp+3D40h]
  unsigned __int64 v76; // [rsp+3DC8h] [rbp+3D48h]

  v76 = 0xFFFFFFFFFFFFFFFEuLL;
  result = 1;
  if ( !__OFSUB__(0, a2[3]) )
    return result;
  v4 = a2[0xD];
  Src[0] = 0;
  Src[1] = 8;
  Src[2] = aPauseUi_1;
  Src[3] = 8;
  Src[4] = 0;
  Src[5] = 8;
  Src[6] = 0x2E0000002ELL;
  LOBYTE(Src[7]) = 1;
  LOWORD(Src[8]) = 1;
  sub_1401AF5A0(lpMem, Src);
  v5 = lpMem[1];
  v6 = sub_1401C4310(v4, lpMem[1], v71.m128i_i64[0]);
  if ( lpMem[0] != nullptr )
  {
    ProcessHeap = GetProcessHeap();
    HeapFree(ProcessHeap, 0, v5);
  }
  if ( v6 == 0 )
  {
    __eh34_enter_wind_state(0xFFFFFFFF, 0);
    result = 0;
    if ( __eh34_unwind(0) )
    {
unwind_state_0:
      ++v75[2];
      __eh34_propagate_exception_into_caller(0, 0xFFFFFFFF);
    }
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    return result;
  }
  v8 = (*(__int64 (__fastcall **)(_QWORD))(*(_QWORD *)(v6 + 0x238) + 0x48LL))(*(_QWORD *)(v6 + 0x230));
  (*(void (__fastcall **)(_QWORD *, __int64))(v9 + 0x18))(Src, v8);
  result = 0;
  if ( v8 == 0 || (Src[0] ^ 0x8699193BE2393EDCuLL | Src[1] ^ 0xB1F13B82ECFB9F6AuLL) != 0 )
    return result;
  v10 = *(_QWORD *)(v8 + 0x18);
  if ( *(_QWORD *)(v10 + 0x10) != 0 )
    sub_144495740(&stru_144884EF8);
  v75 = *(_QWORD **)(v8 + 0x18);
  *(_QWORD *)(v10 + 0x10) = 0xFFFFFFFFFFFFFFFFuLL;
  v11 = a2[6];
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  sub_1400667D0(lpMem, a2[5], v11, ".", 1);
  v12 = (_DWORD)v75 + 0x18;
  Src[0xC] = v74;
  *(__m128i *)&Src[0xA] = v73[2];
  *(__m128i *)&Src[8] = v73[1];
  v13 = _mm_loadu_si128((const __m128i *)lpMem);
  v14 = _mm_loadu_si128(&v71);
  v15 = _mm_loadu_si128(&v72);
  *(__m128i *)&Src[6] = _mm_loadu_si128(v73);
  *(__m128i *)&Src[4] = v15;
  *(__m128i *)&Src[2] = v14;
  *(__m128i *)Src = v13;
  Src[0xD] = 0;
  Src[0xE] = v11;
  LOWORD(Src[0xF]) = 1;
  v16 = 0;
  do
  {
    if ( BYTE1(Src[0xF]) != 0 )
      goto LABEL_73;
    sub_1424CFB90(lpMem, Src);
    if ( LODWORD(lpMem[0]) == 1 )
    {
      Src[0xD] = v71.m128i_i64[0];
    }
    else
    {
      if ( BYTE1(Src[0xF]) != 0 )
        goto LABEL_73;
      BYTE1(Src[0xF]) = 1;
      if ( LOBYTE(Src[0xF]) == 0 && Src[0xE] == Src[0xD] )
        goto LABEL_73;
    }
    v17 = (v16 & 1) == 0;
    v16 = 1;
  }
  while ( v17 );
  if ( BYTE1(Src[0xF]) != 0 )
    goto LABEL_73;
  v19 = Src[9];
  sub_1424CFB90(lpMem, Src);
  if ( LODWORD(lpMem[0]) == 1 )
  {
    v20 = (char *)lpMem[1] - Src[0xD];
    v21 = (_BYTE *)(Src[0xD] + v19);
  }
  else
  {
    if ( BYTE1(Src[0xF]) != 0 )
      goto LABEL_73;
    if ( LOBYTE(Src[0xF]) == 1 )
    {
      v22 = Src[0xD];
      v23 = Src[0xE];
    }
    else
    {
      v22 = Src[0xD];
      v23 = Src[0xE];
      if ( Src[0xE] == Src[0xD] )
        goto LABEL_73;
    }
    v20 = (char *)(v23 - v22);
    v21 = (_BYTE *)(Src[9] + v22);
  }
  if ( v20 == nullptr )
    goto LABEL_73;
  if ( v20 == (char *)1 )
  {
    v24 = (unsigned __int8)*v21;
    if ( v24 != 0x2B && v24 != 0x2D )
      goto LABEL_35;
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
LABEL_73:
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    goto LABEL_19;
  }
  LOBYTE(v24) = *v21;
LABEL_35:
  v25 = (char *)((_BYTE)v24 == 0x2B);
  v26 = &v21[(_QWORD)v25];
  if ( (unsigned __int64)(v20 - v25) >= 0x11 )
  {
    v31 = v25 - v20;
    v28 = 0;
    v32 = 0;
    while ( v32 + v31 != 0 )
    {
      v34 = v28;
      v33 = 0xA * v28;
      if ( is_mul_ok(0xAu, v34) )
      {
        v35 = (unsigned int)(unsigned __int8)v26[v32] - 0x30;
        v36 = __CFADD__(v35, v33);
        v28 = v35 + v33;
        if ( (unsigned int)v35 <= 9 )
        {
          ++v32;
          if ( !v36 )
            continue;
        }
      }
      goto LABEL_73;
    }
  }
  else
  {
    if ( v20 != v25 )
    {
      v27 = v25 - v20;
      v28 = 0;
      v29 = 0;
      while ( 1 )
      {
        v30 = (unsigned __int8)v26[v29] - 0x30;
        if ( v30 > 9 )
          goto LABEL_73;
        v28 = v30 + 0xA * v28;
        if ( ++v29 + v27 == 0 )
          goto LABEL_69;
      }
    }
    v28 = 0;
  }
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
LABEL_69:
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  lpMem[0] = (LPVOID)v28;
  v18 = v75;
  if ( v75[0x1F02] != 0 )
  {
    v37 = v28;
    v38 = v75;
    v39 = sub_1401CE7A0(v75 + 0x1F03, lpMem);
    v41 = v38[0x1EFF];
    v42 = v38[0x1F00];
    v43 = _mm_cvtsi32_si128(v39 >> 0x39);
    v44 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v43, v43), 0), 0x44);
    for ( i = 0; ; i += 0x10 )
    {
      v46 = v42 & v39;
      v47 = _mm_loadu_si128((const __m128i *)(v41 + v46));
      _R9D = _mm_movemask_epi8(_mm_cmpeq_epi8(v47, v44));
      if ( _R9D != 0 )
        break;
LABEL_54:
      if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v47, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
        goto LABEL_19;
      v39 = i + v46 + 0x10;
    }
    v49 = v37;
    while ( 1 )
    {
      __asm { tzcnt   r11d, r9d }
      _R11 = 0xFFFFFFFFFFFFFCA0uLL * (v42 & (v46 + _R11));
      if ( v49 == *(_QWORD *)(v41 + _R11 - 0x360) )
        break;
      v50 = _R9D - 1;
      LOWORD(v50) = _R9D & (_R9D - 1);
      v17 = (_WORD)v50 == 0;
      _R9D = v50;
      v49 = v37;
      if ( v17 )
        goto LABEL_54;
    }
    v51 = sub_141FE7A70(_R11 + v41 - 0x358, v42, i);
    result = 1;
    if ( v51 == 0 )
      goto LABEL_20;
    v18 = v75;
    v52 = v75[0x54A];
    if ( v52 != 0 )
    {
      v53 = v75[0x549];
      v54 = 0x20 * v52;
      if ( *(_BYTE *)(v53 + v54 - 0x20) == 7 )
      {
        v55 = v54 + v53;
        v56 = *(_QWORD *)(v55 - 0x18);
        v57 = *(_QWORD *)(v55 - 0x10);
        sub_14260D6D0((unsigned int)Src, v12, v37, v56, v57, 0);
        if ( Src[0] != 0xFFFFFFFFFFFFFFFFuLL )
        {
          memcpy(v66, Src, sizeof(v66));
          v58 = v68;
          v59 = v69;
          v60 = v75;
          v61 = v75[0x54A];
          if ( v61 != 0 )
            v75[0x54A] = v61 - 1;
          v60[0x2ED] = v56;
          v60[0x2EE] = v57;
          v62 = a2[0x18];
          memcpy(Src, v66, 0x1E10u);
          si128 = _mm_load_si128((const __m128i *)&v66[0x3C4]);
          v64 = _mm_load_si128((const __m128i *)&v66[0x3C6]);
          v65 = _mm_load_si128((const __m128i *)&v66[0x3C8]);
          *(_OWORD *)&Src[0x3C2] = *(_OWORD *)&v66[0x3C2];
          *(__m128i *)&Src[0x3C4] = si128;
          *(__m128i *)&Src[0x3C6] = v64;
          *(__m128i *)&Src[0x3C8] = v65;
          *(_OWORD *)&Src[0x3CA] = *(_OWORD *)&v66[0x3CA];
          *(_OWORD *)&Src[0x3CC] = *(_OWORD *)&v66[0x3CC];
          *(__m128i *)&Src[0x3CE] = _mm_load_si128((const __m128i *)&v66[0x3CE]);
          v68 = v58;
          v69 = v59 & 1;
          __eh34_enter_wind_state(0xFFFFFFFF, 0);
          sub_142436140(v62, Src);
          if ( __eh34_unwind(0) )
            goto unwind_state_0;
          __eh34_exit_wind_state(0, 0xFFFFFFFF);
          result = 1;
          goto LABEL_20;
        }
LABEL_19:
        result = 0;
LABEL_20:
        v18 = v75;
        goto LABEL_21;
      }
    }
  }
  result = 0;
LABEL_21:
  ++v18[2];
  return result;
}
