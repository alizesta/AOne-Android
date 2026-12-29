# Android APK build: failure (upstream 8f56a7c, source 3125ed3)

```
---
ok 2 - compensates when measured rows above the anchor become taller
  ---
  duration_ms: 0.070196
  type: 'test'
  ...
# Subtest: rejects missing anchors and malformed offsets
ok 3 - rejects missing anchors and malformed offsets
  ---
  duration_ms: 0.06619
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
# duration_ms 36.630262

added 37 packages in 1s

> @aone/ui-workspace@0.1.0 typecheck
> npm run typecheck:ts && npm run typecheck:js


> @aone/ui-workspace@0.1.0 typecheck:ts
> tsc --noEmit -p tsconfig.json


> @aone/ui-workspace@0.1.0 typecheck:js
> node scripts/typecheck-js.mjs

JS typecheck: 5 new error(s), 78 known-debt error(s) in 9 files.
src/android-vision.js(5,29): error TS2339: Property 'KiraAndroid' does not exist on type 'Window & typeof globalThis'.
src/android-vision.js(63,17): error TS2345: Argument of type '"vision.android_frame"' is not assignable to parameter of type 'BridgeCommand'.
src/android-vision.js(65,23): error TS2339: Property 'running' does not exist on type 'unknown'.
src/android-vision.js(111,7): error TS2339: Property 'aoneAndroidVision' does not exist on type 'Window & typeof globalThis'.
src/platform/android-live.js(109,43): error TS2339: Property 'KiraAndroid' does not exist on type 'Window & typeof globalThis'.
```
