// rva 0x260d6d0  func 0x260d6d0..0x260ecee
__m128i *__fastcall sub_14260D6D0(__m128i *a1, __int64 a2, __int64 a3, void *a4, __int64 a5, unsigned __int64 a6, unsigned __int64 a7)
{
  unsigned __int64 v11; // rax
  __int64 v14; // rdi
  __int64 v15; // rcx
  __m128i v16; // xmm0
  __m128i v17; // xmm0
  __int64 i; // rdx
  unsigned __int64 v19; // rax
  __m128i v20; // xmm2
  unsigned __int64 v22; // r9
  __int64 v23; // rdi
  __int64 v24; // rdx
  __int64 v25; // rax
  __int64 v26; // r8
  bool v27; // zf
  __int64 v28; // rcx
  __int64 v30; // rax
  const __m128i *v31; // rcx
  const __m128i *v33; // rdx
  __m128i si128; // xmm0
  const __m128i *v35; // r10
  __int64 v36; // r14
  __int64 v37; // r11
  __int64 v38; // r12
  __int64 v39; // r13
  unsigned __int32 v40; // r12d
  __int64 v41; // r13
  __int64 v42; // r14
  __int64 v43; // rax
  __int64 v44; // rax
  __int64 v45; // rax
  __int64 v46; // rcx
  _BOOL8 v47; // r13
  __int64 v48; // rcx
  volatile signed __int64 *v49; // rax
  volatile signed __int64 *v50; // r12
  __int64 v51; // rcx
  volatile signed __int64 *v52; // r8
  __int64 v53; // rcx
  __m128i v54; // xmm6
  const void *v55; // r12
  size_t v56; // r14
  void *v57; // rax
  signed __int64 v58; // r13
  __int64 v59; // rcx
  __int128 v60; // xmm7
  const void *v61; // r12
  void *v62; // rax
  __int64 v63; // r14
  __int64 v64; // rcx
  __int64 v65; // rax
  __int64 v66; // r13
  __m128i v67; // xmm0
  __m128i v68; // xmm1
  __m128i v69; // xmm2
  __int64 v70; // rcx
  volatile signed __int64 *v71; // rax
  volatile signed __int64 *v72; // r14
  __int64 v73; // rcx
  void *v74; // rax
  __int64 v75; // r12
  __int64 v76; // rax
  __int64 v77; // rdx
  char *v78; // r13
  unsigned __int64 v79; // r12
  unsigned __int64 v80; // rax
  __int64 v82; // rcx
  __int64 v83; // rdx
  __m128i v84; // xmm0
  __m128i v85; // xmm0
  __int64 j; // r8
  unsigned __int64 v87; // rax
  __m128i v88; // xmm1
  unsigned __int64 v90; // r11
  __int64 v91; // rcx
  size_t v92; // r14
  const void *v93; // r12
  void *v94; // rax
  const void *v95; // rdx
  __int64 v96; // r12
  __int64 v97; // rax
  volatile signed __int64 *v98; // rax
  __int64 v99; // rdx
  __int64 v100; // r14
  __int64 v101; // r12
  __int128 v102; // xmm7
  __int128 v103; // xmm8
  __int128 v104; // xmm9
  __int128 v105; // xmm10
  __int128 v106; // xmm11
  __int128 v107; // xmm12
  __int128 v108; // xmm13
  __int128 v109; // xmm14
  __int128 v110; // xmm15
  char *v111; // r8
  __int64 v112; // r14
  size_t v113; // r9
  unsigned __int64 v114; // r12
  __int64 v115; // rcx
  __int64 v116; // rax
  char *v117; // r12
  unsigned __int64 v118; // r14
  void *v119; // r9
  __m128i v120; // xmm0
  __m128i v121; // xmm1
  void *v122; // r9
  size_t v123; // r8
  unsigned __int64 v124; // r14
  __int64 v125; // rcx
  const void *v126; // rdx
  __int64 v127; // rax
  __int64 v128; // rcx
  __int64 v129; // rcx
  signed __int64 v130; // r12
  void *v131; // rax
  __int64 v132; // r14
  void *v133; // r14
  HANDLE ProcessHeap; // rax
  void *v135; // r8
  __int64 v136; // rcx
  unsigned __int64 v137; // r14
  const void *v138; // rdx
  const void *v139; // r13
  __int64 v140; // rax
  __int64 v141; // r13
  void *v142; // r12
  HANDLE v143; // rax
  __int64 v144; // rax
  __int64 v145; // rdx
  __int64 v146; // r12
  __int64 v147; // r13
  HANDLE v148; // rax
  __int64 v149; // rax
  __int64 v150; // r13
  char *v151; // rcx
  char *v152; // rdi
  HANDLE v153; // rax
  void (__fastcall *v154)(_QWORD, _QWORD, _BYTE *); // rax
  void (__fastcall *v155)(_QWORD, __int64, _BYTE *); // rax
  __int64 v156; // rax
  char v157; // al
  HANDLE v158; // rax
  void (__fastcall *v159)(_QWORD, _BYTE *); // rax
  __m128i v160; // xmm6
  __int128 v161; // xmm7
  __m128i v162; // xmm1
  __m128i v163; // xmm7
  __int8 v164; // bl
  __m128i v165; // xmm1
  __m128i v166; // xmm2
  __m128i v167; // xmm3
  volatile signed __int64 *v168; // rdi
  volatile signed __int64 *v169; // rbx
  char *v170; // rsi
  _BYTE v171[31384]; // [rsp+60h] [rbp-20h] BYREF
  _BYTE Src[5496]; // [rsp+7AF8h] [rbp+7A78h] BYREF
  __m128i v173[1962]; // [rsp+9070h] [rbp+8FF0h] BYREF
  _QWORD v174[962]; // [rsp+10B10h] [rbp+10A90h] BYREF
  _BYTE v175[31400]; // [rsp+12920h] [rbp+128A0h] BYREF
  _QWORD v176[291]; // [rsp+1A3C8h] [rbp+1A348h] BYREF
  __m128i v177[145]; // [rsp+1ACE0h] [rbp+1AC60h] BYREF
  volatile signed __int64 *v178[6]; // [rsp+1B5F0h] [rbp+1B570h] BYREF
  void *v179; // [rsp+1B620h] [rbp+1B5A0h]
  char *v180; // [rsp+1B628h] [rbp+1B5A8h]
  __m128i v181; // [rsp+1B630h] [rbp+1B5B0h]
  __int128 v182; // [rsp+1B640h] [rbp+1B5C0h]
  __int128 v183; // [rsp+1B650h] [rbp+1B5D0h]
  __int128 v184; // [rsp+1B660h] [rbp+1B5E0h]
  __int128 v185; // [rsp+1B670h] [rbp+1B5F0h]
  __int128 v186; // [rsp+1B680h] [rbp+1B600h]
  __int128 v187; // [rsp+1B690h] [rbp+1B610h]
  __int128 v188; // [rsp+1B6A0h] [rbp+1B620h]
  __int128 v189; // [rsp+1B6B0h] [rbp+1B630h]
  __int128 v190; // [rsp+1B6C0h] [rbp+1B640h]
  void *v191; // [rsp+1B6D0h] [rbp+1B650h]
  __m128i v192; // [rsp+1B6E0h] [rbp+1B660h] BYREF
  __m128i v193; // [rsp+1B6F0h] [rbp+1B670h] BYREF
  volatile signed __int64 *v194; // [rsp+1B700h] [rbp+1B680h]
  _QWORD v195[3]; // [rsp+1B710h] [rbp+1B690h] BYREF
  _QWORD v196[2]; // [rsp+1B728h] [rbp+1B6A8h] BYREF
  volatile signed __int64 *v197[2]; // [rsp+1B738h] [rbp+1B6B8h] BYREF
  _QWORD v198[4]; // [rsp+1B748h] [rbp+1B6C8h] BYREF
  _QWORD v199[2]; // [rsp+1B768h] [rbp+1B6E8h] BYREF
  __int64 v200; // [rsp+1B778h] [rbp+1B6F8h] BYREF
  __int64 v201; // [rsp+1B780h] [rbp+1B700h]
  __int64 v202; // [rsp+1B788h] [rbp+1B708h]
  __int64 v203; // [rsp+1B790h] [rbp+1B710h]
  char *v204; // [rsp+1B798h] [rbp+1B718h]
  volatile signed __int64 *v205; // [rsp+1B7A0h] [rbp+1B720h] BYREF
  __m128i v206; // [rsp+1B7A8h] [rbp+1B728h]
  __m128i v207; // [rsp+1B7B8h] [rbp+1B738h] BYREF
  volatile signed __int64 *v208; // [rsp+1B7C8h] [rbp+1B748h]
  _BOOL8 v209; // [rsp+1B7D0h] [rbp+1B750h]
  __int64 v210; // [rsp+1B7D8h] [rbp+1B758h]
  int v211; // [rsp+1B7E4h] [rbp+1B764h]
  __int64 v212; // [rsp+1B7E8h] [rbp+1B768h] BYREF
  void *v213; // [rsp+1B7F0h] [rbp+1B770h]
  unsigned __int64 v214; // [rsp+1B7F8h] [rbp+1B778h]
  volatile signed __int64 *v215; // [rsp+1B800h] [rbp+1B780h]
  LPVOID v216; // [rsp+1B808h] [rbp+1B788h]
  unsigned __int64 v217; // [rsp+1B810h] [rbp+1B790h]
  size_t v218; // [rsp+1B818h] [rbp+1B798h]
  LPVOID v219; // [rsp+1B820h] [rbp+1B7A0h]
  __int64 v220; // [rsp+1B828h] [rbp+1B7A8h]
  char v221; // [rsp+1B837h] [rbp+1B7B7h] BYREF
  volatile signed __int64 *v222; // [rsp+1B838h] [rbp+1B7B8h]
  size_t Size; // [rsp+1B840h] [rbp+1B7C0h]
  void *v224; // [rsp+1B848h] [rbp+1B7C8h]
  __int64 v225; // [rsp+1B850h] [rbp+1B7D0h]
  volatile signed __int64 *v226; // [rsp+1B858h] [rbp+1B7D8h]
  char v227; // [rsp+1B860h] [rbp+1B7E0h]
  char v228; // [rsp+1B861h] [rbp+1B7E1h]
  char v229; // [rsp+1B862h] [rbp+1B7E2h]
  char v230; // [rsp+1B863h] [rbp+1B7E3h]
  char v231; // [rsp+1B864h] [rbp+1B7E4h]
  char v232; // [rsp+1B865h] [rbp+1B7E5h]
  char v233; // [rsp+1B866h] [rbp+1B7E6h]
  char v234; // [rsp+1B867h] [rbp+1B7E7h]
  unsigned __int64 v235; // [rsp+1B868h] [rbp+1B7E8h]

  v235 = 0xFFFFFFFFFFFFFFFEuLL;
  v200 = a3;
  v196[0] = a4;
  v196[1] = a5;
  if ( *(_QWORD *)(a2 + 0xF7F8) == 0 )
    goto LABEL_16;
  v11 = sub_1401CE7A0(a2 + 0xF800, &v200);
  v14 = *(_QWORD *)(a2 + 0xF7E0);
  v15 = *(_QWORD *)(a2 + 0xF7E8);
  v16 = _mm_cvtsi32_si128(v11 >> 0x39);
  v17 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v16, v16), 0), 0x44);
  for ( i = 0; ; i += 0x10 )
  {
    v19 = v15 & v11;
    v20 = _mm_loadu_si128((const __m128i *)(v14 + v19));
    _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v20, v17));
    if ( _R8D != 0 )
      break;
