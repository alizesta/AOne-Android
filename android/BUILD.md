# Android APK build: failure (upstream bd4f55b, source 1b5d37c)

```
---
warn: to install the active toolchain, use `rustup install` instead
warn: see <https://github.com/rust-lang/rustup/issues/4836> for more info
info: downloading component rust-std
...
----------------------------------------------------------------------
Ran 3 tests in 0.002s

OK
✔ keeps a visible message at the same viewport offset after older history is prepended (0.798276ms)
✔ compensates when measured rows above the anchor become taller (0.109205ms)
✔ rejects missing anchors and malformed offsets (0.116278ms)
ℹ tests 3
ℹ suites 0
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 86.586209

added 36 packages in 3s

> @aone/ui-workspace@0.1.0 typecheck
> npm run typecheck:ts && npm run typecheck:js


> @aone/ui-workspace@0.1.0 typecheck:ts
> tsc --noEmit -p tsconfig.json


> @aone/ui-workspace@0.1.0 typecheck:js
> node scripts/typecheck-js.mjs

JS typecheck: 6 new error(s), 91 known-debt error(s) in 9 files.
src/main.jsx(30,10): error TS2300: Duplicate identifier 'installAndroidFixes'.
src/main.jsx(31,10): error TS2300: Duplicate identifier 'installAndroidSpeech'.
src/main.jsx(32,10): error TS2300: Duplicate identifier 'installAndroidVision'.
src/main.jsx(34,10): error TS2300: Duplicate identifier 'installAndroidFixes'.
src/main.jsx(35,10): error TS2300: Duplicate identifier 'installAndroidSpeech'.
src/main.jsx(36,10): error TS2300: Duplicate identifier 'installAndroidVision'.
```
