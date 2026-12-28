# 재생 엔진

`libmpv-2.dll`(57.2MB)은 git 에 넣지 않고 따로 받는다.

- 받는 곳: media-kit 의 깃허브(`media-kit/libmpv-win32-video-cmake`) 배포본 20261123 의 `mpv-dev-x86_64-20261123-git-b0841e8c4d.7z`(16.2MB, mpv v0.42.0 · FFmpeg 9.1). 2026-12-28 에 받아 공개된 확인값과 비교했다.
- 안의 `libmpv-2.dll` 만 이 폴더에 둔다. SHA-256: `02294dae539c811a4439e6947f057df43fec7efe2386ce84148e91939600520c` — `tools/make_dist.py` 가 확인한다.
- mpv 공식 LGPL 배포본을 쓰지 않는 이유: 텔레텍스트 부품 zvbi 가 들어 있고, 그 일부 파일이 GPL 2 전용이라 LGPL 3 과 조건이 맞지 않는다. 이 배포본에는 zvbi 가 없다(함께 올라온 디버그 기록의 연결된 모듈 목록으로 확인).
- 공식 배포본과 비교해 화면이 나오지 않는 형식: Cinepak, Microsoft Video 1, Sorenson Video 1, H.266(VVC). Indeo 도 제작 설정에 없다.
- 엔진을 바꾸면 `tests/engine_check.py` 로 앞의 엔진과 비교하고, `parts.txt`·`libmpv-notice.txt` 를 고친 뒤 `tools/engine_licenses.py` 를 돌린다. `libmpv-LICENSE.txt` 가 그 결과다.