LABEL_6:
    if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v20, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
      goto LABEL_16;
    v11 = i + v19 + 0x10;
  }
  while ( 1 )
  {
    __asm { tzcnt   r9d, r8d }
    v22 = 0xFFFFFFFFFFFFFCA0uLL * (v15 & (v19 + _R9));
    if ( a3 == *(_QWORD *)(v14 + v22 - 0x360) )
      break;
    _R9 = (unsigned int)(_R8D - 1);
    LOWORD(_R9) = _R8D & (_R8D - 1);
    _R8D = _R9;
    if ( (_WORD)_R9 == 0 )
      goto LABEL_6;
  }
  v23 = v22 + v14;
  if ( *(_BYTE *)(v23 - 7) != 0 )
  {
LABEL_16:
    a1->m128i_i64[0] = 0xFFFFFFFFFFFFFFFFuLL;
    return a1;
  }
  v24 = *(_QWORD *)(v23 - 0x320);
  v25 = *(_QWORD *)(v23 - 0x308);
  v26 = 0x270LL * *(_QWORD *)(v23 - 0x318);
  while ( v26 != 0 )
  {
    v26 -= 0x270;
    v27 = *(_QWORD *)(v24 + 0x60) == 0xFFFFFFFFFFFFFFFFuLL;
    v24 += 0x270;
    if ( v27 )
      goto LABEL_16;
  }
  v28 = 0x270LL * *(_QWORD *)(v23 - 0x300);
  while ( v28 != 0 )
  {
    v28 -= 0x270;
    v27 = *(_QWORD *)(v25 + 0x60) == 0xFFFFFFFFFFFFFFFFuLL;
    v25 += 0x270;
    if ( v27 )
      goto LABEL_16;
  }
  v30 = *(_QWORD *)(a2 + 0xF7C8);
  v219 = a4;
  v201 = a2 + 0xF7B0;
  if ( v30 != 0 )
  {
    v31 = *(const __m128i **)(a2 + 0xF7B0);
    _R9D = ~_mm_movemask_epi8(_mm_load_si128(v31));
    v33 = v31 + 1;
    while ( 2 )
    {
      if ( (_WORD)_R9D == 0 )
      {
        do
        {
          si128 = _mm_load_si128(v33);
          v31 += 0xFFFFFF50;
          ++v33;
          _R9D = _mm_movemask_epi8(si128) ^ 0xFFFF;
        }
        while ( _R9D == 0 );
      }
      __asm { tzcnt   r11d, r9d }
      _R9D &= _R9D - 1;
      v35 = &v31[0xFFFFFFF5 * _R11];
      --v30;
      v36 = v35[0xFFFFFFFFFFFFFFFDuLL].m128i_i64[0];
      v37 = v35[0xFFFFFFFFFFFFFFFDuLL].m128i_i64[1];
      v38 = v37 & 0xFFFFFFFFFFFFFF8LL;
      v39 = 0;
      while ( v38 != v39 )
      {
        if ( *(_QWORD *)(v36 + 8 * v39) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 8) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 0x10) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 0x18) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 0x20) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 0x28) != a3
          && *(_QWORD *)(v36 + 8 * v39 + 0x30) != a3 )
        {
          v27 = *(_QWORD *)(v36 + 8 * v39 + 0x38) == a3;
          v39 += 8;
          if ( !v27 )
            continue;
        }
        goto LABEL_50;
      }
      _R11 = (8 * (_BYTE)v37) & 0x38;
      if ( (_DWORD)_R11 != 0
        && (*(_QWORD *)(v36 + 8 * v38) == a3
         || (_DWORD)_R11 != 8
         && (*(_QWORD *)(v36 + 8 * v38 + 8) == a3
          || (_DWORD)_R11 != 0x10
          && (*(_QWORD *)(v36 + 8 * v38 + 0x10) == a3
           || (_DWORD)_R11 != 0x18
           && (*(_QWORD *)(v36 + 8 * v38 + 0x18) == a3
            || (_DWORD)_R11 != 0x20
            && (*(_QWORD *)(v36 + 8 * v38 + 0x20) == a3
             || (_DWORD)_R11 != 0x28 && (*(_QWORD *)(v36 + 8 * v38 + 0x28) == a3 || (_DWORD)_R11 != 0x30 && (*(_QWORD *)(v36 + 8 * v38 + 0x30) == a3 || (_DWORD)_R11 != 0x38))))))) )
      {
LABEL_50:
        v40 = v35[0xFFFFFFFFFFFFFFFFuLL].m128i_u32[0];
        goto LABEL_51;
      }
      if ( v30 != 0 )
        continue;
      break;
    }
  }
  v40 = 0;
