// rva 0xe868f0  func 0xe868f0..0xe87c12
int __fastcall sub_140E868F0(__int64 a1, void *a2, __int64 a3, __int64 a4, __int64 a5)
{
  volatile signed __int32 *v7; // rdx
  unsigned __int64 v8; // rax
  __int64 v11; // r13
  __int64 v12; // r8
  __int64 v13; // r12
  __int64 v14; // r9
  __m128i v15; // xmm0
  __int64 v16; // r13
  void *v17; // r9
  __int64 v18; // rcx
  unsigned __int64 v19; // rax
  unsigned __int64 v20; // rax
  __int64 v22; // r15
  __int64 v23; // rcx
  __m128i v24; // xmm0
  __m128i v25; // xmm0
  __int64 v26; // rdx
  unsigned __int64 v27; // rax
  __m128i v28; // xmm2
  __int64 v30; // r9
  __int64 v31; // r10
  unsigned __int64 v32; // r11
  void (__fastcall **v33)(const char *, __m128i *); // rax
  const char *v34; // rcx
  _QWORD *v35; // r13
  __int64 v36; // r12
  void *v37; // rsi
  __int64 v38; // rdi
  __int64 v39; // r15
  unsigned __int64 v40; // rax
  HANDLE v41; // rax
  __int64 v42; // r15
  __int64 v43; // r13
  char v44; // dl
  __int128 v45; // xmm0
  __int128 v46; // xmm0
  __m128i v47; // xmm0
  unsigned __int64 v48; // r14
  __int64 v49; // rsi
  __int64 v50; // rcx
  __int64 v51; // rcx
  const void *v52; // r13
  __m128i v53; // xmm6
  __int64 v54; // rax
  __int64 v55; // r9
  __int64 v56; // r14
  size_t v57; // r8
  __int64 v58; // rsi
  __int16 v59; // r8
  __int8 v60; // cl
  __m128i si128; // xmm1
  unsigned __int64 v62; // rax
  __int64 v64; // r12
  __int64 v65; // rcx
  __m128i v66; // xmm0
  __m128i v67; // xmm0
  __int64 i; // rdx
  unsigned __int64 v69; // rax
  __m128i v70; // xmm2
  HANDLE ProcessHeap; // rax
  void *v73; // r8
  __int64 (__fastcall *v74)(_QWORD); // rax
  __int64 v75; // rax
  __int64 v76; // rsi
  __int64 v77; // rax
  __int64 v78; // rcx
  volatile signed __int32 *v79; // rax
  volatile signed __int32 *v80; // r14
  __int64 v81; // rax
  unsigned __int64 v82; // rcx
  __int64 v83; // rcx
  __int64 v84; // rax
  __int64 v85; // rcx
  volatile signed __int64 *v86; // r12
  __m128i v87; // xmm0
  __m128i v88; // xmm1
  __int64 v89; // rax
  __int64 v90; // rcx
  __int64 v91; // r13
  __int64 v92; // rax
  void *v93; // r14
  __int64 v94; // rt0
  char v95; // of
  volatile signed __int64 *v96; // rsi
  volatile signed __int32 *v97; // rdx
  volatile signed __int32 *v98; // r14
  unsigned __int32 v99; // eax
  char v100; // al
  __int64 v101; // rdx
  volatile signed __int32 *v102; // rcx
  void *v103; // rax
  void *v104; // r12
  __int64 v105; // rax
  int v106; // esi
  volatile signed __int32 *v107; // rsi
  unsigned __int64 v108; // rbx
  unsigned __int64 v109; // rbx
  unsigned __int64 v110; // rbx
  unsigned __int64 v111; // rbx
  unsigned __int64 v112; // rbx
  unsigned __int64 v113; // rbx
  unsigned __int64 v114; // rbx
  unsigned __int64 v115; // rbx
  char v116; // si
  char v117; // si
  unsigned __int64 v118; // rbx
  char v119; // di
  char v120; // si
  char v121; // si
  unsigned __int64 v122; // rbx
  char v123; // si
  _QWORD *v124; // rax
  char v126; // si
  unsigned __int64 v127; // rbx
  char v128; // si
  unsigned __int64 v129; // rbx
  unsigned __int64 v130; // rdx
  unsigned __int64 v131; // rdx
  _QWORD *v133; // [rsp+98h] [rbp+18h]
  _QWORD *v134; // [rsp+98h] [rbp+18h]
  _QWORD *v135; // [rsp+98h] [rbp+18h]
  _QWORD *v136; // [rsp+98h] [rbp+18h]
  _QWORD *v137; // [rsp+98h] [rbp+18h]
  _QWORD *v138; // [rsp+98h] [rbp+18h]
  _QWORD *v139; // [rsp+98h] [rbp+18h]
  _QWORD *v140; // [rsp+98h] [rbp+18h]
  _QWORD *v141; // [rsp+98h] [rbp+18h]
  _QWORD *v142; // [rsp+98h] [rbp+18h]
  _QWORD *v143; // [rsp+98h] [rbp+18h]
  _QWORD *v144; // [rsp+98h] [rbp+18h]
  _QWORD *v145; // [rsp+98h] [rbp+18h]
  _QWORD *v146; // [rsp+98h] [rbp+18h]
  _QWORD *v147; // [rsp+98h] [rbp+18h]
  _QWORD *v148; // [rsp+98h] [rbp+18h]
  _QWORD *v149; // [rsp+98h] [rbp+18h]
  _QWORD *v150; // [rsp+98h] [rbp+18h]
  _QWORD *v151; // [rsp+98h] [rbp+18h]
  _QWORD *v152; // [rsp+98h] [rbp+18h]
  _QWORD *v153; // [rsp+98h] [rbp+18h]
  _QWORD *v154; // [rsp+98h] [rbp+18h]
  _QWORD *v155; // [rsp+98h] [rbp+18h]
  _QWORD *v156; // [rsp+98h] [rbp+18h]
  _QWORD v157[12]; // [rsp+0h] [rbp-80h] BYREF
  char v158; // [rsp+60h] [rbp-20h]
  char v159; // [rsp+61h] [rbp-1Fh]
  char v160; // [rsp+62h] [rbp-1Eh]
  char v161; // [rsp+63h] [rbp-1Dh]
  char v162; // [rsp+64h] [rbp-1Ch]
  char v163; // [rsp+65h] [rbp-1Bh]
  char v164; // [rsp+66h] [rbp-1Ah]
  char v165; // [rsp+67h] [rbp-19h]
  char v166; // [rsp+68h] [rbp-18h]
  char v167; // [rsp+69h] [rbp-17h]
  char v168; // [rsp+6Ch] [rbp-14h]
  char v169; // [rsp+6Dh] [rbp-13h]
  volatile signed __int32 *v170; // [rsp+70h] [rbp-10h]
  void *v171; // [rsp+78h] [rbp-8h]
  __int64 v172; // [rsp+80h] [rbp+0h] BYREF
  __int64 v173; // [rsp+88h] [rbp+8h]
  _QWORD *v174; // [rsp+90h] [rbp+10h]
  __int64 v175; // [rsp+98h] [rbp+18h]
  void *v176; // [rsp+A0h] [rbp+20h]
  volatile signed __int32 *v177; // [rsp+A8h] [rbp+28h]
  __int64 v178; // [rsp+B0h] [rbp+30h]
  __int64 v179; // [rsp+B8h] [rbp+38h]
  __int64 v180; // [rsp+C0h] [rbp+40h]
  volatile signed __int64 *v181; // [rsp+C8h] [rbp+48h]
  __int64 v182; // [rsp+D0h] [rbp+50h]
  __int64 v183; // [rsp+D8h] [rbp+58h]
  __int64 v184; // [rsp+E0h] [rbp+60h]
  __int64 v185; // [rsp+E8h] [rbp+68h]
  __int128 v186; // [rsp+F0h] [rbp+70h]
  _QWORD v187[4]; // [rsp+100h] [rbp+80h]
  _QWORD v188[4]; // [rsp+120h] [rbp+A0h]
  _QWORD v189[4]; // [rsp+140h] [rbp+C0h]
  _QWORD v190[4]; // [rsp+160h] [rbp+E0h]
  __int128 v191; // [rsp+180h] [rbp+100h]
  __int128 v192; // [rsp+190h] [rbp+110h]
  __int64 v193; // [rsp+1A0h] [rbp+120h]
  __int128 v194; // [rsp+1B0h] [rbp+130h]
  __int128 v195; // [rsp+1C0h] [rbp+140h]
  __int64 v196; // [rsp+1D0h] [rbp+150h]
  __int128 v197; // [rsp+1E0h] [rbp+160h]
  __int128 v198; // [rsp+1F0h] [rbp+170h]
  __int128 v199; // [rsp+200h] [rbp+180h]
  __int128 v200; // [rsp+210h] [rbp+190h]
  __int128 v201; // [rsp+220h] [rbp+1A0h]
  __int128 v202; // [rsp+230h] [rbp+1B0h]
  __int128 v203; // [rsp+240h] [rbp+1C0h]
  __int128 v204; // [rsp+250h] [rbp+1D0h]
  __int128 v205; // [rsp+260h] [rbp+1E0h]
  __int128 v206; // [rsp+270h] [rbp+1F0h]
  __int128 v207; // [rsp+280h] [rbp+200h]
  __int128 v208; // [rsp+290h] [rbp+210h]
  _QWORD v209[30]; // [rsp+2A0h] [rbp+220h] BYREF
  __int64 v210[30]; // [rsp+390h] [rbp+310h] BYREF
  _QWORD v211[136]; // [rsp+480h] [rbp+400h] BYREF
  _OWORD v212[68]; // [rsp+8C0h] [rbp+840h] BYREF
  __m128i v213[549]; // [rsp+D00h] [rbp+C80h] BYREF
  _QWORD v214[964]; // [rsp+2F50h] [rbp+2ED0h] BYREF
  _QWORD v215[978]; // [rsp+4D70h] [rbp+4CF0h] BYREF
  __m128i v216[489]; // [rsp+6C00h] [rbp+6B80h] BYREF
  __int64 *v217; // [rsp+8A90h] [rbp+8A10h]
  unsigned __int64 v218; // [rsp+8A98h] [rbp+8A18h]

  v217 = &v172;
  v218 = 0xFFFFFFFFFFFFFFFEuLL;
  v7 = *(volatile signed __int32 **)(a1 + 0x30);
  v8 = *((_QWORD *)v7 + 2);
  if ( v8 >= 0x7FFFFFFFFFFFFFFFLL )
    sub_144495780(&stru_14490C030);
  v11 = a5;
  *((_QWORD *)v7 + 2) = v8 + 1;
  v12 = *((_QWORD *)v7 + 0x305);
  if ( v12 == 0xFFFFFFFFFFFFFFFFuLL )
    goto LABEL_20;
  v13 = (__int64)(v7 + 6);
  v14 = *((_QWORD *)v7 + 0x306);
  v15 = _mm_loadu_si128((const __m128i *)(v7 + 0x62A));
  v170 = v7;
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  sub_14369BDE0((unsigned int)v213, (_DWORD)v7 + 0x18, v12, v14, v15.m128i_i64[0], v15.m128i_i64[1], *((_QWORD *)v7 + 0x326));
  if ( __eh34_unwind(0) )
  {
unwind_state_0:
    v156 = v157;
    --*(_QWORD *)(*(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x70) + 0x10LL);
    __eh34_propagate_exception_into_caller(0, 0xFFFFFFFF);
  }
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  if ( v213[0].m128i_i64[0] == 0xFFFFFFFFFFFFFFFFuLL )
  {
LABEL_19:
    v7 = v170;
    v8 = *((_QWORD *)v170 + 2) - 1LL;
LABEL_20:
    *((_QWORD *)v7 + 2) = v8;
    goto LABEL_21;
  }
  memcpy(v210, v213, sizeof(v210));
  v16 = v210[0x17];
  v17 = *((void **)v170 + 0x305);
  v18 = *((_QWORD *)v170 + 0x306);
  v19 = *((_QWORD *)v170 + 0x326);
  v160 = 1;
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  v185 = v18;
  v176 = v17;
  sub_14260D6D0(v213, v13, v210[0x17], v17, v18, 1u, v19);
  if ( __eh34_unwind(1) )
  {
unwind_state_1:
    v155 = v157;
    if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) != 0 )
      sub_140EDF460(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x390);
    __eh34_continue_unwinding(1, 0);
  }
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  if ( v213[0].m128i_i64[0] == 0xFFFFFFFFFFFFFFFFuLL )
  {
LABEL_18:
    sub_140EDF460(v210);
    v11 = a5;
    goto LABEL_19;
  }
  v174 = (_QWORD *)a4;
  memcpy(v215, v213, sizeof(v215));
  if ( *((_QWORD *)v170 + 0x1EFC) == 0 )
  {
LABEL_16:
    a4 = (__int64)v174;
LABEL_295:
    __eh34_enter_wind_state(0xFFFFFFFF, 0);
    __eh34_enter_wind_state(0, 1);
    __wind
    {
      sub_140EDC470(v215);
    }
    __unwind
    {
      v150 = v157;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 1;
      sub_140ED2A10(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6B80);
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 1;
    }
    __wind
    {
      sub_1401AC960(&v215[0x3C2]);
    }
    __unwind
    {
      v151 = v157;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 1;
      sub_1401AC960(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6BB0);
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 1;
    }
    v160 = 1;
    sub_1401AC960(&v215[0x3C8]);
    if ( __eh34_unwind(1) )
      goto unwind_state_1;
    __eh34_exit_wind_state(1, 0);
    if ( __eh34_unwind(0) )
      goto unwind_state_0;
    __eh34_exit_wind_state(0, 0xFFFFFFFF);
    goto LABEL_18;
  }
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  v175 = v16;
  v167 = 1;
  v20 = sub_140DC2010(v170 + 0x3DFA, v170 + 0x60A);
  v22 = *((_QWORD *)v170 + 0x1EF9);
  v23 = *((_QWORD *)v170 + 0x1EFA);
  v24 = _mm_cvtsi32_si128(v20 >> 0x39);
  v25 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v24, v24), 0), 0x44);
  v26 = 0;
  if ( __eh34_unwind(2) )
  {
unwind_state_2:
    v154 = v157;
    if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x69) != 0 )
    {
      sub_140EDDAF0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x4D70);
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 1;
    }
    else
    {
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x62) = 0;
    }
    __eh34_continue_unwinding(2, 1);
  }
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  while ( 1 )
  {
    v27 = v23 & v20;
    v28 = _mm_loadu_si128((const __m128i *)(v22 + v27));
    _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v28, v25));
    if ( _R8D != 0 )
      break;
