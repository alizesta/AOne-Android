# Android APK build: failure (upstream 10cffa1, source 862e16d)

```
FAILURE: Build failed with an exception.

* Where:
Settings file '/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/settings.gradle' line: 3

* What went wrong:
A problem occurred evaluating settings 'android'.
> Could not read script '/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/tauri.settings.gradle' as it does not exist.

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
> Get more help at https://help.gradle.org.
--
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
---
> @aone/ui-workspace@0.1.0 build
> node scripts/build-if-changed.mjs

[UI] Frontend inputs changed or cached output is incomplete; rebuilding Vite output.
[36mvite v8.4.1 [32mbuilding client environment for production...[36m[39m
transforming...
✓ 121 modules transformed.
[31m✗[39m Build failed in 109ms
node:internal/modules/run_main:122
    triggerUncaughtException(
    ^

[31mBuild failed with 1 error:

[UNRESOLVED_IMPORT] Could not resolve './android-ux.css' in src/platform/android-live.js
   ╭─[ src/platform/android-live.js:8:8 ]
   │
 8 │ import "./android-ux.css";
   │        ─────────┬────────  
   │                 ╰────────── Module not found.
   │ 
   │ Help: 'src/platform/android-live.js' is imported by the following path:
   │         - src/platform/android-live.js
   │         - src/mobile.js
   │         - src/main.jsx
   │         - index.html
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