LABEL_51:
  v41 = *(_QWORD *)(v23 - 0x2F0);
  v42 = *(_QWORD *)(v23 - 0x2E8);
  v43 = sub_143054D30(a2, v41, v42, v40);
  sub_140347E20(Src, v43);
  v231 = 1;
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  v44 = sub_1430529B0(a2, v41, v42, v40);
  v231 = 1;
  sub_1424A5BA0(v171, v44);
  if ( __eh34_unwind(0) )
  {
unwind_state_0:
    if ( v231 != 0 )
      sub_14029BA30(Src);
    __eh34_propagate_exception_into_caller(0, 0xFFFFFFFF);
  }
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  if ( *(_BYTE *)(a2 + 0x750) == 3 )
  {
    v42 = 0;
LABEL_57:
    v47 = false;
    goto LABEL_58;
  }
  v45 = *(_QWORD *)(a2 + 0xFBA8);
  v46 = *(_QWORD *)(v23 - 0x28);
  if ( *(_QWORD *)(v23 - 0x20) != v45 )
  {
    LOBYTE(v42) = *(_QWORD *)(v23 - 0x20) == v45 || v46 == v45;
    goto LABEL_57;
  }
  v47 = v46 != v45;
  LOBYTE(v42) = 1;
LABEL_58:
  LOBYTE(v226) = *(_BYTE *)(a2 + 0x74B);
  v225 = *(_QWORD *)(v23 - 0x18);
  memcpy(&v175[0x10], Src, 0x1578u);
  *(_QWORD *)v175 = 1;
  *(_QWORD *)&v175[8] = 1;
  v49 = (volatile signed __int64 *)sub_143BABBF0(v48, 0, 0x1588);
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __wind
  {
    if ( v49 == nullptr )
      sub_144492B95(8, 0x1588);
    v50 = v49;
    memcpy((void *)v49, v175, 0x1588u);
    v197[0] = v50;
    v233 = 1;
  }
  __unwind
  {
    sub_14029BA30(&v175[0x10]);
  }
  __eh34_enter_wind_state(1, 2);
  sub_1402B1930(v173);
  v52 = *(volatile signed __int64 **)(a2 + 0xBAA8);
  if ( (__int64)v52 < 0 )
  {
    v53 = 0;
    goto LABEL_241;
  }
  if ( __eh34_unwind(2) )
  {
LABEL_175:
    if ( v233 != 0 && _InterlockedDecrement64(v197[0]) == 0 )
      sub_1418B1EC0(v197);
    __eh34_continue_unwinding(2, 1);
  }
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
  {
unwind_state_1:
    sub_14234DED0(v171);
    v231 = 0;
    __eh34_continue_unwinding(1, 0);
  }
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  v54 = _mm_loadu_si128((const __m128i *)(a2 + 0xBAA8));
  v202 = v42;
  v209 = v47;
  v215 = v50;
  v222 = v52;
  if ( v52 != nullptr )
  {
    v55 = *(const void **)(a2 + 0xBAA0);
    v56 = (size_t)v52;
    v57 = (void *)sub_143BABBF0(v51, 0, v52);
    if ( v57 == nullptr )
    {
      v53 = 1;
      v52 = (volatile signed __int64 *)v56;
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 2);
LABEL_241:
      __eh34_enter_wind_state(2, 8);
      sub_144492BAF(v53, v52);
    }
    v220 = (__int64)v57;
    memcpy(v57, v55, v56);
  }
  else
  {
    v220 = 1;
  }
  v58 = *(_QWORD *)(a2 + 0xBAC8);
  if ( v58 < 0 )
  {
    v59 = 0;
    goto LABEL_333;
  }
  v60 = *(_OWORD *)(a2 + 0xBAC8);
  if ( v58 != 0 )
  {
    v61 = *(const void **)(a2 + 0xBAC0);
    v62 = (void *)sub_143BABBF0(v51, 0, *(_QWORD *)(a2 + 0xBAC8));
    if ( v62 != nullptr )
    {
LABEL_71:
      v63 = (__int64)v62;
      memcpy(v62, v61, v58);
      v64 = v63;
      goto LABEL_73;
    }
    v59 = 1;
LABEL_333:
    __eh34_enter_wind_state(0xFFFFFFFF, 0);
    __eh34_enter_wind_state(0, 1);
    __eh34_enter_wind_state(1, 2);
    __eh34_enter_wind_state(2, 8);
    __wind
    {
      sub_144492BAF(v59, v58);
    }
    __unwind
    {
      sub_140012920(v222, v220);
    }
    if ( __eh34_unwind(8) )
    {
      v233 = 1;
      sub_1402CE5A0(v173);
      v233 = 1;
      __eh34_continue_unwinding(8, 2);
    }
    __eh34_exit_wind_state(8, 2);
    if ( __eh34_unwind(2) )
      goto LABEL_175;
    __eh34_exit_wind_state(2, 1);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    goto LABEL_71;
  }
  v64 = 1;
