# Android APK build: failure (upstream 78382a2, source 31baa1c)

```
---
  ---
  duration_ms: 0.095577
  type: 'test'
  ...
# Subtest: rejects missing anchors and malformed offsets
ok 3 - rejects missing anchors and malformed offsets
  ---
  duration_ms: 0.085839
  type: 'test'
  ...
1..3
# tests 3
# suites 0
# pass 3
# fail 0
# cancelled 0
# skipped 0
# todo 0
# duration_ms 38.793835

added 37 packages in 1s

> @aone/ui-workspace@0.1.0 typecheck
> npm run typecheck:ts && npm run typecheck:js


> @aone/ui-workspace@0.1.0 typecheck:ts
> tsc --noEmit -p tsconfig.json


> @aone/ui-workspace@0.1.0 typecheck:js
> node scripts/typecheck-js.mjs

JS typecheck: 6 new error(s), 73 known-debt error(s) in 9 files.
src/main.jsx(30,10): error TS2300: Duplicate identifier 'installAndroidFixes'.
src/main.jsx(31,10): error TS2300: Duplicate identifier 'installAndroidSpeech'.
src/main.jsx(32,10): error TS2300: Duplicate identifier 'installAndroidVision'.
src/main.jsx(34,10): error TS2300: Duplicate identifier 'installAndroidFixes'.
src/main.jsx(35,10): error TS2300: Duplicate identifier 'installAndroidSpeech'.
src/main.jsx(36,10): error TS2300: Duplicate identifier 'installAndroidVision'.
```
