# Android APK build: failure (upstream 8f56a7c, source 160566d)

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
FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/build.gradle.kts' line: 32

* What went wrong:
Avan release keystore.properties is missing

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
> Get more help at https://help.gradle.org.

--
       Error Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
---
[1m[94m26[0m [1m[94m|[0m     capture: CaptureHandle,
   [1m[94m|[0m     [1m[33m^^^^^^^[0m

[1m[33mwarning[0m: `aone-host` (lib) generated 7 warnings
[1m[92m    Finished[0m `release` profile [optimized] target(s) in 3m 01s
        Info symlinking lib "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" in jniLibs dir "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libandroid.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libaaudio.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libdl.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "liblog.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libm.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libc.so"
        Info symlink at "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/libkira_mobile.so" points to "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so"
w: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/buildSrc/src/main/java/com/kira/app/kotlin/BuildTask.kt:37:17 'exec(Action<in ExecSpec!>): ExecResult' is deprecated. Deprecated in Java

[Incubating] Problems report is available at: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/build.gradle.kts' line: 32

* What went wrong:
Avan release keystore.properties is missing

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 9.0.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/8.14.3/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 1s
Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
       Error Failed to assemble APK: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
```