LABEL_73:
  *(_QWORD *)&v175[0x20] = v173[1].m128i_i64[0];
  *(__m128i *)&v175[0x10] = _mm_loadu_si128(v173);
  *(_QWORD *)v175 = 1;
  *(_QWORD *)&v175[8] = 1;
  *(_QWORD *)&v175[0x28] = v222;
  *(_QWORD *)&v175[0x30] = v220;
  *(__m128i *)&v175[0x38] = v54;
  *(_QWORD *)&v175[0x48] = v58;
  *(_QWORD *)&v175[0x50] = v64;
  *(_OWORD *)&v175[0x58] = v60;
  v65 = sub_143BABBF0(v64, 0, 0x68);
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  __wind
  {
    if ( v65 == 0 )
      sub_144492B95(8, 0x68);
    v66 = v65;
    *(_QWORD *)(v65 + 0x60) = *(_QWORD *)&v175[0x60];
    *(_OWORD *)(v65 + 0x50) = *(_OWORD *)&v175[0x50];
    *(_OWORD *)(v65 + 0x40) = *(_OWORD *)&v175[0x40];
    v67 = _mm_loadu_si128((const __m128i *)v175);
    v68 = _mm_loadu_si128((const __m128i *)&v175[0x10]);
    v69 = _mm_loadu_si128((const __m128i *)&v175[0x20]);
    *(__m128i *)(v65 + 0x30) = _mm_loadu_si128((const __m128i *)&v175[0x30]);
    *(__m128i *)(v65 + 0x20) = v69;
    *(__m128i *)(v65 + 0x10) = v68;
    *(__m128i *)v65 = v67;
    v178[0] = (volatile signed __int64 *)v65;
    v230 = 1;
  }
  __unwind
  {
    v233 = 1;
    sub_1402D2550(&v175[0x10]);
    v233 = 1;
  }
  __eh34_enter_wind_state(2, 3);
  sub_1426395C0(v173);
  if ( __eh34_unwind(3) )
  {
unwind_state_3:
    if ( v230 != 0 )
    {
      if ( _InterlockedDecrement64(v178[0]) == 0 )
        sub_1418B1E20(v178);
      v233 = 1;
    }
    else
    {
      v233 = 0;
    }
    __eh34_continue_unwinding(3, 2);
  }
  __eh34_exit_wind_state(3, 2);
  if ( __eh34_unwind(2) )
    goto LABEL_175;
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  *(_QWORD *)v175 = 1;
  *(_QWORD *)&v175[8] = 1;
  memcpy(&v175[0x10], v173, 0x3040u);
  v71 = (volatile signed __int64 *)sub_143BABBF0(v70, 0, 0x3050);
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  __eh34_enter_wind_state(2, 3);
  __wind
  {
    if ( v71 == nullptr )
      sub_144492B95(8, 0x3050);
    v72 = v71;
    memcpy((void *)v71, v175, 0x3050u);
    v222 = v72;
    v177[0].m128i_i64[0] = (__int64)v72;
    v229 = 1;
  }
  __unwind
  {
    v230 = 1;
    sub_1402D5840(&v175[0x10]);
    v230 = 1;
  }
  __eh34_enter_wind_state(3, 4);
  sub_1424A5BA0(v173, v171);
  if ( __eh34_unwind(4) )
  {
unwind_state_4:
    if ( v229 != 0 )
    {
      if ( _InterlockedDecrement64(v222) == 0 )
        sub_1418B2530(v177);
      v230 = 1;
    }
    else
    {
      v230 = 0;
    }
    __eh34_continue_unwinding(4, 3);
  }
  __eh34_exit_wind_state(4, 3);
  if ( __eh34_unwind(3) )
    goto unwind_state_3;
  __eh34_exit_wind_state(3, 2);
  if ( __eh34_unwind(2) )
    goto LABEL_175;
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  *(_QWORD *)v175 = 1;
  *(_QWORD *)&v175[8] = 1;
  memcpy(&v175[0x10], v173, 0x7A98u);
  v74 = (void *)sub_143BABBF0(v73, 0, 0x7AA8);
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  __eh34_enter_wind_state(2, 3);
  __eh34_enter_wind_state(3, 4);
  __wind
  {
    if ( v74 == nullptr )
      sub_144492B95(8, 0x7AA8);
    v75 = (__int64)v74;
    memcpy(v74, v175, 0x7AA8u);
    v229 = 0;
  }
  __unwind
  {
    v229 = 1;
    sub_14234DED0(&v175[0x10]);
    v229 = 1;
  }
  sub_141FF3220((unsigned int)v174, (unsigned __int8)v226, v225, 0, (__int64)v215, v66, (__int64)v222, v75);
  v234 = 1;
  if ( __eh34_unwind(4) )
    goto unwind_state_4;
  __eh34_exit_wind_state(4, 3);
  if ( __eh34_unwind(3) )
    goto unwind_state_3;
  __eh34_exit_wind_state(3, 2);
  if ( __eh34_unwind(2) )
    goto LABEL_175;
  __eh34_exit_wind_state(2, 1);
  __eh34_enter_wind_state(1, 0xA);
  sub_141397130(v175);
  v234 = 1;
  sub_141FF5FB0(v174, v175);
  v197[1] = (volatile signed __int64 *)2;
  v198[0] = v23 - 0x328;
  v198[1] = 0;
  v198[2] = v23 - 0x310;
  v198[3] = 1;
  v225 = 0;
  v149 = 0;
  while ( 1 )
  {
    v215 = (volatile signed __int64 *)(v149 + 1);
    v197[0] = (volatile signed __int64 *)(v149 + 1);
    v76 = 2 * v149;
    v77 = v198[v76];
    v222 = (volatile signed __int64 *)v198[v76 + 1];
    v234 = 1;
    sub_1422BC610(&v212, v77);
    if ( __eh34_unwind(0xA) )
    {
unwind_state_10:
      if ( v234 != 0 )
        sub_1424EA030(v174);
      __eh34_continue_unwinding(0xA, 1);
    }
    __eh34_exit_wind_state(0xA, 1);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    v78 = (char *)v213;
    v79 = v214;
    *(_QWORD *)v175 = &v221;
    if ( v214 >= 2 )
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
      if ( v214 >= 0x15 )
      {
        __eh34_enter_wind_state(0xA, 0xE);
        sub_1435DEC30(v213, v214, v175);
        goto LABEL_84;
      }
      sub_140AC2B20(v213);
    }
    else
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
    }
    __eh34_enter_wind_state(0xA, 0xE);
