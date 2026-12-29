# Android APK build: failure (upstream 8f56a7c, source e3c2d2a)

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
dist/assets/inter-cyrillic-wght-normal-CMZtQduZ.woff2       18.74 kB
dist/assets/inter-greek-wght-normal-CaVNZxsx.woff2          19.07 kB
dist/assets/inter-cyrillic-ext-wght-normal-B2xhLi22.woff2   25.88 kB
dist/assets/geist-latin-wght-normal-Dm3htQBi.woff2          28.40 kB
dist/assets/inter-latin-wght-normal-C2S99t-D.woff2          48.44 kB
dist/assets/inter-latin-ext-wght-normal-CFHvXkgd.woff2      74.32 kB
dist/assets/Vazirmatn-Medium-kfdGqtUI.ttf                  122.65 kB
dist/assets/Vazirmatn-Regular-DjtWZjaf.ttf                 122.75 kB
dist/assets/Vazirmatn-SemiBold-Cob0Iht-.ttf                122.92 kB
dist/assets/Vazirmatn-Bold-CgBSX5Ju.ttf                    123.03 kB
dist/assets/vendor-CN3qVmXw.css                              2.76 kB │ gzip:  0.65 kB
dist/assets/src-CZO64G9o.css                                27.36 kB │ gzip:  5.50 kB
dist/assets/index-CcnzuB9_.css                             215.27 kB │ gzip: 36.78 kB
dist/assets/request-guard-C86lYFXG.js                        0.22 kB │ gzip:  0.15 kB
dist/assets/rolldown-runtime-Dl_DZoUm.js                     0.59 kB │ gzip:  0.35 kB
dist/assets/CompanionWindow-BG1BmghT.js                      2.22 kB │ gzip:  1.07 kB
dist/assets/GalleryPage-B3ppDzif.js                          3.10 kB │ gzip:  1.40 kB
dist/assets/SettingsPage-DOzri2YL.js                         3.35 kB │ gzip:  1.67 kB
dist/assets/VoiceControlPage-ekDm5Jpq.js                     8.15 kB │ gzip:  3.02 kB
dist/assets/MemoriesPage-CKjVLivq.js                        13.40 kB │ gzip:  4.35 kB
dist/assets/VoicePage-_yv3TWWd.js                           41.85 kB │ gzip: 12.92 kB
dist/assets/ChatWorkspace-B8LItI07.js                       86.30 kB │ gzip: 27.85 kB
dist/assets/src-D7Zds6OA.js                                 88.07 kB │ gzip: 27.01 kB
dist/assets/index-CEJHfJnr.js                              106.21 kB │ gzip: 36.24 kB
dist/assets/glisse-vendor-B72nIFez.js                      167.15 kB │ gzip: 47.17 kB
dist/assets/react-vendor-DCOlpqOh.js                       218.23 kB │ gzip: 68.14 kB

[32m✓ built in 227ms[39m
[UI] Production output cached (33 files).
[Android] Generated Gradle versionCode=1798512695
Traceback (most recent call last):
  File "/home/runner/work/Kira-Android/Kira-Android/android/native.py", line 132, in <module>
    configure_release_signing(app_dir)
    ~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^^
  File "/home/runner/work/Kira-Android/Kira-Android/android/signing.py", line 199, in configure_release_signing
    properties_path.write_text(
    ^^^^^^^^^^^^^^^
NameError: name 'properties_path' is not defined
beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
       Error beforeBuildCommand `npm run build && python3 "/home/runner/work/Kira-Android/Kira-Android/android/native.py"` failed with exit code 1
```
