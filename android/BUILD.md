# Android APK build: success (upstream c82446b, source ef463a4)

```
FAILURE: Build failed with an exception.

* Where:
Settings file '/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/settings.gradle' line: 3

* What went wrong:
A problem occurred evaluating settings 'android'.
> Could not read script '/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/tauri.settings.gradle' as it does not exist.

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights.
> Get more help at https://help.gradle.org.
---
[1m[92m   Compiling[0m tauri-plugin-fs v2.3.0
[1m[92m   Compiling[0m tauri-plugin-notification v2.2.3
[1m[92m   Compiling[0m tauri-plugin-clipboard-manager v2.2.3
[1m[92m   Compiling[0m tauri-plugin-dialog v2.2.2
[1m[92m   Compiling[0m aone-desktop-app v0.1.0 (/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri)
[1m[92m   Compiling[0m tauri-runtime-wry v2.8.1
[1m[92m    Finished[0m `release` profile [optimized] target(s) in 33.98s
[1m[32m        Info[0m symlinking lib "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" in jniLibs dir "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libandroid.so"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libaaudio.so"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libdl.so"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "liblog.so"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libm.so"
[1m[32m        Info[0m "/home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/target/aarch64-linux-android/release/libkira_mobile.so" requires shared lib "libc.so"
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-2.8.0/mobile/android/src/main/java/app/tauri/plugin/PluginMethodData.kt:11:23 Parameter 'methodDecorator' is never used
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:62:7 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:98:9 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-notification-2.2.3/android/src/main/java/NotificationSchedule.kt:99:7 'when' is exhaustive so 'else' is redundant here
Supplied consumer proguard configuration does not exist: /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/consumer-rules.pro
Supplied consumer proguard configuration does not exist: /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-dialog-2.2.2/android/consumer-rules.pro
Supplied consumer proguard configuration does not exist: /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-fs-2.3.0/android/consumer-rules.pro
Supplied consumer proguard configuration does not exist: /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-notification-2.2.3/android/consumer-rules.pro
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:370:20 'createCaptureSession((Mutable)List<Surface!>, CameraCaptureSession.StateCallback, Handler?): Unit' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:686:20 'constructor Builder(Context!)' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:686:34 'setPriority(Int): Notification.Builder!' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:686:59 'PRIORITY_LOW: Int' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:827:124 'TYPE_PHONE: Int' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/KiraNative.kt:894:124 'TYPE_PHONE: Int' is deprecated. Deprecated in Java
w: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/generated/RustWebView.kt:26:18 'setter for databaseEnabled: Boolean' is deprecated. Deprecated in Java

[Incubating] Problems report is available at: file:///home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 9.0.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/8.14.3/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.
    Finished 1 APK at:
        /home/runner/work/AOne-Android/AOne-Android/ui/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk

```