LABEL_84:
    v220 = (__int64)&v78[0x270 * v79];
    if ( v78 != (char *)v220 )
      break;
    if ( __eh34_unwind(0xE) )
      goto unwind_state_14;
LABEL_253:
    __eh34_exit_wind_state(0xE, 0xA);
    __wind
    {
      sub_140962F30(&v212);
      sub_1400128F0(&v212);
    }
    __unwind
    {
      sub_1400128F0(&v212);
      v234 = 1;
    }
    v149 = (__int64)v215;
    v150 = v209;
    if ( v215 == (volatile signed __int64 *)2 )
    {
      *(_QWORD *)&v175[0x10] = *(_QWORD *)(v23 - 0x2A0);
      *(__m128i *)v175 = _mm_loadu_si128((const __m128i *)(v23 - 0x2B0));
      v154 = *(void (__fastcall **)(_QWORD, _QWORD, _BYTE *))(v174[0x369] + 0x198LL);
      v234 = 1;
      v154(v174[0x368], 0, v175);
      *(_QWORD *)&v175[0x10] = *(_QWORD *)(v23 - 0x288);
      *(__m128i *)v175 = _mm_loadu_si128((const __m128i *)(v23 - 0x298));
      v155 = *(void (__fastcall **)(_QWORD, __int64, _BYTE *))(v174[0x369] + 0x198LL);
      v234 = 1;
      v155(v174[0x368], 1, v175);
      v234 = 1;
      v156 = sub_1422E22F0(v201, v196);
      __eh34_enter_wind_state(0xA, 0xE);
      __eh34_enter_wind_state(0xE, 0xF);
      if ( v156 != 0 )
      {
        switch ( *(_BYTE *)(v156 + 0x9E) )
        {
          case 0:
            v157 = 3;
            break;
          case 1:
            v157 = 5;
            break;
          case 2:
            v157 = 7;
            break;
          case 3:
            v157 = 8 * (v219 == nullptr);
            break;
        }
        LOBYTE(v174[0x3C0]) = v157;
      }
      v175[0x30] = 4;
      *(_QWORD *)v175 = v219 == (LPVOID)1;
      *(_QWORD *)&v175[8] = a5;
      *(_QWORD *)&v175[0x10] = 1;
      *(_QWORD *)&v175[0x18] = a3;
      *(_OWORD *)&v175[0x20] = __PAIR128__(a7, a6);
      v159 = *(void (__fastcall **)(_QWORD, _BYTE *))(v174[0x369] + 0x38LL);
      v234 = 1;
      if ( __eh34_unwind(0xF) )
        goto unwind_state_15;
      __eh34_exit_wind_state(0xF, 0xE);
      if ( __eh34_unwind(0xE) )
        goto unwind_state_14;
      __eh34_exit_wind_state(0xE, 0xA);
      v159(v174[0x368], v175);
      if ( __eh34_unwind(0xA) )
        goto unwind_state_10;
      __eh34_exit_wind_state(0xA, 1);
      if ( __eh34_unwind(1) )
        goto unwind_state_1;
      __eh34_exit_wind_state(1, 0);
      if ( __eh34_unwind(0) )
        goto unwind_state_0;
      __eh34_exit_wind_state(0, 0xFFFFFFFF);
      memcpy(v173, v174, 0x1E10u);
      v160 = _mm_loadu_si128((const __m128i *)(v23 - 0x28));
      v161 = *(_OWORD *)(v23 - 0x70);
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
      __wind
      {
        sub_142FDF9F0(v175);
        *(_OWORD *)&v175[0x20] = v161;
        v162 = _mm_loadu_si128((const __m128i *)&v175[0x10]);
        *(_OWORD *)v178 = *(_OWORD *)v175;
        *(__m128i *)&v178[2] = v162;
        *(__m128i *)&v178[4] = _mm_loadu_si128((const __m128i *)&v175[0x20]);
        v163 = *(__m128i *)(v23 - 0x40);
        __wind
        {
          sub_142FDF9F0(v175);
        }
        __unwind
        {
          sub_1401AC960(v178);
        }
      }
      __unwind
      {
        sub_1424EA030(v173);
        v234 = 0;
      }
      if ( __eh34_unwind(0xA) )
        goto unwind_state_10;
      __eh34_exit_wind_state(0xA, 1);
      if ( __eh34_unwind(1) )
        goto unwind_state_1;
      __eh34_exit_wind_state(1, 0);
      if ( __eh34_unwind(0) )
        goto unwind_state_0;
      __eh34_exit_wind_state(0, 0xFFFFFFFF);
      v164 = v202;
      qmemcpy(&v177[3], v175, 0x20);
      v177[5] = v163;
      qmemcpy(v177, v178, 0x30);
      memcpy(v175, v173, 0x1E10u);
      v165 = _mm_load_si128(&v177[1]);
      v166 = _mm_load_si128(&v177[2]);
      v167 = _mm_load_si128(&v177[3]);
      *(_OWORD *)&v175[0x1E10] = *(_OWORD *)v178;
      *(__m128i *)&v175[0x1E20] = v165;
      *(__m128i *)&v175[0x1E30] = v166;
      *(__m128i *)&v175[0x1E40] = v167;
      *(__m128i *)&v175[0x1E50] = v177[4];
      *(__m128i *)&v175[0x1E60] = _mm_load_si128(&v177[5]);
      memcpy(a1, v175, 0x1E70u);
      a1[0x1E7] = v160;
      a1[0x1E8].m128i_i64[0] = v150;
      a1[0x1E8].m128i_i8[8] = v164;
      v231 = 0;
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      sub_14234DED0(v171);
      goto LABEL_244;
    }
  }
  while ( 1 )
  {
    if ( *(_QWORD *)(a2 + 0xF888) == 0 )
    {
LABEL_143:
      a1->m128i_i64[0] = 0xFFFFFFFFFFFFFFFFuLL;
      goto LABEL_144;
    }
    v80 = sub_1401CE7A0(a2 + 0xF890, v78 + 0x238);
    v82 = *(_QWORD *)(a2 + 0xF870);
    v83 = *(_QWORD *)(a2 + 0xF878);
    v84 = _mm_cvtsi32_si128(v80 >> 0x39);
    v85 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v84, v84), 0), 0x44);
    for ( j = 0; ; j += 0x10 )
    {
      v87 = v83 & v80;
      v88 = _mm_loadu_si128((const __m128i *)(v82 + v87));
      _R9D = _mm_movemask_epi8(_mm_cmpeq_epi8(v88, v85));
      if ( _R9D != 0 )
        break;
LABEL_90:
      if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v88, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
        goto LABEL_143;
      v80 = j + v87 + 0x10;
    }
    while ( 1 )
    {
      __asm { tzcnt   r11d, r9d }
      v90 = 0xFFFFFFFFFFFFF808uLL * (v83 & (v87 + _R11));
      if ( *((_QWORD *)v78 + 0x47) == *(_QWORD *)(v82 + v90 - 0x7F8) )
        break;
      _R11 = (unsigned int)(_R9D - 1);
      LOWORD(_R11) = _R9D & (_R9D - 1);
      _R9D = _R11;
      if ( (_WORD)_R11 == 0 )
        goto LABEL_90;
    }
    v91 = v90 + v82;
    v92 = *(_QWORD *)(v91 - 0x7B0);
    if ( v92 != 0 )
    {
      v93 = *(const void **)(v91 - 0x7B8);
      v94 = (void *)sub_143BABBF0(v91, 0, *(_QWORD *)(v91 - 0x7B0));
      if ( v94 == nullptr )
        sub_144492BAF(1, v92);
      v95 = v93;
      v96 = (__int64)v94;
      memcpy(v94, v95, v92);
      v97 = v96;
    }
    else
    {
      v97 = 1;
    }
    v195[0] = v92;
    v216 = (LPVOID)v97;
    v195[1] = v97;
    v218 = v92;
    v195[2] = v92;
    __eh34_enter_wind_state(0xE, 0xF);
    v98 = (volatile signed __int64 *)sub_141EA60A0(v171);
    if ( v98 == nullptr )
      goto LABEL_154;
    v100 = v99;
    v199[0] = v98;
    v199[1] = v99;
    if ( *((_QWORD *)v78 + 0xC) == 0xFFFFFFFFFFFFFFFFuLL )
      break;
    v226 = v98;
    v101 = *((_QWORD *)v78 + 0x47);
    v211 = *((_DWORD *)v78 + 0x9A);
    v102 = *((_OWORD *)v78 + 0xC);
    v103 = *((_OWORD *)v78 + 0xD);
    v104 = *((_OWORD *)v78 + 0xE);
    v105 = *((_OWORD *)v78 + 0xF);
    v106 = *((_OWORD *)v78 + 0x10);
    v107 = *((_OWORD *)v78 + 0x11);
    v108 = *((_OWORD *)v78 + 0x12);
    v109 = *((_OWORD *)v78 + 0x13);
    v224 = *((void **)v78 + 0x28);
    v232 = 1;
    __eh34_enter_wind_state(0xF, 0x11);
    sub_14017EC90(&v205);
    __eh34_enter_wind_state(0x11, 0x15);
    sub_14017EC90(&v207);
    if ( __eh34_unwind(0x15) )
    {
      sub_140016DC0(&v205);
      v232 = 1;
      __eh34_continue_unwinding(0x15, 0x11);
    }
    __eh34_exit_wind_state(0x15, 0x11);
    if ( __eh34_unwind(0x11) )
    {
unwind_state_17:
      if ( v232 != 0 && _InterlockedDecrement64(v226) == 0 )
        sub_140028B50(v199);
      __eh34_continue_unwinding(0x11, 0xF);
    }
    __eh34_exit_wind_state(0x11, 0xF);
    if ( __eh34_unwind(0xF) )
    {
unwind_state_15:
      sub_1400128F0(v195);
      __eh34_continue_unwinding(0xF, 0xE);
    }
    __eh34_exit_wind_state(0xF, 0xE);
    if ( __eh34_unwind(0xE) )
    {
unwind_state_14:
      sub_140370320(&v212);
      v234 = 1;
      __eh34_continue_unwinding(0xE, 0xA);
    }
    __eh34_exit_wind_state(0xE, 0xA);
    if ( __eh34_unwind(0xA) )
      goto unwind_state_10;
    __eh34_exit_wind_state(0xA, 1);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    v203 = v101;
    v204 = v78 + 0x270;
    v110 = *((_OWORD *)v78 + 0xB);
    v111 = *((char **)v78 + 0x13);
    v210 = v100;
    if ( v111 != nullptr )
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
      __eh34_enter_wind_state(0xA, 0xE);
      __eh34_enter_wind_state(0xE, 0xF);
      __eh34_enter_wind_state(0xF, 0x11);
      if ( (unsigned __int64)(v111 + 1) >> 0x3C != 0
        || (v112 = 0x10LL * (_QWORD)(v111 + 1),
            v113 = (size_t)(v111 + 0x11),
            v114 = (unsigned __int64)&v111[v112 + 0x11],
            v115 = 0x7FFFFFFFFFFFFFF0LL,
            LOBYTE(v115) = __CFADD__(v111 + 0x11, v112) || v114 > 0x7FFFFFFFFFFFFFF0LL,
            (_BYTE)v115 != 0) )
      {
        __eh34_enter_wind_state(0x11, 0x15);
        __eh34_enter_wind_state(0x15, 0x16);
        sub_144495A80(aHashTableCapac, 0x39, &stru_14496E908);
      }
      v217 = (unsigned __int64)v111;
      if ( v114 != 0 )
      {
        Size = (size_t)(v111 + 0x11);
        v116 = sub_143BABBF0(v115, 0, &v111[v112 + 0x11]);
        v113 = Size;
        if ( v116 == 0 )
        {
          __eh34_enter_wind_state(0x11, 0x15);
          __eh34_enter_wind_state(0x15, 0x16);
          sub_144492B95(0x10, v114);
        }
      }
      else
      {
        v116 = 0x10;
      }
      Size = v112 + v116;
      v117 = *((char **)v78 + 0x12);
      memcpy((void *)(v112 + v116), v117, v113);
      v118 = v217;
      memcpy((void *)(Size + 0x10 * ~v217), &v117[0x10 * ~v217], 0x10 * v217 + 0x10);
      v119 = (void *)Size;
      v111 = (char *)v118;
      v120 = _mm_loadu_si128((const __m128i *)v78 + 0xA);
      v100 = v210;
    }
    else
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
      __eh34_enter_wind_state(0xA, 0xE);
      __eh34_enter_wind_state(0xE, 0xF);
      __eh34_enter_wind_state(0xF, 0x11);
      v120 = 0;
      v119 = &unk_1448FED90;
    }
    v192 = v206;
    v194 = v208;
    v193 = v207;
    v178[0] = v205;
    v178[5] = v208;
    v121 = _mm_load_si128(&v192);
    *(__m128i *)&v178[3] = _mm_load_si128(&v193);
    *(__m128i *)&v178[1] = v121;
    v179 = v119;
    v180 = v111;
    v181 = v120;
    v182 = v110;
    v183 = v102;
    v184 = v103;
    v185 = v104;
    v186 = v105;
    v187 = v106;
    v188 = v107;
    v189 = v108;
    v190 = v109;
    v191 = v224;
    v122 = *((void **)v78 + 1);
    v123 = *((_QWORD *)v78 + 2);
    v205 = v226;
    v206.m128i_i64[0] = v100;
    v124 = *((_QWORD *)v78 + 5);
    v125 = 0x7FFFFFFFFFFFFFF8LL;
    LOBYTE(v125) = v124 >> 0x3D != 0 || 8 * v124 > 0x7FFFFFFFFFFFFFF8LL;
    if ( (_BYTE)v125 != 0 )
      goto LABEL_170;
    v126 = *((const void **)v78 + 4);
    v224 = v122;
    Size = v123;
    if ( 8 * v124 != 0 )
    {
      v217 = (unsigned __int64)v126;
      v127 = sub_143BABBF0(v125, 0, 8 * v124);
      if ( v127 == 0 )
      {
        v225 = 8;
LABEL_170:
        v227 = 1;
        __eh34_enter_wind_state(0x11, 0x12);
        sub_144492BAF(v225, 8 * v124);
      }
      v128 = v124;
      v122 = v224;
      v123 = Size;
      v126 = (const void *)v217;
    }
    else
    {
      v127 = 8;
      v128 = 0;
    }
    v207.m128i_i64[0] = v128;
    v207.m128i_i64[1] = v127;
    v208 = nullptr;
    if ( v124 != 0 )
    {
      memcpy((void *)v127, v126, 8 * v124);
      v123 = Size;
      v122 = v224;
      v208 = (volatile signed __int64 *)v124;
    }
    v227 = 0;
    __eh34_enter_wind_state(0x11, 0x12);
    sub_141B4BF10(v175, v203, v216, v218, v222, v211, v178, v122, v123, v226, v210, &v207);
    if ( __eh34_unwind(0x12) )
    {
      if ( v227 != 0 )
      {
        if ( _InterlockedDecrement64(v226) == 0 )
          sub_140028B50(&v205);
        sub_1402A0800(v178);
        v232 = 0;
      }
      else
      {
        v232 = 0;
      }
      __eh34_continue_unwinding(0x12, 0x11);
    }
    __eh34_exit_wind_state(0x12, 0x11);
    if ( __eh34_unwind(0x11) )
      goto unwind_state_17;
    __eh34_exit_wind_state(0x11, 0xF);
    if ( __eh34_unwind(0xF) )
      goto unwind_state_15;
    __eh34_exit_wind_state(0xF, 0xE);
    if ( __eh34_unwind(0xE) )
      goto unwind_state_14;
    __eh34_exit_wind_state(0xE, 0xA);
    if ( __eh34_unwind(0xA) )
      goto unwind_state_10;
    __eh34_exit_wind_state(0xA, 1);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    v130 = *((_QWORD *)v78 + 8);
    if ( v130 < 0 )
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 0xA);
      __eh34_enter_wind_state(0xA, 0xE);
      __eh34_enter_wind_state(0xE, 0xF);
      __eh34_enter_wind_state(0xF, 0x11);
