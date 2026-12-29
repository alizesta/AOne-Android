# Android APK build: failure (upstream 0cf866a, source 6307977)

```
---
  duration_ms: 0.553445
  type: 'test'
  ...
# Subtest: compensates when measured rows above the anchor become taller
ok 2 - compensates when measured rows above the anchor become taller
  ---
  duration_ms: 0.124035
  type: 'test'
  ...
# Subtest: rejects missing anchors and malformed offsets
ok 3 - rejects missing anchors and malformed offsets
  ---
  duration_ms: 0.104596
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
# duration_ms 44.669407

added 37 packages in 1s

> @aone/ui-workspace@0.1.0 typecheck
> npm run typecheck:ts && npm run typecheck:js


> @aone/ui-workspace@0.1.0 typecheck:ts
> tsc --noEmit -p tsconfig.json


> @aone/ui-workspace@0.1.0 typecheck:js
> node scripts/typecheck-js.mjs

JS typecheck: 1 new error(s), 78 known-debt error(s) in 9 files.
src/chat/message-list.jsx(311,3): error TS2304: Cannot find name 'useLayoutEffect'.
```
