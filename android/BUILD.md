# Android APK build: failure (upstream 1ca339c, source dbdd547)

```
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
---
    ^

[31mBuild failed with 3 errors:

[builtin:vite-transform] Invalid Unicode escape sequence
   ╭─[ src/chat/message-list.jsx:7:57 ]
   │
 7 │ import { parseStoredTimestamp } from "./timestamps.js";\nimport { scrollTopForAnchor } from "./scroll-anchor.js";
   │                                                         ┬  
   │                                                         ╰── 
───╯

[builtin:vite-transform] Keywords cannot contain escape characters
   ╭─[ src/chat/message-list.jsx:7:56 ]
   │
 7 │ import { parseStoredTimestamp } from "./timestamps.js";\nimport { scrollTopForAnchor } from "./scroll-anchor.js";
   │                                                        ────┬───  
   │                                                            ╰───── 
───╯

[builtin:vite-transform] Unexpected token
   ╭─[ src/chat/message-list.jsx:9:26 ]
   │
 9 │ export const EMOJI_RUN = /((?:\p{Extended_Pictographic}(?:\uFE0F|\u200D\p{Extended_Pictographic}|[\u{1F3FB}-\u{1F3FF}])*)+)/u;
   │                          ──────────────────────────────────────────────────┬─────────────────────────────────────────────────  
   │                                                                            ╰─────────────────────────────────────────────────── 
───╯
[39m
    at aggregateBindingErrorsIntoJsError (file:///home/runner/work/Kira-Android/Kira-Android/ui/node_modules/rolldown/dist/shared/error-z4CTM_u3.mjs:110:18)
    at unwrapBindingResult (file:///home/runner/work/Kira-Android/Kira-Android/ui/node_modules/rolldown/dist/shared/error-z4CTM_u3.mjs:78:128)
    at #build (file:///home/runner/work/Kira-Android/Kira-Android/ui/node_modules/rolldown/dist/shared/rolldown-CiTwiklC.mjs:121:26)
    at async buildEnvironment (file:///home/runner/work/Kira-Android/Kira-Android/ui/node_modules/vite/dist/node/chunks/node.js:35240:66)
    at async Object.build (file:///home/runner/work/Kira-Android/Kira-Android/ui/node_modules/vite/dist/node/chunks/node.js:35680:19)
    at async file:///home/runner/work/Kira-Android/Kira-Android/ui/scripts/build-if-changed.mjs:164:1 {
  errors: [Getter/Setter]
}

Node.js v22.15.0
beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
```
