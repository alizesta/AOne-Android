# Android APK build: cancelled (upstream 1ca339c, source b7c07d3)

```
---
[1m[94m800[0m [1m[94m|[0m fn append_png_chunk(
    [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: function `encode_png_bgra` is never used[0m
   [1m[94m--> [0m/home/runner/work/Kira-Android/Kira-Android/rust/aone_host/src/capture.rs:858:4
    [1m[94m|[0m
[1m[94m858[0m [1m[94m|[0m fn encode_png_bgra(
    [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: function `capture_approved_foreground_window` is never used[0m
    [1m[94m--> [0m/home/runner/work/Kira-Android/Kira-Android/rust/aone_host/src/capture.rs:1028:4
     [1m[94m|[0m
[1m[94m1028[0m [1m[94m|[0m fn capture_approved_foreground_window(
     [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: function `wipe_credential_blob` is never used[0m
  [1m[94m--> [0m/home/runner/work/Kira-Android/Kira-Android/rust/aone_host/src/credential_vault.rs:17:4
   [1m[94m|[0m
[1m[94m17[0m [1m[94m|[0m fn wipe_credential_blob(bytes: &mut [u8]) {
   [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: function `map_secret_buffer_error` is never used[0m
  [1m[94m--> [0m/home/runner/work/Kira-Android/Kira-Android/rust/aone_host/src/credential_vault.rs:21:4
   [1m[94m|[0m
[1m[94m21[0m [1m[94m|[0m fn map_secret_buffer_error(error: SecretBufferError) -> CredentialVaultError {
   [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m: `aone-host` (lib) generated 6 warnings
[1m[92m    Finished[0m `dev` profile [optimized] target(s) in 2m 38s
        Info symlinking lib "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" in jniLibs dir "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libandroid.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libaaudio.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libdl.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "liblog.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libm.so"
        Info "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libc.so"
        Info symlink at "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/libkira_mobile.so" points to "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so"
Downloading https://services.gradle.org/distributions/gradle-8.14.3-bin.zip
.............10%.............20%.............30%.............40%.............50%.............60%.............70%.............80%.............90%..............100%
w: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/buildSrc/src/main/java/com/kira/app/kotlin/BuildTask.kt:37:17 'exec(Action<in ExecSpec!>): ExecResult' is deprecated. Deprecated in Java
```
