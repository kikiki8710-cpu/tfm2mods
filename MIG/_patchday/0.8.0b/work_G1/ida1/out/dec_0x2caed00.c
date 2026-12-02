// rva 0x2caed00  func 0x2caed00..0x2caff3d
int __fastcall sub_142CAED00(__m128i *a1, __int64 *a2, __int64 a3, _QWORD *a4)
{
  _QWORD *v8; // rbx
  __int64 v9; // rax
  _QWORD *v10; // r14
  _QWORD *v11; // rcx
  HANDLE ProcessHeap; // rax
  _QWORD *v13; // rbx
  _QWORD *v14; // r12
  HANDLE v15; // rax
  void *v16; // rbx
  HANDLE v17; // rax
  __int64 *v18; // r12
  __int64 v19; // r15
  __int64 v20; // r14
  __int64 v21; // r13
  __int64 v22; // rdx
  void *v23; // rdi
  __int64 v24; // rcx
  unsigned __int64 v26; // rax
  __int64 v27; // rdx
  __m128i v28; // xmm0
  __m128i v29; // xmm0
  __int64 v30; // rbx
  __int64 i; // r8
  unsigned __int64 v32; // rax
  __m128i v33; // xmm2
  __int64 v35; // r10
  int v36; // r10d
  __int64 v37; // rax
  __int64 v38; // r14
  __int64 v39; // r15
  __int64 v40; // rax
  _QWORD *v41; // rdx
  _QWORD *v42; // rsi
  char *v43; // r14
  int v44; // esi
  int v45; // ebx
  _BYTE *v46; // r9
  unsigned __int64 v47; // rax
  char *v48; // r12
  unsigned __int64 v49; // rdi
  __int64 v50; // rcx
  HANDLE v51; // rax
  __int64 *v52; // r12
  void **v53; // rdi
  void *v54; // rsi
  HANDLE v55; // rax
  HANDLE v56; // rax
  unsigned __int64 v57; // rdi
  HANDLE v58; // rax
  __int64 v59; // rax
  __int64 v60; // rcx
  __int64 v61; // rbx
  void *v62; // r12
  _DWORD *v63; // rax
  __int64 v64; // r9
  _DWORD *v65; // r11
  int v66; // edx
  __int64 v67; // rcx
  unsigned __int64 v68; // r8
  __int64 v69; // r9
  __m128i si128; // xmm0
  char *v71; // r14
  int v72; // esi
  int v73; // ebx
  _BYTE *v74; // r9
  unsigned __int64 v75; // rax
  char *v76; // r15
  unsigned __int64 v77; // rdi
  HANDLE v78; // rax
  __int64 v79; // rdi
  HANDLE v80; // rax
  int v81; // ebx
  int v82; // esi
  unsigned __int64 v83; // r12
  unsigned __int64 v84; // r14
  __int64 v85; // rdi
  unsigned __int64 v86; // r14
  unsigned __int64 v87; // rdi
  __int64 v88; // r13
  __m128i v89; // xmm0
  __m128i *v90; // rcx
  void **v91; // rdi
  void *v92; // rsi
  HANDLE v93; // rax
  HANDLE v94; // rax
  void **v95; // rdi
  void *v96; // rsi
  HANDLE v97; // rax
  HANDLE v98; // rax
  char *v99; // rsi
  __int64 v100; // r12
  __int64 *v101; // rbx
  void *v102; // rdi
  HANDLE v103; // rax
  HANDLE v104; // rax
  char *v105; // rsi
  __int64 v106; // r12
  __int64 v107; // rbx
  void *v108; // rdi
  HANDLE v109; // rax
  HANDLE v110; // rax
  void *v111; // rsi
  HANDLE v112; // rax
  int result; // eax
  __int64 v114; // rdi
  void **v115; // rbx
  void *v116; // rsi
  HANDLE v117; // rax
  void **v118; // rdi
  void *v119; // rsi
  HANDLE v120; // rax
  HANDLE v121; // rax
  void **v122; // rdi
  void *v123; // rsi
  HANDLE v124; // rax
  HANDLE v125; // rax
  char *v126; // rsi
  __int64 v127; // r12
  __int64 *v128; // rbx
  void *v129; // rdi
  HANDLE v130; // rax
  HANDLE v131; // rax
  char *v132; // rsi
  __int64 v133; // r12
  __int64 v134; // rbx
  void *v135; // rdi
  HANDLE v136; // rax
  HANDLE v137; // rax
  void *v138; // rsi
  HANDLE v139; // rax
  __int64 v140; // rdi
  void **v141; // rbx
  void *v142; // rsi
  HANDLE v143; // rax
  __int64 v144; // rcx
  __int64 v145; // rsi
  HANDLE v146; // rax
  void **v147; // rdi
  void *v148; // rsi
  HANDLE v149; // rax
  HANDLE v150; // rax
  void **v151; // rdi
  void *v152; // rsi
  HANDLE v153; // rax
  HANDLE v154; // rax
  char *v155; // rsi
  __int64 v156; // r12
  __int64 *v157; // rbx
  void *v158; // rdi
  HANDLE v159; // rax
  HANDLE v160; // rax
  char *v161; // rsi
  __int64 v162; // r12
  __int64 v163; // rbx
  void *v164; // rdi
  HANDLE v165; // rax
  HANDLE v166; // rax
  void *v167; // rsi
  HANDLE v168; // rax
  __int64 v169; // rdi
  void **v170; // rbx
  void *v171; // rsi
  HANDLE v172; // rax
  void *v173; // rsi
  HANDLE v174; // rax
  __int64 *v175; // rdi
  __int64 v176; // rbx
  char *j; // rsi
  __int64 v178; // [rsp+48h] [rbp-38h]
  __int64 v179; // [rsp+50h] [rbp-30h] BYREF
  __int64 v180; // [rsp+58h] [rbp-28h]
  __int64 v181; // [rsp+60h] [rbp-20h]
  LPVOID v182; // [rsp+68h] [rbp-18h]
  __int64 v183; // [rsp+70h] [rbp-10h]
  _QWORD *v184; // [rsp+78h] [rbp-8h]
  LPVOID v185[2]; // [rsp+80h] [rbp+0h] BYREF
  __int64 v186; // [rsp+90h] [rbp+10h]
  __m128i v187; // [rsp+A0h] [rbp+20h] BYREF
  unsigned __int64 v188; // [rsp+B0h] [rbp+30h]
  __int64 v189; // [rsp+B8h] [rbp+38h]
  __m128i *v190; // [rsp+C0h] [rbp+40h]
  __int64 v191; // [rsp+C8h] [rbp+48h]
  __int64 v192; // [rsp+D0h] [rbp+50h] BYREF
  LPVOID v193; // [rsp+D8h] [rbp+58h]
  __int64 *v194; // [rsp+E0h] [rbp+60h]
  __int64 v195; // [rsp+E8h] [rbp+68h] BYREF
  LPVOID v196; // [rsp+F0h] [rbp+70h]
  __int64 v197; // [rsp+F8h] [rbp+78h]
  __m128i v198; // [rsp+100h] [rbp+80h] BYREF
  unsigned __int64 v199; // [rsp+110h] [rbp+90h]
  __int64 v200; // [rsp+118h] [rbp+98h] BYREF
  LPVOID v201; // [rsp+120h] [rbp+A0h]
  __int64 v202; // [rsp+128h] [rbp+A8h]
  __m128i v203; // [rsp+130h] [rbp+B0h] BYREF
  _QWORD *v204; // [rsp+140h] [rbp+C0h]
  __m128i v205; // [rsp+148h] [rbp+C8h]
  _QWORD *v206; // [rsp+158h] [rbp+D8h]
  LPVOID lpMem; // [rsp+160h] [rbp+E0h]
  LPVOID v208; // [rsp+168h] [rbp+E8h]
  __int64 v209; // [rsp+178h] [rbp+F8h]
  __m128i v210; // [rsp+180h] [rbp+100h] BYREF
  __int64 *v211; // [rsp+190h] [rbp+110h]
  __int64 *v212; // [rsp+198h] [rbp+118h]
  LPVOID v213; // [rsp+1A0h] [rbp+120h]
  __int64 v214; // [rsp+1A8h] [rbp+128h] BYREF
  LPVOID v215; // [rsp+1B0h] [rbp+130h]
  __int64 v216; // [rsp+1B8h] [rbp+138h]
  __m128i v217; // [rsp+1C0h] [rbp+140h] BYREF
  _QWORD *v218; // [rsp+1D0h] [rbp+150h] BYREF
  __int64 *v219; // [rsp+1D8h] [rbp+158h]
  LPVOID v220; // [rsp+1E0h] [rbp+160h]
  LPVOID v221; // [rsp+1E8h] [rbp+168h]
  unsigned __int64 v222; // [rsp+1F0h] [rbp+170h]

  v222 = 0xFFFFFFFFFFFFFFFEuLL;
  v219 = a2 + 0x12E7;
  sub_141EA9770(&v203);
  v8 = lpMem;
  if ( lpMem != nullptr )
    v9 = *((_QWORD *)lpMem + 6);
  else
    v9 = 0;
  v212 = a2;
  v217.m128i_i64[0] = v9;
  v217.m128i_i64[1] = (__int64)lpMem;
  v218 = (_QWORD *)v205.m128i_i64[0];
  __wind
  {
    sub_141309280(&v200, &v217);
  }
  __unwind
  {
    sub_1402CC0D0(&v203);
  }
  if ( v8 != nullptr )
  {
    v10 = (_QWORD *)v8[5];
    while ( v10 != v8 )
    {
      __eh34_enter_wind_state(0xFFFFFFFF, 1);
      __wind
      {
        v11 = v10;
        v10 = (_QWORD *)v10[5];
        sub_140370A60(v11);
      }
      __unwind
      {
        sub_14036D4E0(&v203);
      }
      if ( __eh34_unwind(1) )
        goto unwind_state_1;
      __eh34_exit_wind_state(1, 0xFFFFFFFF);
    }
    ProcessHeap = GetProcessHeap();
    HeapFree(ProcessHeap, 0, v8);
  }
  v190 = a1;
  v13 = v208;
  if ( v208 != nullptr )
  {
    do
    {
      v14 = (_QWORD *)v13[5];
      v15 = GetProcessHeap();
      HeapFree(v15, 0, v13);
      v13 = v14;
    }
    while ( v14 != nullptr );
  }
  if ( v203.m128i_i64[1] != 0 && 0x11 * v203.m128i_i64[1] != 0xFFFFFFFFFFFFFFDFuLL )
  {
    v16 = (void *)(v203.m128i_i64[0] - 0x10 * v203.m128i_i64[1] - 0x10);
    v17 = GetProcessHeap();
    HeapFree(v17, 0, v16);
  }
  v18 = v212;
  __eh34_enter_wind_state(0xFFFFFFFF, 1);
  sub_14212F580(&v214);
  v19 = a4[1];
  v20 = a4[2];
  v21 = v19 + 0x30 * v20;
  __eh34_enter_wind_state(1, 2);
  sub_1422AD290(&v195, v19, v21);
  v22 = a4[4];
  v23 = (void *)a4[5];
  __eh34_enter_wind_state(2, 3);
  v189 = v22;
  v209 = v22 + 0x30LL * (_QWORD)v23;
  sub_1422AD290(&v192, v22, v209);
  if ( v18[0x324A] != 0 )
  {
    v26 = __ROL8__(0xF1357AEA2E62A9C5uLL * a3, 0x14);
    v24 = v18[0x3247];
    v27 = v18[0x3248];
    v28 = _mm_cvtsi32_si128(v26 >> 0x39);
    v29 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v28, v28), 0), 0x44);
    v30 = 0;
    for ( i = 0; ; i += 0x10 )
    {
      v32 = v27 & v26;
      v33 = _mm_loadu_si128((const __m128i *)(v24 + v32));
      _R9D = _mm_movemask_epi8(_mm_cmpeq_epi8(v33, v29));
      if ( _R9D != 0 )
        break;
LABEL_20:
      if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v33, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
        goto LABEL_268;
      v26 = i + v32 + 0x10;
    }
    while ( 1 )
    {
      __asm { tzcnt   r11d, r9d }
      v35 = v24 - 0x10 * (v27 & ((unsigned __int64)_R11 + v32));
      _R11 = *(_QWORD **)(v35 - 0x10);
      if ( a3 == *_R11 )
        break;
      v36 = _R9D - 1;
      LOWORD(v36) = _R9D & (_R9D - 1);
      _R9D = v36;
      if ( (_WORD)v36 == 0 )
        goto LABEL_20;
    }
    v30 = *(_QWORD *)(v35 - 8);
  }
  else
  {
    v30 = 0;
  }