LABEL_14:
    if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v28, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
      goto LABEL_16;
    v20 = v26 + v27 + 0x10;
    v26 += 0x10;
  }
  v30 = *((_QWORD *)v170 + 0x305);
  v31 = *((_QWORD *)v170 + 0x306);
  v178 = a3;
  v171 = a2;
  while ( 1 )
  {
    __asm { tzcnt   r11d, r8d }
    v32 = 0xFFFFFFFFFFFFFF50uLL * (v23 & (v27 + _R11));
    if ( (_DWORD)v30 == *(_DWORD *)(v22 + v32 - 0xB0) && v31 == *(_QWORD *)(v22 + v32 - 0xA8) )
      break;
    _R11 = (unsigned int)(_R8D - 1);
    LOWORD(_R11) = _R8D & (_R8D - 1);
    _R8D = _R11;
    a3 = v178;
    a2 = v171;
    if ( (_WORD)_R11 == 0 )
      goto LABEL_14;
  }
  v42 = v32 + v22;
  LODWORD(v209[1]) = *(_DWORD *)(v42 - 8);
  v209[0] = *(_QWORD *)(v42 - 0x10);
  v43 = *(_QWORD *)(v42 - 0x18);
  v44 = *(_BYTE *)(v42 - 2);
  v45 = *(_OWORD *)(v42 - 0x78);
  *(_OWORD *)&v211[2] = *(_OWORD *)(v42 - 0x68);
  *(_OWORD *)v211 = v45;
  v46 = *(_OWORD *)(v42 - 0x58);
  v212[1] = *(_OWORD *)(v42 - 0x48);
  v212[0] = v46;
  v216[2].m128i_i64[0] = *(_QWORD *)(v42 - 0x80);
  v47 = _mm_loadu_si128((const __m128i *)(v42 - 0xA0));
  v216[1] = _mm_loadu_si128((const __m128i *)(v42 - 0x90));
  v216[0] = v47;
  v48 = *(_QWORD *)(v42 - 0x28);
  v49 = 8 * v48;
  v50 = 0x7FFFFFFFFFFFFFF8LL;
  LOBYTE(v50) = v48 >> 0x3D != 0 || 8 * v48 > 0x7FFFFFFFFFFFFFF8LL;
  if ( (_BYTE)v50 != 0 )
  {
    v51 = 0;
    goto LABEL_37;
  }
  LOBYTE(v173) = v44;
  v172 = v43;
  v52 = *(const void **)(v42 - 0x30);
  v53 = *(__m128i *)(v42 - 0x28);
  if ( v49 != 0 )
  {
    v54 = sub_143BABBF0(v50, 0, 8 * v48);
    if ( v54 == 0 )
    {
      v51 = 8;
LABEL_37:
      v167 = 1;
      __eh34_enter_wind_state(0xFFFFFFFF, 0);
      __eh34_enter_wind_state(0, 1);
      __eh34_enter_wind_state(1, 2);
      sub_144492BAF(v51, 8 * v48);
    }
    v55 = v48;
  }
  else
  {
    v54 = 8;
    v55 = 0;
  }
  if ( v48 != 0 )
  {
    v56 = v54;
    v57 = v49;
    v58 = v55;
    memcpy((void *)v54, v52, v57);
    v55 = v58;
    v54 = v56;
  }
  v59 = *(_WORD *)(v42 - 4);
  v60 = *(_BYTE *)(v42 - 1);
  v213[9].m128i_i64[0] = v209[0];
  v213[9].m128i_i32[2] = v209[1];
  v213[8].m128i_i64[1] = v172;
  v213[9].m128i_i8[0xE] = v173;
  qmemcpy(&v213[2].m128i_u64[1], v211, 0x20);
  qmemcpy(&v213[4].m128i_u64[1], v212, 0x20);
  si128 = _mm_load_si128(&v216[1]);
  v213[0] = _mm_load_si128(v216);
  v213[1] = si128;
  v213[2].m128i_i64[0] = v216[2].m128i_i64[0];
  v213[6].m128i_i64[1] = v55;
  v213[7].m128i_i64[0] = v54;
  *(__m128i *)((char *)&v213[7] + 8) = v53;
  v213[9].m128i_i16[6] = v59;
  v213[9].m128i_i8[0xF] = v60;
  v167 = 1;
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  sub_1430528A0(v214);
  if ( __eh34_unwind(2) )
    goto unwind_state_2;
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  LODWORD(a3) = v178;
  LODWORD(a2) = (_DWORD)v171;
  a4 = (__int64)v174;
  if ( *((_QWORD *)v170 + 0x1F02) == 0 )
  {
LABEL_52:
    if ( v214[0xD] != 0 )
    {
      a2 = (void *)v214[0xE];
      ProcessHeap = GetProcessHeap();
      v73 = a2;
      LODWORD(a2) = (_DWORD)v171;
      HeapFree(ProcessHeap, 0, v73);
    }
    goto LABEL_295;
  }
  v62 = sub_1401CE7A0(v170 + 0x3E06, &v210[0x17]);
  v64 = *((_QWORD *)v170 + 0x1EFF);
  v65 = *((_QWORD *)v170 + 0x1F00);
  v66 = _mm_cvtsi32_si128(v62 >> 0x39);
  v67 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v66, v66), 0), 0x44);
  for ( i = 0; ; i += 0x10 )
  {
    v69 = v65 & v62;
    v70 = _mm_loadu_si128((const __m128i *)(v64 + v69));
    _R8D = _mm_movemask_epi8(_mm_cmpeq_epi8(v70, v67));
    if ( _R8D != 0 )
      break;
LABEL_50:
    if ( _mm_movemask_epi8(_mm_cmpeq_epi8(v70, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL)) != 0 )
      goto LABEL_52;
    v62 = i + v69 + 0x10;
  }
  while ( 1 )
  {
    __asm { tzcnt   r9d, r8d }
    if ( v175 == *(_QWORD *)(v64 - 0x360 * (v65 & (v69 + _R9)) - 0x360) )
      break;
    _R9 = (unsigned int)(_R8D - 1);
    LOWORD(_R9) = _R8D & (_R8D - 1);
    _R8D = _R9;
    LODWORD(a2) = (_DWORD)v171;
    if ( (_WORD)_R9 == 0 )
      goto LABEL_50;
  }
  memcpy(v213, v215, 0x1E90u);
  v175 = v214[0];
  v172 = v214[0xD];
  v173 = v214[0xE];
  __eh34_enter_wind_state(0xFFFFFFFF, 0);
  __eh34_enter_wind_state(0, 1);
  __eh34_enter_wind_state(1, 2);
  __wind
  {
    sub_14017EC90(v211);
    __wind
    {
      sub_14017EC90(v212);
    }
    __unwind
    {
      v152 = v157;
      sub_140016DC0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x480);
    }
  }
  __unwind
  {
    v153 = v157;
    sub_140012920(*(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x80), *(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x88));
    sub_140EDDAF0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD00);
    sub_140EDF460(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x390);
    *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x69) = 0;
  }
  if ( __eh34_unwind(2) )
    goto unwind_state_2;
  __eh34_exit_wind_state(2, 1);
  if ( __eh34_unwind(1) )
    goto unwind_state_1;
  __eh34_exit_wind_state(1, 0);
  if ( __eh34_unwind(0) )
    goto unwind_state_0;
  __eh34_exit_wind_state(0, 0xFFFFFFFF);
  v11 = a5;
  memcpy(v216, v213, sizeof(v216));
  v202 = *(_OWORD *)&v214[0xB];
  v201 = *(_OWORD *)&v214[9];
  v200 = *(_OWORD *)&v214[7];
  v199 = *(_OWORD *)&v214[5];
  v198 = *(_OWORD *)&v214[3];
  v197 = *(_OWORD *)&v214[1];
  v191 = *(_OWORD *)&v214[0xF];
  v192 = *(_OWORD *)&v214[0x11];
  v193 = v214[0x13];
  qmemcpy(v190, v211, 0x18);
  qmemcpy(v189, v212, 0x18);
  --*((_QWORD *)v170 + 2);
  LODWORD(a2) = (_DWORD)v171;
  if ( v175 == 0xFFFFFFFFFFFFFFFFuLL )
  {
LABEL_21:
    if ( (unsigned __int64)qword_145EE9FF8 > 1 )
    {
      v33 = (void (__fastcall **)(const char *, __m128i *))&unk_144984AB8;
      if ( qword_145EEA000 == 2 )
        v33 = (void (__fastcall **)(const char *, __m128i *))off_145DFFA08;
      v34 = aRustc23a3312d9;
      if ( qword_145EEA000 == 2 )
        v34 = (const char *)qword_145DFFA00;
      v213[0].m128i_i64[0] = 0;
      v213[0].m128i_i64[1] = (__int64)aGameViewLogicC_0;
      v213[1] = (__m128i)0x1EuLL;
      v213[2].m128i_i64[0] = (__int64)aGameViewSrcLog;
      v213[2].m128i_i64[1] = 0x22;
      v213[3].m128i_i64[0] = 2;
      v213[3].m128i_i64[1] = (__int64)aGameViewLogicC_0;
      v213[4].m128i_i64[0] = 0x1E;
      v213[4].m128i_i64[1] = 0x1A2700000001LL;
      v213[5].m128i_i64[0] = (__int64)&unk_1446D8DB0;
      v213[5].m128i_i64[1] = 0x81;
      v33[4](v34, v213);
    }
    sub_140E7FAE0((unsigned int)v215, a1, (_DWORD)a2, a3, a4, v11);
    __wind
    {
      v35 = *(_QWORD **)(a1 + 0x30);
      v170 = (volatile signed __int32 *)v35[2];
      if ( v170 != nullptr )
        sub_144495740(&stru_14490C088);
      v35[2] = 0xFFFFFFFFFFFFFFFFuLL;
      v36 = v215[0];
      v37 = (void *)v215[1];
      v38 = v215[2];
      v213[0].m128i_i64[0] = v215[1];
      v213[1].m128i_i64[0] = v215[0];
      v213[0].m128i_i64[1] = v215[1];
      v213[1].m128i_i64[1] = v215[1] + 0x748LL * v215[2];
      v39 = v35[0x1DFD];
      v40 = v35[0x1DFB] - v39;
      if ( v215[2] > v40 )
      {
        __wind
        {
          __wind
          {
            v174 = v35;
            sub_144492310((_DWORD)v35 + 0xEFD8, v39, v215[2], 8, 0x748);
            v35 = v174;
            v39 = v174[0x1DFD];
          }
          __unwind
          {
            v133 = v157;
            sub_1409EB200(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD00);
          }
        }
        __unwind
        {
          v134 = v157;
          ++*(_QWORD *)(*(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x90) + 0x10LL);
        }
      }
      else if ( v215[2] == 0 )
      {
        goto LABEL_32;
      }
      LODWORD(v40) = (unsigned int)memcpy((void *)(v35[0x1DFC] + 0x748 * v39), v37, 0x748 * v38);
LABEL_32:
      v35[0x1DFD] = v38 + v39;
      if ( v36 != 0 )
      {
        v41 = GetProcessHeap();
        LODWORD(v40) = HeapFree(v41, 0, v37);
      }
    }
    __unwind
    {
      v135 = v157;
      if ( *(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x70) != 0 )
        sub_140ECD4E0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x4D70);
    }
    ++v35[2];
    return v40;
  }
  memcpy(v209, v210, sizeof(v209));
  memcpy(v215, v216, sizeof(v215));
  __eh34_enter_wind_state(0xFFFFFFFF, 7);
  __eh34_enter_wind_state(7, 8);
  v203 = v197;
  v204 = v198;
  v205 = v199;
  v206 = v200;
  v207 = v201;
  v208 = v202;
  v194 = v191;
  v195 = v192;
  v196 = v193;
  qmemcpy(v187, v190, 0x18);
  qmemcpy(v188, v189, 0x18);
  v74 = *(__int64 (__fastcall **)(_QWORD))(v215[0x369] + 0x20LL);
  v161 = 1;
  v162 = 1;
  v75 = v74(v215[0x368]);
  if ( __eh34_unwind(8) )
  {
unwind_state_8:
    v148 = v157;
    v127 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
    v128 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x64);
    if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x63) != 0 )
    {
      sub_140016DC0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x120);
      sub_140016DC0(v127 + 0x100);
      sub_140012920(*(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x80), *(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x88));
    }
    if ( (v128 & 1) != 0 )
      sub_140EDC470(v127 + 0x4D70);
    sub_140ED2A10(v127 + 0x6B80);
    __eh34_continue_unwinding(8, 7);
  }
  __eh34_exit_wind_state(8, 7);
  if ( __eh34_unwind(7) )
  {
unwind_state_7:
    v149 = v157;
    sub_140EDF460(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2A0);
    __eh34_propagate_exception_into_caller(7, 0xFFFFFFFF);
  }
  __eh34_exit_wind_state(7, 0xFFFFFFFF);
  v76 = v75;
  v77 = *(_QWORD *)(a1 + 0x30);
  if ( *(_QWORD *)(v77 + 0x10) != 0 )
  {
    v161 = 1;
    v162 = 1;
    __eh34_enter_wind_state(0xFFFFFFFF, 7);
    __eh34_enter_wind_state(7, 8);
    sub_144495740(&stru_14490C088);
  }
  __eh34_enter_wind_state(0xFFFFFFFF, 7);
  __eh34_enter_wind_state(7, 8);
  __wind
  {
    *(_QWORD *)(v77 + 0x10) = 0xFFFFFFFFFFFFFFFFuLL;
    if ( *(_DWORD *)(v77 + 0x1828) != 0xFFFFFFFF && *(_BYTE *)(v77 + 0x193D) == 1 )
      *(_BYTE *)(v77 + 0x193C) = 1;
    *(_QWORD *)(v77 + 0x10) = 0;
    memcpy((char *)v214 + 7, v216, 0x1E10u);
    v213[0].m128i_i64[0] = 1;
    v213[0].m128i_i64[1] = 1;
    v213[1].m128i_i64[0] = 0;
    v213[1].m128i_i8[8] = 0;
    memcpy((char *)&v213[1].m128i_u64[1] + 1, v214, 0x1E17u);
    v79 = (volatile signed __int32 *)sub_143BABBF0(v78, 0, 0x1E30);
    if ( v79 == nullptr )
      sub_144492B95(0x10, 0x1E30);
    v80 = v79;
    memcpy((void *)v79, v213, 0x1E30u);
    v170 = v80;
    v177 = v80;
    v168 = 1;
    v169 = 1;
  }
  __unwind
  {
    v137 = v157;
    v108 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
    *(_BYTE *)(v108 + 0x63) = 1;
    *(_BYTE *)(v108 + 0x64) = 0;
    sub_140EDC470(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD20);
    *(_BYTE *)(v108 + 0x63) = 1;
    *(_BYTE *)(v108 + 0x64) = 0;
  }
  __eh34_enter_wind_state(8, 9);
  sub_144514FB0(v211);
  v165 = 1;
  v166 = 0;
  __eh34_enter_wind_state(9, 0xA);
  sub_143061270(&v211[0x6C], a4);
  if ( __eh34_unwind(0xA) )
  {
unwind_state_10:
    v146 = v157;
    v122 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
    v123 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x67);
    if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x68) != 0 )
    {
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6C) = v123 & 1;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6D) = 0;
    }
    else
    {
      sub_140EDB0C0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x480);
      sub_1408D6EB0(v122 + 0x7E0);
      sub_1402CE6C0(v122 + 0x7C0);
      v124 = *(_QWORD **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x8A0);
      if ( (*v124)-- == 1 )
        sub_140EF5890(v122 + 0x8A0);
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6C) = v123 & 1;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6D) = 1;
    }
    __eh34_continue_unwinding(0xA, 9);
  }
  __eh34_exit_wind_state(0xA, 9);
  if ( __eh34_unwind(9) )
  {
unwind_state_9:
    v147 = v157;
    v126 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6D);
    if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6C) != 0 )
    {
      if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xA8)) == 0 )
        sub_1433D6950(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xA8);
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x63) = v126;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x64) = 0;
    }
    else
    {
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x63) = v126;
      *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x64) = 0;
    }
    __eh34_continue_unwinding(9, 8);
  }
  __eh34_exit_wind_state(9, 8);
  if ( __eh34_unwind(8) )
    goto unwind_state_8;
  __eh34_exit_wind_state(8, 7);
  if ( __eh34_unwind(7) )
    goto unwind_state_7;
  __eh34_exit_wind_state(7, 0xFFFFFFFF);
  v211[0x23] = v215[0x3D0];
  BYTE4(v211[0x28]) = v215[0x3D1];
  v81 = *(_QWORD *)(a1 + 0x30);
  v82 = *(_QWORD *)(v81 + 0x10);
  if ( v82 >= 0x7FFFFFFFFFFFFFFFLL )
  {
    v165 = 1;
    v166 = 0;
    __eh34_enter_wind_state(0xFFFFFFFF, 7);
    __eh34_enter_wind_state(7, 8);
    __eh34_enter_wind_state(8, 9);
    __eh34_enter_wind_state(9, 0xA);
    sub_144495780(&stru_14490C030);
  }
  __eh34_enter_wind_state(0xFFFFFFFF, 7);
  __eh34_enter_wind_state(7, 8);
  __eh34_enter_wind_state(8, 9);
  __eh34_enter_wind_state(9, 0xA);
  __eh34_enter_wind_state(0xA, 0xB);
  *(_QWORD *)(v81 + 0x10) = v82 + 1;
  LOBYTE(v211[0x28]) = *(_BYTE *)(v81 + 0x763);
  v83 = LOBYTE(v211[0x28]);
  --*(_QWORD *)(v81 + 0x10);
  v213[0].m128i_i64[0] = 1;
  v213[0].m128i_i64[1] = 1;
  v213[1].m128i_i64[0] = 0;
  v213[1].m128i_i8[8] = 0;
  v213[2].m128i_i64[0] = 0;
  v213[2].m128i_i64[1] = 8;
  v213[3].m128i_i64[0] = 0;
  v84 = sub_143BABBF0(v83, 0, 0x38);
  if ( v84 == 0 )
  {
    if ( __eh34_unwind(0xB) )
    {
unwind_state_11:
      v145 = v157;
      v121 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6E);
      if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6F) != 0 )
      {
        if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xB8)) == 0 )
          sub_1433D6810(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xB8);
        *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x67) = v121 & 1;
        *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x68) = 0;
      }
      else
      {
        *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x67) = v121 & 1;
        *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x68) = 1;
      }
      __eh34_continue_unwinding(0xB, 0xA);
    }
    __eh34_exit_wind_state(0xB, 0xA);
    __wind
    {
      sub_144492B95(8, 0x38);
    }
    __unwind
    {
      v109 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
      sub_140ECD9F0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD00);
      *(_BYTE *)(v109 + 0x67) = 1;
      *(_BYTE *)(v109 + 0x68) = 0;
    }
    __eh34_enter_wind_state(0xA, 0xB);
  }
  v86 = (volatile signed __int64 *)v84;
  *(_QWORD *)(v84 + 0x30) = v213[3].m128i_i64[0];
  v87 = v213[0];
  v88 = v213[1];
  *(__m128i *)(v84 + 0x20) = v213[2];
  *(__m128i *)(v84 + 0x10) = v88;
  *(__m128i *)v84 = v87;
  v179 = v84;
  v89 = sub_143BABBF0(v85, 0, 0x38);
  if ( v89 == 0 )
  {
    __wind
    {
      sub_144492B95(8, 0x38);
    }
    __unwind
    {
      v110 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
      sub_140012920(0, 8);
      *(_BYTE *)(v110 + 0x6E) = 1;
      *(_BYTE *)(v110 + 0x6F) = 1;
    }
  }
  v91 = v89;
  *(_QWORD *)v89 = 1;
  *(_QWORD *)(v89 + 8) = 1;
  *(_QWORD *)(v89 + 0x10) = 0;
  *(_BYTE *)(v89 + 0x18) = 0;
  *(_QWORD *)(v89 + 0x20) = 0;
  *(_QWORD *)(v89 + 0x28) = 8;
  *(_QWORD *)(v89 + 0x30) = 0;
  v180 = v89;
  if ( _InterlockedIncrement64(v86) > 0 )
  {
    v181 = v86;
    if ( _InterlockedIncrement64((volatile signed __int64 *)v89) > 0 )
    {
      v184 = v76;
      v182 = v89;
      v213[0x18].m128i_i64[0] = 1;
      v213[0x18].m128i_i64[1] = 1;
      v213[0x19].m128i_i8[0] = 0;
      v213[0x10].m128i_i16[0] = 0;
      v213[0x10].m128i_i64[1] = 0;
      v213[0] = 0;
      v213[8] = 0;
      v213[0x11].m128i_i64[0] = 8;
      *(__m128i *)((char *)&v213[0x11] + 8) = 0;
      v213[0x12].m128i_i64[1] = 8;
      v213[0x13].m128i_i64[0] = 0;
      v213[0x13].m128i_i8[8] = 1;
      v92 = sub_143BABBF0(v90, 0, 0x280);
      v183 = v92;
      if ( v92 == 0 )
      {
        __eh34_enter_wind_state(0xB, 0xC);
        __wind
        {
          sub_144492B95(0x80, 0x200);
        }
        __unwind
        {
          v111 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
          *(_BYTE *)(v111 + 0x6A) = 1;
          *(_BYTE *)(v111 + 0x6B) = 1;
          sub_1408522D0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD00);
          *(_BYTE *)(v111 + 0x6A) = 1;
          *(_BYTE *)(v111 + 0x6B) = 1;
        }
        if ( __eh34_unwind(0xC) )
        {
unwind_state_12:
          v144 = v157;
          v118 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
          v119 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6B);
          v120 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6A);
          if ( *(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD8) == 0 )
          {
            if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD0)) == 0 )
              sub_1433D68F0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD0);
            if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xC8)) == 0 )
              sub_1433D6810(v118 + 0xC8);
          }
          if ( (v119 & 1) != 0 )
          {
            if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xC0)) == 0 )
              sub_1433D68F0(v118 + 0xC0);
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6E) = v120 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6F) = 1;
          }
          else
          {
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6E) = v120 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6F) = 0;
          }
          __eh34_continue_unwinding(0xC, 0xB);
        }
        __eh34_exit_wind_state(0xC, 0xB);
      }
      *(_QWORD *)((v92 & 0xFFFFFFFFFFFFFF80uLL) + 0x78) = v92;
      v93 = (void *)((v92 & 0xFFFFFFFFFFFFFF80uLL) + 0x80);
      memcpy(v93, v213, 0x200u);
      *(_QWORD *)&v186 = 1;
      *((_QWORD *)&v186 + 1) = v93;
      v94 = _InterlockedIncrement64((volatile signed __int64 *)v170);
      if ( !((v94 < 0) ^ v95 | (v94 == 0)) )
      {
        v213[2].m128i_i64[1] = v184;
        v213[1].m128i_i64[0] = (__int64)v170;
        v213[1].m128i_i64[1] = (__int64)v86;
        v213[2].m128i_i64[0] = v91;
        v213[0].m128i_i64[0] = 1;
        v213[0].m128i_i64[1] = (__int64)v93;
        *(_QWORD *)&v212[0] = 0xFFFFFFFFFFFFFFFFuLL;
        v158 = 1;
        v159 = 1;
        __eh34_enter_wind_state(0xB, 0xC);
        __eh34_enter_wind_state(0xC, 0xE);
        v157[6] = v213;
        v157[5] = 0;
        LOBYTE(v157[4]) = 0;
        sub_140DA7E60(v214, v212, 0);
        v96 = (volatile signed __int64 *)v214[0];
        if ( v214[0] == 0 )
        {
          __wind
          {
            v214[0] = v214[1];
            sub_144495820((unsigned int)aFailedToSpawnT_2, 0x16, (unsigned int)v214, (unsigned int)&off_1446DC1D8, (__int64)&stru_1446D7FC8);
          }
          __unwind
          {
            v129 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
            *(_BYTE *)(v129 + 0x60) = 1;
            *(_BYTE *)(v129 + 0x61) = 1;
            sub_1400AA260(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F50);
            *(_BYTE *)(v129 + 0x60) = 1;
            *(_BYTE *)(v129 + 0x61) = 1;
          }
        }
        CloseHandle((HANDLE)v214[2]);
        if ( _InterlockedDecrement64(v96) == 0 )
        {
          __wind
          {
            sub_143BA3B20(v214);
          }
          __unwind
          {
            v138 = v157;
            if ( _InterlockedDecrement64(*(volatile signed __int64 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F58)) == 0 )
            {
              *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60) = 1;
              *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) = 1;
              sub_143BA39D0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F58);
            }
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60) = 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) = 1;
          }
        }
        if ( _InterlockedDecrement64((volatile signed __int64 *)v214[1]) == 0 )
        {
          v158 = 1;
          v159 = 1;
          sub_143BA39D0(&v214[1]);
        }
        v97 = v177;
        v98 = v177 + 4;
        v99 = *((_DWORD *)v177 + 4);
        if ( v99 > 0x3FFFFFFD || v99 != _InterlockedCompareExchange(v98, v99 + 1, v99) )
        {
          v158 = 1;
          v159 = 1;
          v107 = v97;
          sub_1445BCE80(v97 + 4);
          v97 = v107;
        }
        v170 = v98;
        v100 = *((_BYTE *)v97 + 0x18);
        v101 = (__int64)(v97 + 8);
        if ( v100 != 0 )
        {
          __wind
          {
            v213[0].m128i_i64[0] = v101;
            v213[0].m128i_i64[1] = (__int64)v170;
            sub_144495820((unsigned int)aCalledResultUn_50, 0x2B, (unsigned int)v213, (unsigned int)&off_1446DC258, (__int64)&stru_1446D8D98);
          }
          __unwind
          {
            v131 = (unsigned __int64)v157;
            v112 = v131 & 0xFFFFFFFFFFFFFF80uLL;
            if ( __OFSUB__(-(_InterlockedDecrement(*(volatile signed __int32 **)((v131 & 0xFFFFFFFFFFFFFF80uLL) + 0xD08)) & 0xBFFFFFFF), 1) )
            {
              *(_BYTE *)(v112 + 0x60) = 1;
              *(_BYTE *)(v112 + 0x61) = 1;
              ((void (*)(void))sub_1445BD170)();
            }
            *(_BYTE *)(v112 + 0x60) = 1;
            *(_BYTE *)(v112 + 0x61) = 1;
          }
        }
        __wind
        {
          sub_140F08820(v214);
          __wind
          {
            sub_140F11910(v212, v211);
          }
          __unwind
          {
            v139 = v157;
            sub_140EDC470(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F50);
          }
        }
        __unwind
        {
          v140 = v157;
          if ( __OFSUB__(-(_InterlockedDecrement(*(volatile signed __int32 **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x70)) & 0xBFFFFFFF), 1) )
            sub_1445BD170(*(_QWORD *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x70));
          *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60) = 1;
          *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) = 1;
        }
        if ( __eh34_unwind(0xE) )
        {
LABEL_134:
          v143 = v157;
          v117 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60);
          if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) != 0 )
          {
            sub_140CEB090(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xF0);
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6A) = v117 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6B) = 1;
          }
          else
          {
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6A) = v117 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6B) = 0;
          }
          __eh34_continue_unwinding(0xE, 0xC);
        }
        __eh34_exit_wind_state(0xE, 0xC);
        if ( __eh34_unwind(0xC) )
          goto unwind_state_12;
        __eh34_exit_wind_state(0xC, 0xB);
        if ( __eh34_unwind(0xB) )
          goto unwind_state_11;
        __eh34_exit_wind_state(0xB, 0xA);
        if ( __eh34_unwind(0xA) )
          goto unwind_state_10;
        __eh34_exit_wind_state(0xA, 9);
        if ( __eh34_unwind(9) )
          goto unwind_state_9;
        __eh34_exit_wind_state(9, 8);
        if ( __eh34_unwind(8) )
          goto unwind_state_8;
        __eh34_exit_wind_state(8, 7);
        if ( __eh34_unwind(7) )
          goto unwind_state_7;
        __eh34_exit_wind_state(7, 0xFFFFFFFF);
        memcpy(v213, v214, 0x1E10u);
        memcpy(&v213[0x1E1], v212, 0x440u);
        __eh34_enter_wind_state(0xFFFFFFFF, 7);
        __eh34_enter_wind_state(7, 8);
        __eh34_enter_wind_state(8, 9);
        __eh34_enter_wind_state(9, 0xA);
        __eh34_enter_wind_state(0xA, 0xB);
        __eh34_enter_wind_state(0xB, 0xC);
        __eh34_enter_wind_state(0xC, 0xE);
        __eh34_enter_wind_state(0xE, 0xF);
        v102 = v170;
        if ( __OFSUB__(-(_InterlockedDecrement(v170) & 0xBFFFFFFF), 1) )
        {
          v163 = 1;
          v164 = 1;
          ((void (*)(void))sub_1445BD170)();
        }
        *(_QWORD *)&v212[0] = v177;
        v103 = (void *)sub_143BABBF0(v102, 0, 0x2250);
        if ( v103 == nullptr )
        {
          __wind
          {
            sub_144492B95(0x10, 0x2250);
          }
          __unwind
          {
            v130 = (unsigned __int64)v157;
            v113 = v130 & 0xFFFFFFFFFFFFFF80uLL;
            if ( _InterlockedDecrement64(*(volatile signed __int64 **)((v130 & 0xFFFFFFFFFFFFFF80uLL) + 0x8C0)) == 0 )
              sub_1433D6950(v113 + 0x8C0);
            *(_BYTE *)(v113 + 0x65) = 0;
            *(_BYTE *)(v113 + 0x66) = 1;
          }
        }
        v104 = v103;
        memcpy(v103, v213, 0x2250u);
        memcpy(&v214[1], v211, 0x440u);
        v214[0x8B] = v175;
        *(_OWORD *)&v214[0x8C] = v203;
        *(_OWORD *)&v214[0x8E] = v204;
        *(_OWORD *)&v214[0x90] = v205;
        *(_OWORD *)&v214[0x92] = v206;
        *(_OWORD *)&v214[0x94] = v207;
        *(_OWORD *)&v214[0x96] = v208;
        v214[0x98] = v172;
        v214[0x99] = v173;
        *(_OWORD *)&v214[0x9A] = v194;
        *(_OWORD *)&v214[0x9C] = v195;
        v214[0x9E] = v196;
        qmemcpy(&v214[0xA6], v187, 0x18);
        qmemcpy(&v214[0xA9], v188, 0x18);
        v214[0x9F] = v176;
        v214[0xA0] = v185;
        v214[0xB5] = *(_QWORD *)&v212[0];
        *(_OWORD *)&v214[0xA1] = v186;
        v214[0xB6] = v179;
        v214[0xB7] = v180;
        v214[0xA3] = 1;
        v214[0xA4] = v104;
        v214[0xA5] = 1;
        BYTE4(v214[0xBD]) = v209[0x1D];
        *(_OWORD *)&v214[0xB8] = *(_OWORD *)&v209[0x18];
        v214[0xBA] = v209[0x1A];
        v214[0xAC] = 0xFFFFFFFFFFFFFFFFuLL;
        *(_WORD *)((char *)&v214[0xBD] + 5) = 0x100;
        v214[0x89] = 0;
        HIBYTE(v214[0xBD]) = 0;
        memset(&v214[0xBB], 0, 0x14);
        v214[0] = 0xC;
        v105 = *(_QWORD *)(a1 + 0x30);
        if ( *(_QWORD *)(v105 + 0x10) != 0 )
        {
          __wind
          {
            sub_144495740(&stru_14490C088);
          }
          __unwind
          {
            v114 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
            sub_140EDDBA0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F50);
            *(_BYTE *)(v114 + 0x65) = 0;
            *(_BYTE *)(v114 + 0x66) = 0;
          }
        }
        *(_QWORD *)(v105 + 0x10) = 0xFFFFFFFFFFFFFFFFuLL;
        v170 = (volatile signed __int32 *)v105;
        __wind
        {
          v176 = (void *)(v105 + 0x1970);
          sub_140EDDBA0(v105 + 0x1970);
        }
        __unwind
        {
          v141 = v157;
          v115 = (unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL;
          memcpy(*(void **)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xA0), (const void *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x2F50), 0x1068u);
          ++*(_QWORD *)(*(_QWORD *)(v115 + 0x70) + 0x10LL);
          *(_BYTE *)(v115 + 0x65) = 0;
          *(_BYTE *)(v115 + 0x66) = 0;
        }
        if ( __eh34_unwind(0xF) )
        {
LABEL_137:
          v142 = v157;
          v116 = *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x65);
          if ( *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x66) != 0 )
          {
            sub_140EDFBE0(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0xD00);
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60) = v116 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) = 1;
          }
          else
          {
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x60) = v116 & 1;
            *(_BYTE *)(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x61) = 0;
          }
          __eh34_continue_unwinding(0xF, 0xE);
        }
        __eh34_exit_wind_state(0xF, 0xE);
        if ( __eh34_unwind(0xE) )
          goto LABEL_134;
        __eh34_exit_wind_state(0xE, 0xC);
        if ( __eh34_unwind(0xC) )
          goto unwind_state_12;
        __eh34_exit_wind_state(0xC, 0xB);
        if ( __eh34_unwind(0xB) )
          goto unwind_state_11;
        __eh34_exit_wind_state(0xB, 0xA);
        if ( __eh34_unwind(0xA) )
          goto unwind_state_10;
        __eh34_exit_wind_state(0xA, 9);
        if ( __eh34_unwind(9) )
          goto unwind_state_9;
        __eh34_exit_wind_state(9, 8);
        if ( __eh34_unwind(8) )
          goto unwind_state_8;
        __eh34_exit_wind_state(8, 7);
        if ( __eh34_unwind(7) )
          goto unwind_state_7;
        __eh34_exit_wind_state(7, 0xFFFFFFFF);
        v106 = v178;
        memcpy(v176, v214, 0x1068u);
        ++*((_QWORD *)v170 + 2);
        __eh34_enter_wind_state(0xFFFFFFFF, 7);
        __eh34_enter_wind_state(7, 8);
        __eh34_enter_wind_state(8, 9);
        __eh34_enter_wind_state(9, 0xA);
        __eh34_enter_wind_state(0xA, 0xB);
        __eh34_enter_wind_state(0xB, 0xC);
        __eh34_enter_wind_state(0xC, 0xE);
        __eh34_enter_wind_state(0xE, 0xF);
        sub_140B258B0(a5);
        v163 = 0;
        v164 = 0;
        sub_140E80220(a1, (_DWORD)v171, v106, a4, a5);
        if ( __eh34_unwind(0xF) )
          goto LABEL_137;
        __eh34_exit_wind_state(0xF, 0xE);
        if ( __eh34_unwind(0xE) )
          goto LABEL_134;
        __eh34_exit_wind_state(0xE, 0xC);
        if ( __eh34_unwind(0xC) )
          goto unwind_state_12;
        __eh34_exit_wind_state(0xC, 0xB);
        if ( __eh34_unwind(0xB) )
          goto unwind_state_11;
        __eh34_exit_wind_state(0xB, 0xA);
        if ( __eh34_unwind(0xA) )
          goto unwind_state_10;
        __eh34_exit_wind_state(0xA, 9);
        if ( __eh34_unwind(9) )
          goto unwind_state_9;
        __eh34_exit_wind_state(9, 8);
        if ( __eh34_unwind(8) )
          goto unwind_state_8;
        __eh34_exit_wind_state(8, 7);
        __wind
        {
          sub_1401AC960(&v215[0x3C2]);
        }
        __unwind
        {
          v136 = v157;
          sub_1401AC960(((unsigned __int64)v157 & 0xFFFFFFFFFFFFFF80uLL) + 0x6BB0);
        }
        sub_1401AC960(&v215[0x3C8]);
        if ( __eh34_unwind(7) )
          goto unwind_state_7;
        __eh34_exit_wind_state(7, 0xFFFFFFFF);
        LODWORD(v40) = sub_140EDF460(v209);
        return v40;
      }
    }
  }
  if ( __eh34_unwind(0xB) )
    goto unwind_state_11;
  __eh34_exit_wind_state(0xB, 0xA);
  if ( __eh34_unwind(0xA) )
    goto unwind_state_10;
  __eh34_exit_wind_state(0xA, 9);
  if ( __eh34_unwind(9) )
    goto unwind_state_9;
  __eh34_exit_wind_state(9, 8);
  if ( __eh34_unwind(8) )
    goto unwind_state_8;
  __eh34_exit_wind_state(8, 7);
  if ( __eh34_unwind(7) )
    goto unwind_state_7;
  __eh34_exit_wind_state(7, 0xFFFFFFFF);
  BUG();
}