LABEL_210:
      __eh34_enter_wind_state(0x11, 0x13);
      sub_144492BAF(v225, v130);
    }
    __eh34_enter_wind_state(0xFFFFFFFF, 0);
    __eh34_enter_wind_state(0, 1);
    __eh34_enter_wind_state(1, 0xA);
    __eh34_enter_wind_state(0xA, 0xE);
    __eh34_enter_wind_state(0xE, 0xF);
    __eh34_enter_wind_state(0xF, 0x11);
    if ( v130 != 0 )
    {
      v224 = *((void **)v78 + 7);
      v131 = (void *)sub_143BABBF0(v129, 0, v130);
      if ( v131 == nullptr )
      {
        v225 = 1;
        goto LABEL_210;
      }
      v132 = (__int64)v131;
      memcpy(v131, v224, v130);
    }
    else
    {
      v132 = 1;
    }
    if ( *(_QWORD *)&v175[0x2C8] != 0 )
    {
      v224 = (void *)v132;
      v133 = *(void **)&v175[0x2D0];
      ProcessHeap = GetProcessHeap();
      v135 = v133;
      v132 = (__int64)v224;
      HeapFree(ProcessHeap, 0, v135);
    }
    *(_QWORD *)&v175[0x2C8] = v130;
    *(_QWORD *)&v175[0x2D0] = v132;
    *(_QWORD *)&v175[0x2D8] = v130;
    memcpy(v173, v175, 0x918u);
    v137 = *((_QWORD *)v78 + 0xB);
    if ( v137 > 0x555555555555555LL )
      goto LABEL_205;
    v138 = *((const void **)v78 + 0xA);
    if ( 0x18 * v137 != 0 )
    {
      v139 = *((const void **)v78 + 0xA);
      v140 = sub_143BABBF0(v136, 0, 0x18 * v137);
      if ( v140 == 0 )
      {
        __eh34_enter_wind_state(0x11, 0x13);
        v225 = 8;
        if ( __eh34_unwind(0x13) )
        {
          sub_140EDCC60(v175);
          v232 = 0;
          __eh34_continue_unwinding(0x13, 0x11);
        }
        __eh34_exit_wind_state(0x13, 0x11);
LABEL_205:
        __wind
        {
          sub_144492BAF(v225, 0x18 * v137);
        }
        __unwind
        {
          sub_140EDCC60(v173);
          v232 = 0;
        }
      }
      v226 = (volatile signed __int64 *)v137;
      v138 = v139;
      v141 = v140;
      goto LABEL_127;
    }
    v141 = 8;
    v226 = nullptr;
