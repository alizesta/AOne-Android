# Android APK build: failure (upstream 1ca339c, source e27ecb1)

```
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
---
    ^

[31mBuild failed with 3 errors:

[builtin:vite-transform] Invalid Unicode escape sequence
    ╭─[ src/main.jsx:30:51 ]
    │
 30 │ import { installMobileShell } from "./mobile.js";\nimport { installAndroidSpeech } from "./android-speech.js";
    │                                                   ┬  
    │                                                   ╰── 
────╯

[builtin:vite-transform] Invalid Unicode escape sequence
    ╭─[ src/main.jsx:48:25 ]
    │
 48 │   installMobileShell();\n  installAndroidSpeech();
    │                         ┬  
    │                         ╰── 
────╯

[builtin:vite-transform] Keywords cannot contain escape characters
    ╭─[ src/main.jsx:30:50 ]
    │
 30 │ import { installMobileShell } from "./mobile.js";\nimport { installAndroidSpeech } from "./android-speech.js";
    │                                                  ────┬───  
    │                                                      ╰───── 
────╯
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