LABEL_268:
  __eh34_enter_wind_state(3, 4);
  v210.m128i_i64[0] = v19;
  v210.m128i_i64[1] = v19 + 0x30 * v20;
  v211 = v18;
  if ( v20 != 0 )
  {
    v37 = sub_143BABBF0(v24, 0, 8 * v20);
    if ( v37 == 0 )
      sub_144492BAF(8, 8 * v20);
  }
  else
  {
    v37 = 8;
  }
  v213 = v23;
  v180 = v20;
  v217.m128i_i64[0] = v20;
  v217.m128i_i64[1] = v37;
  v218 = nullptr;
  v204 = (_QWORD *)v37;
  v203 = (__m128i)(unsigned __int64)&v218;
  __wind
  {
    sub_143149140(&v210, &v203);
    v198 = _mm_loadu_si128(&v217);
    v38 = (__int64)v218;
    v199 = (unsigned __int64)v218;
    v220 = (LPVOID)v198.m128i_i64[1];
  }
  __unwind
  {
    sub_1400128F0(&v217);
  }
  __wind
  {
    v181 = v19;
    sub_1408F6310(v185, v19, v21);
    __wind
    {
      v39 = v186;
      v179 = v30;
      v182 = v185[1];
      v210.m128i_i64[0] = (__int64)v185[1];
      v210.m128i_i64[1] = (__int64)v185[1] + 0x18 * v186;
      v211 = &v179;
      if ( v186 != 0 )
      {
        v40 = sub_143BABBF0(v185[1], 0, 4 * v186);
        if ( v40 == 0 )
          sub_144492BAF(1, 4 * v39);
      }
      else
      {
        v40 = 1;
      }
      v217.m128i_i64[0] = v39;
      v217.m128i_i64[1] = v40;
      v218 = nullptr;
      v204 = (_QWORD *)v40;
      v203 = (__m128i)(unsigned __int64)&v218;
      __wind
      {
        sub_1431424E0(&v210, &v203);
        v41 = v18 + 0x38D;
        v221 = (LPVOID)v217.m128i_i64[1];
        v183 = v217.m128i_i64[0];
        v42 = v218;
      }
      __unwind
      {
        sub_1400128F0(&v217);
      }
      __wind
      {
        v184 = v41;
        sub_1435CBD80((unsigned int)&v203, (_DWORD)v41, (unsigned int)&v214, (_DWORD)v219, (__int64)&v200, (__int64)&v195, (__int64)&v192, (__int64)v220, v38, 1, v179);
        __wind
        {
          v191 = v197;
          sub_1412E5500(&v203);
          v48 = (char *)v221;
          v43 = (char *)v221 + 4 * (_QWORD)v42;
          v44 = (int)v215;
          v45 = v216;
          v49 = 0;
        }
        __unwind
        {
          sub_140016DC0(&v203);
        }
      }
      __unwind
      {
        sub_140012920(v183, v221);
      }
    }
    __unwind
    {
      sub_140016DC0(v185);
    }
  }
  __unwind
  {
    sub_1400128F0(&v198);
  }
  if ( __eh34_unwind(4) )
  {
unwind_state_4:
    sub_14017C8F0(&v192);
    __eh34_continue_unwinding(4, 3);
  }
  __eh34_exit_wind_state(4, 3);
  if ( __eh34_unwind(3) )
  {
unwind_state_3:
    sub_14017C8F0(&v195);
    __eh34_continue_unwinding(3, 2);
  }
  __eh34_exit_wind_state(3, 2);
  if ( __eh34_unwind(2) )
  {
unwind_state_2:
    sub_14012D750(&v214);
    __eh34_continue_unwinding(2, 1);
  }
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
  {
unwind_state_1:
    sub_140016DC0(&v200);
    __eh34_propagate_exception_into_caller(1, 0xFFFFFFFF);
  }
  __eh34_exit_wind_state(1, 0xFFFFFFFF);
  while ( v48 != v43 )
  {
    v46 = v48;
    v47 = v49;
    v48 += 4;
    ++v49;
    if ( v47 < (unsigned __int64)v204 && *v46 != 0xFF )
      sub_1418B5230(v44, v45, v203.m128i_i32[2] + 0x18 * v47, (_DWORD)v46, 4);
  }
  __eh34_enter_wind_state(0xFFFFFFFF, 1);
  __eh34_enter_wind_state(1, 2);
  __eh34_enter_wind_state(2, 3);
  __eh34_enter_wind_state(3, 4);
  __wind
  {
    v188 = (unsigned __int64)v204;
    v187 = _mm_loadu_si128(&v203);
    if ( v183 != 0 )
    {
      v51 = GetProcessHeap();
      HeapFree(v51, 0, v221);
    }
    v52 = v212;
    if ( v39 != 0 )
    {
      v53 = (void **)((char *)v182 + 8);
      do
      {
        if ( v53[0xFFFFFFFF] != nullptr )
        {
          v54 = *v53;
          v55 = GetProcessHeap();
          HeapFree(v55, 0, v54);
        }
        v53 += 3;
        --v39;
      }
      while ( v39 != 0 );
    }
    if ( v185[0] != nullptr )
    {
      v56 = GetProcessHeap();
      HeapFree(v56, 0, v182);
    }
    v57 = (unsigned __int64)v213;
    if ( v198.m128i_i64[0] != 0 )
    {
      v58 = GetProcessHeap();
      HeapFree(v58, 0, v220);
    }
    v210.m128i_i64[0] = v189;
    v210.m128i_i64[1] = v209;
    v211 = v52;
    if ( v57 != 0 )
    {
      v59 = sub_143BABBF0(v50, 0, 8 * v57);
      if ( v59 == 0 )
        sub_144492BAF(8, 8 * v57);
    }
    else
    {
      v59 = 8;
    }
    v217.m128i_i64[0] = v57;
    v217.m128i_i64[1] = v59;
    v218 = nullptr;
    v204 = (_QWORD *)v59;
    v203 = (__m128i)(unsigned __int64)&v218;
    __wind
    {
      sub_143149140(&v210, &v203);
    }
    __unwind
    {
      sub_1400128F0(&v217);
    }
    __wind
    {
      *(__m128i *)v185 = _mm_loadu_si128(&v217);
      v61 = (__int64)v218;
      v186 = (__int64)v218;
      v62 = v185[1];
      if ( v57 != 0 )
      {
        v63 = (_DWORD *)sub_143BABBF0(v60, 0, 4 * v57);
        if ( v63 == nullptr )
          sub_144492BAF(1, 4 * v57);
        v64 = 1;
        v65 = v63;
        v66 = (int)v184;
        if ( v57 != 1 )
        {
          v67 = 1;
          v65 = v63;
          if ( v57 < 9 )
            goto LABEL_318;
          v68 = (v57 - 1) & 0xFFFFFFFFFFFFFFF8uLL;
          v65 = &v63[v68];
          v67 = v68 + 1;
          v69 = 0;
          si128 = _mm_load_si128((const __m128i *)&xmmword_144602520);
          do
          {
            *(__m128i *)&v63[v69] = si128;
            *(__m128i *)&v63[v69 + 4] = si128;
            v69 += 8;
          }
          while ( v68 != v69 );
          v64 = v57;
          if ( v57 - 1 != v68 )
          {
LABEL_318:
            do
            {
              ++v67;
              *v65++ = 0xFF;
            }
            while ( v57 != v67 );
            v64 = v57;
          }
        }
        v220 = (LPVOID)v64;
        v221 = v63;
        *v65 = 0xFF;
      }
      else
      {
        v220 = nullptr;
        v221 = (LPVOID)1;
        v66 = (int)v184;
      }
      __wind
      {
        LOBYTE(v178) = 1;
        sub_1435CBD80((unsigned int)&v203, v66, (unsigned int)&v214, (_DWORD)v219, (__int64)&v200, (__int64)&v192, (__int64)&v195, (__int64)v62, v61, v178);
        __wind
        {
          v219 = v194;
          sub_1412E5500(&v203);
          v76 = (char *)v221;
          v71 = (char *)v221 + 4 * (_QWORD)v213;
          v72 = (int)v215;
          v73 = v216;
          v77 = 0;
          while ( v76 != v71 )
          {
            v74 = v76;
            v75 = v77;
            v76 += 4;
            ++v77;
            if ( v75 < (unsigned __int64)v204 && *v74 != 0xFF )
              sub_1418B5230(v72, v73, v203.m128i_i32[2] + 0x18 * v75, (_DWORD)v74, 4);
          }
          v199 = (unsigned __int64)v204;
          v198 = _mm_loadu_si128(&v203);
          if ( v220 != nullptr )
          {
            v78 = GetProcessHeap();
            HeapFree(v78, 0, v221);
          }
          v79 = v180;
          if ( v185[0] != nullptr )
          {
            v80 = GetProcessHeap();
            HeapFree(v80, 0, v62);
          }
        }
        __unwind
        {
          sub_140016DC0(&v203);
        }
      }
      __unwind
      {
        sub_140012920(v220, v221);
      }
    }
    __unwind
    {
      sub_1400128F0(v185);
    }
    __wind
    {
      v81 = (int)v215;
      v82 = v216;
      v221 = (LPVOID)v187.m128i_i64[1];
      v83 = v188;
      if ( v79 != 0 )
      {
        v84 = 0;
        v85 = v181;
        do
        {
          if ( v84 < v83 )
          {
            v203.m128i_i32[0] = *(_DWORD *)(v85 + 0x24);
            if ( v203.m128i_i32[0] == 0 )
              v203.m128i_i8[0] = *(_BYTE *)(v85 + 0x28);
            sub_1418B5230(v81, v82, (_DWORD)v221 + 0x18 * v84, (unsigned int)&v203, 4);
          }
          v85 += 0x30;
          ++v84;
        }
        while ( v85 != v21 );
        v81 = (int)v215;
        v82 = v216;
      }
    }
    __unwind
    {
      sub_140016DC0(&v198);
    }
  }
  __unwind
  {
    sub_140016DC0(&v187);
  }
  if ( __eh34_unwind(4) )
    goto unwind_state_4;
  __eh34_exit_wind_state(4, 3);
  if ( __eh34_unwind(3) )
    goto unwind_state_3;
  __eh34_exit_wind_state(3, 2);
  if ( __eh34_unwind(2) )
    goto unwind_state_2;
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0xFFFFFFFF);
  v220 = (LPVOID)v198.m128i_i64[1];
  v86 = v199;
  if ( v213 != nullptr )
  {
    v87 = 0;
    v88 = v189;
    do
    {
      if ( v87 < v86 )
      {
        v203.m128i_i32[0] = *(_DWORD *)(v88 + 0x24);
        if ( v203.m128i_i32[0] == 0 )
          v203.m128i_i8[0] = *(_BYTE *)(v88 + 0x28);
        sub_1418B5230(v81, v82, (_DWORD)v220 + 0x18 * v87, (unsigned int)&v203, 4);
      }
      v88 += 0x30;
      ++v87;
    }
    while ( v88 != v209 );
  }
  sub_142BABCD0((unsigned int)&v217, (_DWORD)v212, v181, v180, (__int64)v221, v83);
  if ( v217.m128i_i64[0] == 0xFFFFFFFFFFFFFFFFuLL )
  {
    v190->m128i_i64[0] = 0xFFFFFFFFFFFFFFFFuLL;
    if ( v86 != 0 )
    {
      v118 = (void **)((char *)v220 + 8);
      do
      {
        if ( v118[0xFFFFFFFF] != nullptr )
        {
          v119 = *v118;
          v120 = GetProcessHeap();
          HeapFree(v120, 0, v119);
        }
        v118 += 3;
        --v86;
      }
      while ( v86 != 0 );
    }
    if ( v198.m128i_i64[0] != 0 )
    {
      v121 = GetProcessHeap();
      HeapFree(v121, 0, v220);
    }
    if ( v83 != 0 )
    {
      v122 = (void **)((char *)v221 + 8);
      do
      {
        if ( v122[0xFFFFFFFF] != nullptr )
        {
          v123 = *v122;
          v124 = GetProcessHeap();
          HeapFree(v124, 0, v123);
        }
        v122 += 3;
        --v83;
      }
      while ( v83 != 0 );
    }
    if ( v187.m128i_i64[0] != 0 )
    {
      v125 = GetProcessHeap();
      HeapFree(v125, 0, v221);
    }
    v126 = (char *)v193;
    v127 = v191;
    if ( v219 != nullptr )
    {
      v219 = (__int64 *)(0x20LL * (_QWORD)v219);
      v128 = nullptr;
      do
      {
        if ( *(__int64 *)((char *)v128 + (_QWORD)v126 + 8) != 0 )
        {
          v129 = *(void **)((char *)v128 + (_QWORD)v126 + 0x10);
          v130 = GetProcessHeap();
          HeapFree(v130, 0, v129);
        }
        v128 += 4;
      }
      while ( v219 != v128 );
    }
    if ( v192 != 0 )
    {
      v131 = GetProcessHeap();
      HeapFree(v131, 0, v126);
    }
    v132 = (char *)v196;
    if ( v127 != 0 )
    {
      v133 = 0x20 * v127;
      v134 = 0;
      do
      {
        if ( *(_QWORD *)&v132[v134 + 8] != 0 )
        {
          v135 = *(void **)&v132[v134 + 0x10];
          v136 = GetProcessHeap();
          HeapFree(v136, 0, v135);
        }
        v134 += 0x20;
      }
      while ( v133 != v134 );
    }
    if ( v195 != 0 )
    {
      v137 = GetProcessHeap();
      HeapFree(v137, 0, v132);
    }
    __eh34_enter_wind_state(0xFFFFFFFF, 0x12);
    __wind
    {
      result = sub_14017F0F0(&v214);
    }
    __unwind
    {
      sub_1400128F0(&v214);
    }
    if ( __eh34_unwind(0x12) )
    {
unwind_state_18:
      sub_140016DC0(&v200);
      __eh34_propagate_exception_into_caller(0x12, 0xFFFFFFFF);
    }
    __eh34_exit_wind_state(0x12, 0xFFFFFFFF);
    if ( v214 != 0 )
    {
      v138 = v215;
      v139 = GetProcessHeap();
      result = HeapFree(v139, 0, v138);
    }
    v140 = v202;
    if ( v202 != 0 )
    {
      v141 = (void **)((char *)v201 + 8);
      do
      {
        if ( v141[0xFFFFFFFF] != nullptr )
        {
          v142 = *v141;
          v143 = GetProcessHeap();
          result = HeapFree(v143, 0, v142);
        }
        v141 += 3;
        --v140;
      }
      while ( v140 != 0 );
    }
  }
  else
  {
    v211 = v218;
    v210 = _mm_loadu_si128(&v217);
    __eh34_enter_wind_state(0xFFFFFFFF, 0x12);
    __wind
    {
      sub_142BABCD0((unsigned int)&v217, (_DWORD)v212, v189, (_DWORD)v213, (__int64)v220, v86);
    }
    __unwind
    {
      sub_1406B8260(&v210);
      sub_140016DC0(&v198);
      sub_140016DC0(&v187);
      sub_14017C8F0(&v192);
      sub_14017C8F0(&v195);
      sub_14012D750(&v214);
    }
    if ( __eh34_unwind(0x12) )
      goto unwind_state_18;
    __eh34_exit_wind_state(0x12, 0xFFFFFFFF);
    if ( v217.m128i_i64[0] == 0xFFFFFFFFFFFFFFFFuLL )
    {
      v190->m128i_i64[0] = 0xFFFFFFFFFFFFFFFFuLL;
      v144 = v210.m128i_i64[1];
      v212 = v211;
      v209 = 0;
      v213 = (LPVOID)v210.m128i_i64[1];
      while ( v212 != (__int64 *)v209 )
      {
        __eh34_enter_wind_state(0xFFFFFFFF, 0x15);
        __wind
        {
          __wind
          {
            ++v209;
            v145 = v144 + 0x158;
            ((void (*)(void))sub_1408DD3F0)();
          }
          __unwind
          {
            v175 = v212;
            v176 = v209;
            for ( j = (char *)v213; (__int64 *)v176 != v175; ++v176 )
              sub_1408DD3F0(&j[0x158 * v176]);
          }
        }
        __unwind
        {
          sub_1400128F0(&v210);
          sub_140016DC0(&v198);
          sub_140016DC0(&v187);
          sub_14017C8F0(&v192);
          sub_14017C8F0(&v195);
          sub_14012D750(&v214);
        }
        if ( __eh34_unwind(0x15) )
          goto unwind_state_21;
        __eh34_exit_wind_state(0x15, 0xFFFFFFFF);
        v144 = v145;
      }
      if ( v210.m128i_i64[0] != 0 )
      {
        v146 = GetProcessHeap();
        HeapFree(v146, 0, v213);
      }
      if ( v86 != 0 )
      {
        v147 = (void **)((char *)v220 + 8);
        do
        {
          if ( v147[0xFFFFFFFF] != nullptr )
          {
            v148 = *v147;
            v149 = GetProcessHeap();
            HeapFree(v149, 0, v148);
          }
          v147 += 3;
          --v86;
        }
        while ( v86 != 0 );
      }
      if ( v198.m128i_i64[0] != 0 )
      {
        v150 = GetProcessHeap();
        HeapFree(v150, 0, v220);
      }
      if ( v83 != 0 )
      {
        v151 = (void **)((char *)v221 + 8);
        do
        {
          if ( v151[0xFFFFFFFF] != nullptr )
          {
            v152 = *v151;
            v153 = GetProcessHeap();
            HeapFree(v153, 0, v152);
          }
          v151 += 3;
          --v83;
        }
        while ( v83 != 0 );
      }
      if ( v187.m128i_i64[0] != 0 )
      {
        v154 = GetProcessHeap();
        HeapFree(v154, 0, v221);
      }
      v155 = (char *)v193;
      v156 = v191;
      if ( v219 != nullptr )
      {
        v219 = (__int64 *)(0x20LL * (_QWORD)v219);
        v157 = nullptr;
        do
        {
          if ( *(__int64 *)((char *)v157 + (_QWORD)v155 + 8) != 0 )
          {
            v158 = *(void **)((char *)v157 + (_QWORD)v155 + 0x10);
            v159 = GetProcessHeap();
            HeapFree(v159, 0, v158);
          }
          v157 += 4;
        }
        while ( v219 != v157 );
      }
      if ( v192 != 0 )
      {
        v160 = GetProcessHeap();
        HeapFree(v160, 0, v155);
      }
      v161 = (char *)v196;
      if ( v156 != 0 )
      {
        v162 = 0x20 * v156;
        v163 = 0;
        do
        {
          if ( *(_QWORD *)&v161[v163 + 8] != 0 )
          {
            v164 = *(void **)&v161[v163 + 0x10];
            v165 = GetProcessHeap();
            HeapFree(v165, 0, v164);
          }
          v163 += 0x20;
        }
        while ( v162 != v163 );
      }
      if ( v195 != 0 )
      {
        v166 = GetProcessHeap();
        HeapFree(v166, 0, v161);
      }
      __eh34_enter_wind_state(0xFFFFFFFF, 0x15);
      __wind
      {
        result = sub_14017F0F0(&v214);
      }
      __unwind
      {
        sub_1400128F0(&v214);
      }
      if ( __eh34_unwind(0x15) )
      {
unwind_state_21:
        sub_140016DC0(&v200);
        __eh34_propagate_exception_into_caller(0x15, 0xFFFFFFFF);
      }
      __eh34_exit_wind_state(0x15, 0xFFFFFFFF);
      if ( v214 != 0 )
      {
        v167 = v215;
        v168 = GetProcessHeap();
        result = HeapFree(v168, 0, v167);
      }
      v169 = v202;
      if ( v202 != 0 )
      {
        v170 = (void **)((char *)v201 + 8);
        do
        {
          if ( v170[0xFFFFFFFF] != nullptr )
          {
            v171 = *v170;
            v172 = GetProcessHeap();
            result = HeapFree(v172, 0, v171);
          }
          v170 += 3;
          --v169;
        }
        while ( v169 != 0 );
      }
    }
    else
    {
      v206 = v218;
      v205 = v217;
      v204 = v211;
      v89 = _mm_load_si128(&v210);
      v203 = v89;
      v90 = v190;
      v190[2].m128i_i64[0] = v217.m128i_i64[1];
      v90[2].m128i_i64[1] = (__int64)v206;
      v90[1].m128i_i64[0] = (__int64)v204;
      v90[1].m128i_i64[1] = v205.m128i_i64[0];
      *v90 = v89;
      if ( v86 != 0 )
      {
        v91 = (void **)((char *)v220 + 8);
        do
        {
          if ( v91[0xFFFFFFFF] != nullptr )
          {
            v92 = *v91;
            v93 = GetProcessHeap();
            HeapFree(v93, 0, v92);
          }
          v91 += 3;
          --v86;
        }
        while ( v86 != 0 );
      }
      if ( v198.m128i_i64[0] != 0 )
      {
        v94 = GetProcessHeap();
        HeapFree(v94, 0, v220);
      }
      if ( v83 != 0 )
      {
        v95 = (void **)((char *)v221 + 8);
        do
        {
          if ( v95[0xFFFFFFFF] != nullptr )
          {
            v96 = *v95;
            v97 = GetProcessHeap();
            HeapFree(v97, 0, v96);
          }
          v95 += 3;
          --v83;
        }
        while ( v83 != 0 );
      }
      if ( v187.m128i_i64[0] != 0 )
      {
        v98 = GetProcessHeap();
        HeapFree(v98, 0, v221);
      }
      v99 = (char *)v193;
      v100 = v191;
      if ( v219 != nullptr )
      {
        v219 = (__int64 *)(0x20LL * (_QWORD)v219);
        v101 = nullptr;
        do
        {
          if ( *(__int64 *)((char *)v101 + (_QWORD)v99 + 8) != 0 )
          {
            v102 = *(void **)((char *)v101 + (_QWORD)v99 + 0x10);
            v103 = GetProcessHeap();
            HeapFree(v103, 0, v102);
          }
          v101 += 4;
        }
        while ( v219 != v101 );
      }
      if ( v192 != 0 )
      {
        v104 = GetProcessHeap();
        HeapFree(v104, 0, v99);
      }
      v105 = (char *)v196;
      if ( v100 != 0 )
      {
        v106 = 0x20 * v100;
        v107 = 0;
        do
        {
          if ( *(_QWORD *)&v105[v107 + 8] != 0 )
          {
            v108 = *(void **)&v105[v107 + 0x10];
            v109 = GetProcessHeap();
            HeapFree(v109, 0, v108);
          }
          v107 += 0x20;
        }
        while ( v106 != v107 );
      }
      if ( v195 != 0 )
      {
        v110 = GetProcessHeap();
        HeapFree(v110, 0, v105);
      }
      __eh34_enter_wind_state(0xFFFFFFFF, 0x15);
      __wind
      {
        result = sub_14017F0F0(&v214);
      }
      __unwind
      {
        sub_1400128F0(&v214);
      }
      if ( __eh34_unwind(0x15) )
        goto unwind_state_21;
      __eh34_exit_wind_state(0x15, 0xFFFFFFFF);
      if ( v214 != 0 )
      {
        v111 = v215;
        v112 = GetProcessHeap();
        result = HeapFree(v112, 0, v111);
      }
      v114 = v202;
      if ( v202 != 0 )
      {
        v115 = (void **)((char *)v201 + 8);
        do
        {
          if ( v115[0xFFFFFFFF] != nullptr )
          {
            v116 = *v115;
            v117 = GetProcessHeap();
            result = HeapFree(v117, 0, v116);
          }
          v115 += 3;
          --v114;
        }
        while ( v114 != 0 );
      }
    }
  }
  if ( v200 != 0 )
  {
    v173 = v201;
    v174 = GetProcessHeap();
    return HeapFree(v174, 0, v173);
  }
  return result;
}
