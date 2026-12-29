# Android APK build: failure (upstream 8f56a7c, source b603c35)

```
---
TAP version 13
# Subtest: keeps a visible message at the same viewport offset after older history is prepended
ok 1 - keeps a visible message at the same viewport offset after older history is prepended
  ---
  duration_ms: 0.612509
  type: 'test'
  ...
# Subtest: compensates when measured rows above the anchor become taller
ok 2 - compensates when measured rows above the anchor become taller
  ---
  duration_ms: 0.119824
  type: 'test'
  ...
# Subtest: rejects missing anchors and malformed offsets
ok 3 - rejects missing anchors and malformed offsets
  ---
  duration_ms: 0.107082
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
# duration_ms 51.82514

added 37 packages in 2s

> @aone/ui-workspace@0.1.0 typecheck
> npm run typecheck:ts && npm run typecheck:js


> @aone/ui-workspace@0.1.0 typecheck:ts
> tsc --noEmit -p tsconfig.json

packages/settings/src/KeysPanel.tsx(499,60): error TS18047: 'added' is possibly 'null'.
packages/settings/src/KeysPanel.tsx(500,60): error TS18047: 'added' is possibly 'null'.
```
