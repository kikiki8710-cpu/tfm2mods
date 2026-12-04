파랑·빨강 모르가드 캐논 24장과 포탄 6장을 제작했습니다. 바닐라 근접 쌍에서 추출한 1픽셀 분홍 외곽선과 장밋빛·자주색 강조를 적용하고, 포신에 발광 띠를 더했습니다.

- 캐논은 **36×30 px**, 기준점 **(18, 29)**, 프레임당 **16색**입니다. 포탄은 **9×9 px**, 기준점 **(4, 4)**, **6색**입니다.
- 30장 모두 1비트 알파를 검증했습니다. Pillow로 재생성했을 때 파일이 바이트 단위로 일치했고, Images API 호출은 **0회**였습니다. 기존 매니페스트 항목을 보존하고 새 항목 30개를 추가했습니다. [매니페스트](F:/claude/tfm2mods/tfm2_inhibitor/art_cannon/out/sprite_manifest.json)

제공된 참조 시트에는 모르가드 원거리 픽셀이 없어, 대기 비교판의 두 번째 열에 바닐라 모르가드 근접 프레임을 표시했습니다. [대기 비교](F:/claude/tfm2mods/tfm2_inhibitor/art_cannon/out/morgard_preview.png) · [전체 프레임 비교](F:/claude/tfm2mods/tfm2_inhibitor/art_cannon/out/morgard_anim_preview.png) · [작업 기록](F:/claude/tfm2mods/tfm2_inhibitor/art_cannon/out/README_morgard.md)