LABEL_127:
    if ( v137 != 0 )
      memcpy((void *)v141, v138, 0x18 * v137);
    if ( v173[0x2E].m128i_i64[0] != 0 )
    {
      v142 = (void *)v173[0x2E].m128i_i64[1];
      v143 = GetProcessHeap();
      HeapFree(v143, 0, v142);
    }
    v173[0x2E].m128i_i64[0] = (__int64)v226;
    v173[0x2E].m128i_i64[1] = v141;
    v173[0x2F].m128i_i64[0] = v137;
    memcpy(v177, &v173[0].m128i_u64[1], sizeof(v177));
    if ( __eh34_unwind(0x11) )
      goto unwind_state_17;
    __eh34_exit_wind_state(0x11, 0xF);
    if ( v173[0].m128i_i64[0] == 0xFFFFFFFFFFFFFFFFuLL )
      goto LABEL_154;
    memcpy(&v176[1], v177, 0x910u);
    __eh34_enter_wind_state(0xF, 0x10);
    v176[0] = v173[0].m128i_i64[0];
    if ( dword_145DFC628 != 0 )
    {
      v228 = 1;
      sub_1444957C0("AI 구현이 등록되지 않았습니다 — 바이너리 초기화에서 game_ai::install()을 호출하세요", 0x70, &stru_144842A40, LODWORD(v176[0x122]));
    }
    v228 = 1;
    v144 = qword_145DFC620(&v174[0x37C], 0xD, v176[0x110], LODWORD(v176[0x122]));
    if ( __eh34_unwind(0x10) )
    {
unwind_state_16:
      if ( v228 != 0 )
        sub_141F9EE70(v176);
      __eh34_continue_unwinding(0x10, 0xF);
    }
    __eh34_exit_wind_state(0x10, 0xF);
    if ( __eh34_unwind(0xF) )
      goto unwind_state_15;
    __eh34_exit_wind_state(0xF, 0xE);
    if ( __eh34_unwind(0xE) )
      goto unwind_state_14;
    __eh34_exit_wind_state(0xE, 0xA);
    if ( __eh34_unwind(0xA) )
      goto unwind_state_10;
    __eh34_exit_wind_state(0xA, 1);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    v146 = v144;
    v147 = v145;
    memcpy(v175, v176, 0x918u);
    v228 = 0;
    __eh34_enter_wind_state(0xFFFFFFFF, 0);
    __eh34_enter_wind_state(0, 1);
    __eh34_enter_wind_state(1, 0xA);
    __eh34_enter_wind_state(0xA, 0xE);
    __eh34_enter_wind_state(0xE, 0xF);
    __eh34_enter_wind_state(0xF, 0x10);
    sub_141FF64B0(v174, v175, v146, v147);
    if ( v218 != 0 )
    {
      v148 = GetProcessHeap();
      HeapFree(v148, 0, v216);
    }
    v78 = v204;
    if ( v204 == (char *)v220 )
    {
      if ( __eh34_unwind(0x10) )
        goto unwind_state_16;
      __eh34_exit_wind_state(0x10, 0xF);
      if ( __eh34_unwind(0xF) )
        goto unwind_state_15;
      __eh34_exit_wind_state(0xF, 0xE);
      goto LABEL_253;
    }
    if ( __eh34_unwind(0x10) )
      goto unwind_state_16;
    __eh34_exit_wind_state(0x10, 0xF);
    if ( __eh34_unwind(0xF) )
      goto unwind_state_15;
    __eh34_exit_wind_state(0xF, 0xE);
  }
  if ( _InterlockedDecrement64(v98) == 0 )
    sub_140028B50(v199);
