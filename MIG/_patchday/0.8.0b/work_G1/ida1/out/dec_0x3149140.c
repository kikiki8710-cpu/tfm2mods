// rva 0x3149140  func 0x3149140..0x3149293
_QWORD *__fastcall sub_143149140(__int64 *a1, __int64 a2)
{
  __int64 v3; // r9
  __int64 v4; // r11
  __int64 v5; // r8
  __int64 v6; // rdx
  _QWORD *v7; // rcx
  unsigned __int64 v8; // r10
  __int64 v9; // r11
  unsigned __int64 v10; // r14
  __m128i v11; // xmm2
  __int64 v13; // r15
  unsigned __int64 v14; // r14
  __int64 i; // r13
  __int64 v16; // rdi
  __int64 v17; // rax
  __int64 v18; // r12
  __m128i v19; // xmm1
  __m128i v20; // xmm1
  _QWORD *v22; // [rsp+0h] [rbp-48h]

  v3 = *a1;
  v4 = a1[1];
  v22 = *(_QWORD **)a2;
  v5 = *(_QWORD *)(a2 + 8);
  if ( *a1 != v4 )
  {
    v6 = *(_QWORD *)(a2 + 0x10);
    v7 = (_QWORD *)a1[2];
    v8 = 0xAAAAAAAAAAAAAAABuLL * ((unsigned __int64)(v4 - v3) >> 4);
    v9 = 0;
    do
    {
      v16 = 0x32;
      if ( v7[0x3274] != 0 )
      {
        v14 = __ROL8__(0xF1357AEA2E62A9C5uLL * *(_QWORD *)(v3 + 0x30 * v9 + 0x18), 0x14);
        v17 = v7[0x3271];
        v18 = v7[0x3272];
        v19 = _mm_cvtsi32_si128(v14 >> 0x39);
        v20 = _mm_shuffle_epi32(_mm_shufflelo_epi16(_mm_unpacklo_epi8(v19, v19), 0), 0x44);
        for ( i = 0; ; i += 0x10 )
        {
          v10 = v18 & v14;
          v11 = _mm_loadu_si128((const __m128i *)(v17 + v10));
          _EBP = _mm_movemask_epi8(_mm_cmpeq_epi8(v11, v20));
          if ( _EBP != 0 )
            break;
LABEL_6:
          _RSI = (unsigned int)_mm_movemask_epi8(_mm_cmpeq_epi8(v11, (__m128i)(__int64)0xFFFFFFFFFFFFFFFFuLL));
          if ( (_DWORD)_RSI != 0 )
            goto LABEL_9;
          v14 = i + v10 + 0x10;
        }
        while ( 1 )
        {
          __asm { tzcnt   esi, ebp }
          v13 = v17 - 0x10 * (v18 & (v10 + _RSI));
          _RSI = *(_QWORD *)(v13 - 0x10);
          if ( *(_QWORD *)(v3 + 0x30 * v9 + 0x18) == *(_QWORD *)_RSI )
            break;
          _RSI = (unsigned int)(_EBP - 1);
          LOWORD(_RSI) = _EBP & (_EBP - 1);
          _EBP = _RSI;
          if ( (_WORD)_RSI == 0 )
            goto LABEL_6;
        }
        v16 = *(_QWORD *)(*(_QWORD *)(v13 - 8) + 0xE0LL);
      }
LABEL_9:
      *(_QWORD *)(v6 + 8 * v5++) = v16;
      ++v9;
    }
    while ( v9 != v8 );
  }
  *v22 = v5;
  return v22;
}
