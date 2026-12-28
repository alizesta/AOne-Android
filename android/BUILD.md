# Android APK build: failure (upstream 1ca339c, source 9fa560f)

```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileUniversalDebugKotlin'.
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.GradleCompilerRunnerWithWorkers$GradleKotlinCompilerWorkAction
   > Compilation error. See log for more details

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
--
       Error Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
---
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libm.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libc.so"
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:62:7 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:98:9 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-notification-2.2.3/android/src/main/java/NotificationSchedule.kt:99:7 'when' is exhaustive so 'else' is redundant here
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:26:22 Unresolved reference: ImageFormat
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:58:29 Unresolved reference: HandlerThread
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:279:36 Unresolved reference: ImageFormat
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:282:30 Unresolved reference: ImageFormat
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:289:18 Unresolved reference: HandlerThread
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:289:63 Cannot access 'start': it is invisible (private in a supertype) in 'KiraActivity'
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:291:81 Unresolved reference: ImageFormat
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:395:21 Unresolved reference: TotalCaptureResult
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:403:43 Unresolved reference: CaptureFailure
e: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:436:25 Cannot infer a type for this parameter. Please specify it explicitly.

[Incubating] Problems report is available at: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:compileUniversalDebugKotlin'.
> A failure occurred while executing org.jetbrains.kotlin.compilerRunner.GradleCompilerRunnerWithWorkers$GradleKotlinCompilerWorkAction
   > Compilation error. See log for more details

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 9.0.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/8.14.3/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 3m 2s
Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
       Error Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
```