LABEL_154:
  a1->m128i_i64[0] = 0xFFFFFFFFFFFFFFFFuLL;
  if ( v218 != 0 )
  {
    v158 = GetProcessHeap();
    HeapFree(v158, 0, v216);
  }
  if ( __eh34_unwind(0xF) )
    goto unwind_state_15;
  __eh34_exit_wind_state(0xF, 0xE);
LABEL_144:
  v151 = (char *)v213;
  v225 = v214;
  v226 = nullptr;
  v219 = v213;
  if ( __eh34_unwind(0xE) )
    goto unwind_state_14;
  __eh34_exit_wind_state(0xE, 0xA);
  __wind
  {
    __wind
    {
      while ( (volatile signed __int64 *)v225 != v226 )
      {
        v226 = (volatile signed __int64 *)((char *)v226 + 1);
        v152 = v151 + 0x270;
        sub_14029C310(v151);
        v151 = v152;
      }
      if ( v212 != 0 )
      {
        v153 = GetProcessHeap();
        HeapFree(v153, 0, v219);
      }
    }
    __unwind
    {
      v168 = (volatile signed __int64 *)v225;
      v169 = v226;
      v170 = (char *)v219;
      if ( (volatile signed __int64 *)v225 != v226 )
      {
        do
        {
          sub_14029C310(&v170[0x270 * (_QWORD)v169]);
          v169 = (volatile signed __int64 *)((char *)v169 + 1);
        }
        while ( v169 != v168 );
      }
    }
  }
  __unwind
  {
    sub_1400128F0(&v212);
    v234 = 1;
  }
  if ( __eh34_unwind(0xA) )
    goto unwind_state_10;
  __eh34_exit_wind_state(0xA, 1);
  sub_1424EA030(v174);
  v231 = 0;
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  sub_14234DED0(v171);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
LABEL_244:
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  return a1;
}
